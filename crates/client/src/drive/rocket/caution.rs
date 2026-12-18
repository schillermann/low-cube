use glam::{Quat, Vec3};
use world::{LaunchReadiness, VehicleAssembly};
use super::controls::HelmTrim;

const CAUTION_HOLD_SECS: f32 = 2.4;

/// Polymorphic Master-Caution flight alert triggered when vertical thrust cannot overcome local gravity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LaunchCaution {
    Clear,
    Overweight { twr: f32, drop_tonnes: f32 },
    LowThrust { twr: f32 },
}

/// Immutable timed Master-Caution latch holding overload alerts briefly after a failed thrust burn (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CautionLatch {
    alert: LaunchCaution,
    hold_secs: f32,
}

impl CautionLatch {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(alert: LaunchCaution, hold_secs: f32) -> Self {
        Self { alert, hold_secs }
    }

    pub(super) const fn clear() -> Self {
        Self::new(LaunchCaution::Clear, 0.0)
    }

    pub(super) const fn alert(self) -> LaunchCaution {
        self.alert
    }

    pub(super) fn advanced(self, readiness: LaunchReadiness, burning: bool, dt: f32) -> Self {
        if readiness.capable() {
            return Self::clear();
        }
        if burning {
            let alert = if readiness.cargo_overloaded() {
                LaunchCaution::Overweight {
                    twr: readiness.twr(),
                    drop_tonnes: readiness.excess_tonnage(),
                }
            } else {
                LaunchCaution::LowThrust { twr: readiness.twr() }
            };
            return Self::new(alert, CAUTION_HOLD_SECS);
        }
        let next_hold = (self.hold_secs - dt.max(0.0)).max(0.0);
        if next_hold <= 0.0 {
            Self::clear()
        } else {
            Self::new(self.alert, next_hold)
        }
    }
}

/// Encapsulated linear/angular 6-DOF spacecraft momentum, thrust G-load, and Master-Caution latch (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SpaceKinematics {
    linear: Vec3,
    angular: Vec3,
    proper_g: f32,
    caution: CautionLatch,
}

impl SpaceKinematics {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(linear: Vec3, angular: Vec3, proper_g: f32, caution: CautionLatch) -> Self {
        Self { linear, angular, proper_g, caution }
    }

    pub(super) const fn boarded(linear: Vec3, angular: Vec3) -> Self {
        Self::new(linear, angular, 0.0, CautionLatch::clear())
    }

    pub(super) const fn proper_g(self) -> f32 {
        self.proper_g
    }

    pub(super) const fn launch_caution(self) -> LaunchCaution {
        self.caution.alert()
    }

    pub(super) const fn shifted_velocity(self, next_vel: Vec3) -> Self {
        Self::new(next_vel, self.angular, self.proper_g, self.caution)
    }

    pub(super) const fn with_zero_proper_g(self) -> Self {
        Self::new(self.linear, self.angular, 0.0, self.caution)
    }

    pub(super) fn stepped(
        self,
        motion: (Vec3, Vec3, f32),
        readiness: LaunchReadiness,
        burning: bool,
        dt: f32,
    ) -> Self {
        let next_caution = self.caution.advanced(readiness, burning, dt);
        Self::new(motion.0, motion.1, motion.2, next_caution)
    }

    pub(super) fn transfer<R>(self, f: impl FnOnce(Vec3, Vec3) -> R) -> R {
        f(self.linear, self.angular)
    }

    pub(super) fn moving(self) -> bool {
        self.linear.length_squared() > 1.0
    }

    pub(super) fn step_retro_flip(
        &mut self,
        trim: &mut HelmTrim,
        assembly: &mut VehicleAssembly,
        dt: f32,
    ) -> bool {
        if !trim.flipping() {
            return false;
        }
        let speed_sq = self.linear.length_squared();
        if speed_sq <= 1.0 || !assembly.attitude_capable() || !trim.attitude_guidance().engaged() {
            trim.cancel_flip();
            return false;
        }
        let retro_dir = -self.linear / speed_sq.sqrt();
        let ship_up = assembly.normal().normalize_or_zero();
        let dot = ship_up.dot(retro_dir).clamp(-1.0, 1.0);
        if dot > 0.9992 {
            assembly.rotate_3d(Quat::from_rotation_arc(ship_up, retro_dir));
            self.angular = Vec3::ZERO;
            trim.cancel_flip();
            return false;
        }
        let max_step = 2.8 * dt;
        let step_rot = if dot < -0.996 {
            let fwd = (assembly.heading() - ship_up * assembly.heading().dot(ship_up)).normalize_or_zero();
            let right = fwd.cross(ship_up).normalize_or_zero();
            let axis = if right.length_squared() > 0.25 { right } else { Vec3::X };
            Quat::from_axis_angle(axis, max_step)
        } else {
            let full = Quat::from_rotation_arc(ship_up, retro_dir);
            let angle = dot.acos().max(1e-4);
            Quat::IDENTITY.slerp(full, (max_step / angle).clamp(0.0, 1.0))
        };
        assembly.rotate_3d(step_rot);
        true
    }
}

#[cfg(test)]
mod tests {
    use world::LaunchReadiness;
    use super::{CautionLatch, LaunchCaution};

    #[test]
    fn caution_latch_triggers_on_overweight_burn_and_clears_when_weight_shed() {
        let overloaded = LaunchReadiness::new((47.7, 109.9), 590.4, 108.0, 9.81);
        let idle = CautionLatch::clear().advanced(overloaded, false, 0.016);
        assert_eq!(idle.alert(), LaunchCaution::Clear);

        let lit = idle.advanced(overloaded, true, 0.016);
        assert!(matches!(lit.alert(), LaunchCaution::Overweight { twr, drop_tonnes } if twr < 0.5 && drop_tonnes > 90.0));

        let held = lit.advanced(overloaded, false, 1.0);
        assert!(matches!(held.alert(), LaunchCaution::Overweight { .. }));

        let expired = held.advanced(overloaded, false, 2.0);
        assert_eq!(expired.alert(), LaunchCaution::Clear);

        let ready = LaunchReadiness::new((47.7, 0.0), 590.4, 108.0, 9.81);
        assert_eq!(lit.advanced(ready, true, 0.016).alert(), LaunchCaution::Clear);
    }
}
