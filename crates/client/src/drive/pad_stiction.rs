use glam::{Quat, Vec3};
use world::{PlanetaryWorld, VehicleAssembly};
use super::clearance::HullClearance;
use super::space_step::{SpaceState, SpaceStep};

const PAD_FRICTION_MU: f32 = 0.85;
const PAD_YAW_FRICTION_MU: f32 = 0.15;
const SKID_DAMPING_RATE: f32 = 5.5;
const YAW_DAMPING_RATE: f32 = 0.6;

/// Immutable Coulomb static/kinetic landing-gear friction law at a solid surface normal (`3` fields).
#[derive(Clone, Copy, Debug)]
struct PadGrip {
    surf_up: Vec3,
    g_mag: f32,
    dt: f32,
}

impl PadGrip {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(surf_up: Vec3, g_mag: f32, dt: f32) -> Self {
        Self { surf_up, g_mag, dt }
    }

    fn arrest_yaw(&self, omega: Vec3) -> Vec3 {
        let yaw_rate = omega.dot(self.surf_up);
        let speed = yaw_rate.abs();
        let max_dw = PAD_YAW_FRICTION_MU * self.g_mag * self.dt;
        if speed <= max_dw {
            Vec3::ZERO
        } else {
            self.surf_up * (yaw_rate.signum() * (speed - max_dw))
        }
    }

    fn arrest(&self, anchor: Vec3, pos: Vec3, vel: Vec3, omega: Vec3, rot: Quat) -> SpaceState {
        let v_tan = vel - self.surf_up * vel.dot(self.surf_up);
        let tan_speed = v_tan.length();
        let max_dv = PAD_FRICTION_MU * self.g_mag * self.dt;
        if tan_speed <= max_dv {
            let anchored = anchor + self.surf_up * (pos - anchor).dot(self.surf_up);
            return SpaceState::new(anchored, Vec3::ZERO, self.arrest_yaw(omega), rot);
        }
        let damped = v_tan * (1.0 - (SKID_DAMPING_RATE * self.dt).clamp(0.0, 1.0));
        let rem = damped.length();
        let next_v = if rem <= max_dv {
            Vec3::ZERO
        } else {
            damped * ((rem - max_dv) / rem)
        };
        let next_omega = omega * (1.0 - (YAW_DAMPING_RATE * self.dt).clamp(0.0, 1.0));
        SpaceState::new(pos, next_v, next_omega, rot)
    }
}

/// `SpaceStep` decorator applying Coulomb static and kinetic landing-gear friction on solid crusts (`4` fields).
pub(super) struct PadStictionStep<'a, S> {
    origin: S,
    anchor: Vec3,
    assembly: &'a VehicleAssembly,
    world: &'a dyn PlanetaryWorld,
}

impl<'a, S> PadStictionStep<'a, S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        origin: S,
        anchor: Vec3,
        assembly: &'a VehicleAssembly,
        world: &'a dyn PlanetaryWorld,
    ) -> Self {
        Self { origin, anchor, assembly, world }
    }
}

impl<S: SpaceStep> SpaceStep for PadStictionStep<'_, S> {
    fn resolve(&self, dt: f32) -> SpaceState {
        let stepped = self.origin.resolve(dt);
        stepped.transfer(|pos, vel, omega, rot| {
            let g_mag = self.world.apply_pull(pos, 1.0).length();
            if g_mag <= 0.2 {
                return stepped;
            }
            let probe = HullClearance::new(self.assembly, pos, vel, rot);
            let Some((_, surf_up, alt, v_norm)) = probe.crust_contact(self.world) else {
                return stepped;
            };
            if alt > 0.005 || v_norm > 0.0 {
                return stepped;
            }
            PadGrip::new(surf_up, g_mag, dt).arrest(self.anchor, pos, vel, omega, rot)
        })
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use world::{
        CelestialSystem, CraftPose, McrnDartBlueprint, SolarProportions,
        VehicleAssembly, VehicleAxes,
    };
    use crate::controls::KeyMotion;
    use crate::drive::HelmedCraft;

    #[test]
    fn standing_rocket_off_center_on_heliosphere_earth_does_not_drift_sideways() {
        let prop = SolarProportions::compressed(32, 0.02);
        let world = CelestialSystem::barren_heliosphere(prop, 1.0);
        let pad_pos = world.constrain_to_surface(Vec3::new(-10.0, 40.0, 6.0), 0.0);
        let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
        let pose = CraftPose::parked(pad_pos, axes, Vec3::X);
        let asm = VehicleAssembly::from_blueprint(McrnDartBlueprint::new().craft(), pose);
        let mut craft = HelmedCraft::boarded_in(asm, world.as_ref());
        let controls = KeyMotion::idle();

        let _ = craft.step(1.0 / 60.0, &controls, world.as_ref());
        let (settled, _) = craft.flight_state();
        for _ in 0..180 {
            let _ = craft.step(1.0 / 60.0, &controls, world.as_ref());
        }
        let (after, vel) = craft.flight_state();
        let lateral = Vec3::new(after.x - settled.x, 0.0, after.z - settled.z).length();
        assert!(
            lateral < 1e-5 && vel.length() < 1e-5,
            "Standing rocket off-center on Earth must stay locked on pad: drift={lateral}m vel={vel:?}"
        );
    }

    #[test]
    fn sliding_touchdown_decelerates_to_exact_rest_under_coulomb_pad_friction() {
        let prop = SolarProportions::compressed(32, 0.02);
        let world = CelestialSystem::barren_heliosphere(prop, 1.0);
        let pad_pos = world.constrain_to_surface(Vec3::new(-4.0, 40.0, 2.0), 0.0);
        let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
        let pose = CraftPose::parked(pad_pos, axes, Vec3::X);
        let asm = VehicleAssembly::from_blueprint(McrnDartBlueprint::new().craft(), pose);
        let mut craft = HelmedCraft::boarded_with_momentum(asm, Vec3::new(2.5, 0.0, 0.0), Vec3::ZERO, world.as_ref());
        let controls = KeyMotion::idle();

        for _ in 0..45 {
            let _ = craft.step(1.0 / 60.0, &controls, world.as_ref());
        }
        let (_, vel) = craft.flight_state();
        assert!(
            vel.length() < 1e-5,
            "Coulomb pad friction must arrest 2.5 m/s lateral touchdown drift to exact zero, got {vel:?}"
        );
    }
}
