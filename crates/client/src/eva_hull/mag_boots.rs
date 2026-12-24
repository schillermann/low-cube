use glam::Vec3;
use crate::menu::SuitBootsState;

const MAG_CAPTURE_ACCEL: f32 = 9.81;
const MAG_CAPTURE_MAX_SPEED: f32 = 3.0;
const MAG_CAPTURE_TANGENT_DRAG: f32 = 4.0;
const MAG_LATCH_MAX_CLEARANCE: f32 = 0.09;
const MAG_CAPTURE_MAX_CLEARANCE: f32 = 1.45;
const MAG_CAPTURE_MAX_OUTWARD_SPEED: f32 = 1.2;
const MAG_LOCK_MIN_ACCEL_SQ: f32 = 0.09;
const MAG_CAPTURE_MIN_ACCEL_SQ: f32 = 0.04;
const MAG_STANDOFF_SETTLE_SPEED: f32 = 3.0;
const PUSH_OFF_CLEAR_SPEED: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq)]
enum BootPhase {
    Off,
    Armed,
    Capturing(Vec3),
    Latched(Vec3),
}

/// Unified, behavior-oriented `0 g` magnetic boot state shared by ship decks and exterior EVA (`1` private field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MagBootLock {
    phase: BootPhase,
}

impl MagBootLock {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_phase(phase: BootPhase) -> Self {
        Self { phase }
    }

    pub(crate) const fn disengaged() -> Self {
        Self::with_phase(BootPhase::Off)
    }

    #[cfg(test)]
    pub(crate) const fn standby() -> Self {
        Self::with_phase(BootPhase::Armed)
    }

    pub(crate) const fn armed(self) -> bool {
        !matches!(self.phase, BootPhase::Off)
    }

    pub(crate) const fn latched(self) -> bool {
        matches!(self.phase, BootPhase::Latched(_))
    }

    pub(crate) const fn active_contact(self) -> bool {
        matches!(self.phase, BootPhase::Capturing(_) | BootPhase::Latched(_))
    }

    pub(crate) const fn latched_up(self) -> Option<Vec3> {
        match self.phase {
            BootPhase::Latched(up) => Some(up),
            BootPhase::Off | BootPhase::Armed | BootPhase::Capturing(_) => None,
        }
    }

    pub(crate) const fn active_up(self, fallback: Vec3) -> Vec3 {
        match self.phase {
            BootPhase::Capturing(up) | BootPhase::Latched(up) => up,
            BootPhase::Off | BootPhase::Armed => fallback,
        }
    }

    pub(crate) const fn hud_status(self, equipped: bool) -> SuitBootsState {
        if !equipped {
            return SuitBootsState::Unequipped;
        }
        match self.phase {
            BootPhase::Off => SuitBootsState::Off,
            BootPhase::Armed | BootPhase::Capturing(_) => SuitBootsState::Armed,
            BootPhase::Latched(_) => SuitBootsState::Locked,
        }
    }

    /// Toggles magnetic boot power (`Off <-> Armed`) and plays the single authoritative boot clack.
    pub(crate) fn toggle(self) -> Self {
        let next = if self.armed() {
            Self::with_phase(BootPhase::Off)
        } else {
            Self::with_phase(BootPhase::Armed)
        };
        let clack = if next.armed() {
            acoustics::MagBootClack::engage()
        } else {
            acoustics::MagBootClack::release()
        };
        acoustics::AcousticWave::thump(&clack);
        next
    }

    pub(crate) const fn disarm(self) -> Self {
        Self::with_phase(BootPhase::Off)
    }

    pub(crate) const fn release_contact(self) -> Self {
        match self.phase {
            BootPhase::Off => self,
            BootPhase::Armed | BootPhase::Capturing(_) | BootPhase::Latched(_) => {
                Self::with_phase(BootPhase::Armed)
            }
        }
    }

    fn transition(self, next: Self) -> Self {
        if !self.latched() && next.latched() {
            acoustics::AcousticWave::thump(&acoustics::MagBootClack::engage());
        }
        next
    }

    /// Evaluates ship-cabin `0 g` magnetic capture (`0.09 < h <= 1.45 m`) or floor lock (`-0.45..=0.09 m`).
    pub(crate) fn engage_cabin(
        self,
        clearance: Option<f32>,
        world_hull_up: Vec3,
        jump_kick: bool,
        fictitious_accel_sq: f32,
        normal_vel: f32,
    ) -> Self {
        if !self.armed() {
            return Self::disengaged();
        }
        if jump_kick || fictitious_accel_sq >= MAG_LOCK_MIN_ACCEL_SQ {
            return self.release_contact();
        }
        let Some(h) = clearance else {
            return self.release_contact();
        };
        let next = if (-0.45..=MAG_LATCH_MAX_CLEARANCE).contains(&h) {
            Self::with_phase(BootPhase::Latched(world_hull_up))
        } else if h > MAG_LATCH_MAX_CLEARANCE
            && h <= MAG_CAPTURE_MAX_CLEARANCE
            && fictitious_accel_sq < MAG_CAPTURE_MIN_ACCEL_SQ
            && normal_vel <= MAG_CAPTURE_MAX_OUTWARD_SPEED
        {
            Self::with_phase(BootPhase::Capturing(world_hull_up))
        } else {
            Self::with_phase(BootPhase::Armed)
        };
        self.transition(next)
    }

