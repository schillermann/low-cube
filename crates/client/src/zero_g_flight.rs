use glam::Vec3;
use world::PlanetaryWorld;
use crate::envelope::BodyEnvelope;
use crate::flight::GravitationalFlight;
use crate::gait::LocomotionGait;

const EVA_SWIM_SPEED: f32 = 4.8;
const EVA_DRAG: f32 = 1.6;
const MAX_EVA_DRIFT: f32 = 12.0;
const FREE_FALL_THRUST_GAIN: f32 = 2.5;

/// Polymorphic EVA velocity regime (`Inertial` local `0 g` drift vs. `FreeFall` inherited ship velocity).
#[derive(Clone, Copy, Debug)]
enum EvaTrajectory {
    Inertial(Vec3),
    FreeFall(Vec3),
}

/// `GravitationalFlight` decorator enabling weightless 3D EVA spacewalks and orbital free-fall handoff (`3` fields).
pub struct ZeroGFlight<F> {
    origin: F,
    trajectory: EvaTrajectory,
    ascend_queued: bool,
}

impl<F> ZeroGFlight<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_trajectory(origin: F, trajectory: EvaTrajectory, ascend_queued: bool) -> Self {
        Self { origin, trajectory, ascend_queued }
    }

    pub const fn wrapping(origin: F) -> Self {
        Self::with_trajectory(origin, EvaTrajectory::Inertial(Vec3::ZERO), false)
    }

    fn advance_free_fall(
        &mut self,
        velocity: Vec3,
        dt: f32,
        position: Vec3,
        stride: Vec3,
        up_kick: bool,
        gait: &dyn LocomotionGait,
        surface_up: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> Vec3
    where
        F: GravitationalFlight,
    {
        let cmd_v = if dt > 1e-6 { stride / dt } else { Vec3::ZERO };
        let swim_up = if up_kick { surface_up * EVA_SWIM_SPEED } else { Vec3::ZERO };
        let g_dv = world.apply_pull(position, dt);
        let next_v = velocity + g_dv + (cmd_v + swim_up) * (FREE_FALL_THRUST_GAIN * dt).clamp(0.0, 1.0);
        let next_pos = position + (velocity + next_v) * (0.5 * dt);
        let toward_crust = next_v.dot(surface_up) <= 0.0;
        if toward_crust && world.surface_contact(next_pos, 1.0).landable() {
            self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
            return self.origin.advance(dt, next_pos, stride, gait, surface_up, world);
        }
        self.trajectory = EvaTrajectory::FreeFall(next_v);
        next_pos
    }
}

impl<F: GravitationalFlight> GravitationalFlight for ZeroGFlight<F> {
    fn jump(&mut self) {
        self.ascend_queued = true;
        self.origin.jump();
    }

    fn ground(&mut self) {
        self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
        self.ascend_queued = false;
        self.origin.ground();
    }

    fn inherit_velocity(&mut self, velocity: Vec3) {
        self.trajectory = EvaTrajectory::FreeFall(velocity);
        self.ascend_queued = false;
    }

    fn apply_envelope(&mut self, envelope: BodyEnvelope) {
        self.origin.apply_envelope(envelope);
    }

    fn advance(
        &mut self,
        dt: f32,
        position: Vec3,
        stride: Vec3,
        gait: &dyn LocomotionGait,
        surface_up: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        let up_kick = std::mem::take(&mut self.ascend_queued);
        if let EvaTrajectory::FreeFall(velocity) = self.trajectory {
            return self.advance_free_fall(velocity, dt, position, stride, up_kick, gait, surface_up, world);
        }
        if world.apply_pull(position, 1.0).length_squared() > 1e-4 {
            self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
            return self.origin.advance(dt, position, stride, gait, surface_up, world);
        }
        let EvaTrajectory::Inertial(drift) = self.trajectory else {
            return position;
        };
        let cmd_v = if dt > 1e-6 { stride / dt } else { Vec3::ZERO };
        let swim_up = if up_kick { surface_up * EVA_SWIM_SPEED } else { Vec3::ZERO };
        let damped = drift * (1.0 - (EVA_DRAG * dt).clamp(0.0, 1.0));
        let next_v = damped + (cmd_v + swim_up) * (3.5 * dt).clamp(0.0, 1.0);
        let clamped = if next_v.length_squared() > MAX_EVA_DRIFT * MAX_EVA_DRIFT {
            next_v.normalize() * MAX_EVA_DRIFT
        } else {
            next_v
        };
        self.trajectory = EvaTrajectory::Inertial(clamped);
        position + clamped * dt
    }
}