    /// Evaluates exterior EVA hull magnetic capture (`0.09 < h <= 1.45 m`) or sole/wall lock (`h <= 0.09 m`).
    pub(crate) fn engage_exterior(self, hull_normal: Vec3, clearance: f32, normal_rel_vel: f32) -> Self {
        if !self.armed() {
            return Self::disengaged();
        }
        if normal_rel_vel > PUSH_OFF_CLEAR_SPEED {
            return self.release_contact();
        }
        let next = if clearance <= MAG_LATCH_MAX_CLEARANCE {
            Self::with_phase(BootPhase::Latched(hull_normal))
        } else if clearance <= MAG_CAPTURE_MAX_CLEARANCE && normal_rel_vel <= MAG_CAPTURE_MAX_OUTWARD_SPEED {
            Self::with_phase(BootPhase::Capturing(hull_normal))
        } else {
            Self::with_phase(BootPhase::Armed)
        };
        self.transition(next)
    }

    fn capture_pull(normal: Vec3, rel_vel: Vec3, dt: f32) -> Vec3 {
        let normal_v = rel_vel.dot(normal);
        let tangent_v = (rel_vel - normal * normal_v)
            * (1.0 - (MAG_CAPTURE_TANGENT_DRAG * dt).clamp(0.0, 1.0));
        let next_normal_v = (normal_v - MAG_CAPTURE_ACCEL * dt).max(-MAG_CAPTURE_MAX_SPEED);
        tangent_v + normal * next_normal_v
    }

    /// Applies ship-local magnetic capture or locked surface walking without exposing internal state variants.
    pub(crate) fn step_cabin(
        self,
        local_pos: Vec3,
        local_stride: Vec3,
        dt: f32,
        fallback: impl FnOnce() -> (Vec3, Vec3, Vec3),
    ) -> (Vec3, Vec3, Vec3) {
        match self.phase {
            BootPhase::Off | BootPhase::Armed => fallback(),
            BootPhase::Capturing(_) => {
                let (pos, vel, up) = fallback();
                let next_vel = Self::capture_pull(Vec3::Y, vel, dt);
                (pos + (next_vel - vel) * dt, next_vel, up)
            }
            BootPhase::Latched(_) => {
                let tangent_stride = Vec3::new(local_stride.x, 0.0, local_stride.z);
                (local_pos + tangent_stride, Vec3::ZERO, Vec3::Y)
            }
        }
    }

    /// Applies exterior EVA `1 g` magnetic capture or smooth locked hull stride, returning `(base_pos, delta, next_vel)`.
    pub(crate) fn step_exterior(
        self,
        position: Vec3,
        velocity: Vec3,
        stride: Vec3,
        hull_normal: Vec3,
        surface_vel: Vec3,
        standoff_target: Vec3,
        dt: f32,
    ) -> (Vec3, Vec3, Vec3) {
        match self.phase {
            BootPhase::Off | BootPhase::Armed => (position, velocity * dt, velocity),
            BootPhase::Capturing(_) => {
                let next_rel = Self::capture_pull(hull_normal, velocity - surface_vel, dt);
                (position + surface_vel * dt, next_rel * dt, surface_vel + next_rel)
            }
            BootPhase::Latched(_) => {
                let tangent_stride = stride - hull_normal * stride.dot(hull_normal);
                let standoff_err = standoff_target - position;
                let grip_pull = if standoff_err.length_squared() > 1e-4 {
                    standoff_err.clamp_length_max(MAG_STANDOFF_SETTLE_SPEED * dt)
                } else {
                    -hull_normal * (0.45 * dt)
                };
                (position + surface_vel * dt, tangent_stride + grip_pull, surface_vel)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabin_mag_boots_latch_capture_and_release_on_kick() {
        let armed = MagBootLock::standby();
        let latched = armed.engage_cabin(Some(0.0), Vec3::Y, false, 0.0, 0.0);
        assert!(latched.latched());
        assert_eq!(latched.hud_status(true), SuitBootsState::Locked);

        let kicked = latched.engage_cabin(Some(0.0), Vec3::Y, true, 0.0, 0.0);
        assert!(kicked.armed() && !kicked.latched());
        assert_eq!(kicked.hud_status(true), SuitBootsState::Armed);

        let thrust = armed.engage_cabin(Some(0.0), Vec3::Y, false, 96.0, 0.0);
        assert!(!thrust.latched() && !thrust.active_contact());

        let capturing = armed.engage_cabin(Some(0.8), Vec3::Y, false, 0.0, 0.1);
        assert!(capturing.active_contact() && !capturing.latched());
        let (_, vel, _) = capturing.step_cabin(Vec3::new(0.0, 0.8, 0.0), Vec3::ZERO, 0.1, || {
            (Vec3::new(0.0, 0.8, 0.0), Vec3::new(0.5, 0.0, 0.0), Vec3::Y)
        });
        assert!(vel.y < -0.9 && vel.x < 0.35, "1g capture must pull downward and damp lateral drift: {vel:?}");
    }

    #[test]
    fn exterior_mag_boots_capture_smoothly_and_report_hud_status() {
        let off = MagBootLock::disengaged();
        assert_eq!(off.hud_status(false), SuitBootsState::Unequipped);
        assert_eq!(off.hud_status(true), SuitBootsState::Off);

        let armed = off.toggle();
        assert_eq!(armed.hud_status(true), SuitBootsState::Armed);

        let capturing = armed.engage_exterior(Vec3::Y, 0.9, 0.0);
        assert!(capturing.active_contact() && !capturing.latched());
        let ship_vel = Vec3::new(0.0, 0.0, 40.0);
        let (_, delta, vel) = capturing.step_exterior(Vec3::Y, ship_vel, Vec3::ZERO, Vec3::Y, ship_vel, Vec3::Y, 0.1);
        assert!(delta.y < -0.05 && (vel - ship_vel).y < -0.9, "Exterior capture must match 1g pull");

        let latched = capturing.engage_exterior(Vec3::Y, 0.02, -0.5);
        assert!(latched.latched() && latched.latched_up() == Some(Vec3::Y));
        assert_eq!(latched.hud_status(true), SuitBootsState::Locked);
    }
}
