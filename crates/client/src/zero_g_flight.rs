use glam::Vec3;
use world::PlanetaryWorld;
use crate::envelope::BodyEnvelope;
use crate::flight::GravitationalFlight;
use crate::gait::LocomotionGait;

const EVA_SWIM_SPEED: f32 = 4.8;
const VACUUM_EVA_DRAG: f32 = 0.08;
const EVA_THRUST_GAIN: f32 = 2.0;
const MAX_EVA_DRIFT: f32 = 12.0;
const FREE_FALL_THRUST_GAIN: f32 = 2.5;
const MAX_EVA_SUBSTEP: f32 = 0.18;
const EVA_BODY_RADIUS: f32 = 0.18;

/// Exterior solid-hull collision guard blocking vacuum EVA penetration through spacecraft hulls while allowing open hatches (`2` fields).
struct EvaHullGuard<'a> {
    surface_up: Vec3,
    world: &'a dyn PlanetaryWorld,
}

impl<'a> EvaHullGuard<'a> {
    const fn new(surface_up: Vec3, world: &'a dyn PlanetaryWorld) -> Self {
        Self { surface_up, world }
    }

    fn blocked_probes(&self, eye: Vec3) -> u8 {
        let up = if self.surface_up.length_squared() > 1e-4 {
            self.surface_up.normalize()
        } else {
            Vec3::Y
        };
        let ref_axis = if up.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let right = up.cross(ref_axis).normalize_or_zero();
        let fwd = right.cross(up).normalize_or_zero();
        let mut hits = 0u8;
        for h in [0.12f32, 0.0, -0.55, -1.05, -1.42] {
            let spine = eye + up * h;
            if self.world.opaque_at(spine) {
                hits = hits.saturating_add(1);
            }
            for dir in [right, -right, fwd, -fwd] {
                if self.world.opaque_at(spine + dir * EVA_BODY_RADIUS) {
                    hits = hits.saturating_add(1);
                }
            }
        }
        hits
    }

    fn step_clear(&self, origin: Vec3, delta: Vec3, velocity: Vec3) -> (Vec3, Vec3) {
        let dist = delta.length();
        if dist <= 1e-6 {
            return (origin, velocity);
        }
        let steps = ((dist / MAX_EVA_SUBSTEP).ceil() as usize).clamp(1, 24);
        let inc = delta / (steps as f32);
        let mut cur = origin;
        let mut vel = velocity;
        for _ in 0..steps {
            let base_hits = self.blocked_probes(cur);
            let full = cur + inc;
            let full_hits = self.blocked_probes(full);
            if full_hits == 0 || full_hits < base_hits {
                cur = full;
                continue;
            }
            let mut moved = cur;
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                let comp = inc.dot(axis);
                if comp.abs() <= 1e-6 {
                    continue;
                }
                let cand = moved + axis * comp;
                let cand_hits = self.blocked_probes(cand);
                if cand_hits == 0 || cand_hits < base_hits {
                    moved = cand;
                } else if vel.dot(axis) * comp > 0.0 {
                    vel -= axis * vel.dot(axis);
                }
            }
            if moved == cur {
                break;
            }
            cur = moved;
        }
        (cur, vel)
    }
}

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
        let delta = (velocity + next_v) * (0.5 * dt);
        let (next_pos, guarded_v) = EvaHullGuard::new(surface_up, world).step_clear(position, delta, next_v);
        let toward_crust = guarded_v.dot(surface_up) <= 0.0;
        if toward_crust && world.surface_contact(next_pos, 1.0).landable() {
            self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
            return self.origin.advance(dt, next_pos, stride, gait, surface_up, world);
        }
        self.trajectory = EvaTrajectory::FreeFall(guarded_v);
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
        let on_crust = world.surface_contact(position, 1.0).landable();
        if on_crust && world.apply_pull(position, 1.0).length_squared() > 1e-4 {
            self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
            return self.origin.advance(dt, position, stride, gait, surface_up, world);
        }
        let EvaTrajectory::Inertial(drift) = self.trajectory else {
            return position;
        };
        let cmd_v = if dt > 1e-6 { stride / dt } else { Vec3::ZERO };
        let swim_up = if up_kick { surface_up * EVA_SWIM_SPEED } else { Vec3::ZERO };
        let g_dv = if on_crust { Vec3::ZERO } else { world.apply_pull(position, dt) };
        let damped = drift * (1.0 - (VACUUM_EVA_DRAG * dt).clamp(0.0, 1.0));
        let next_v = damped + g_dv + (cmd_v + swim_up) * (EVA_THRUST_GAIN * dt).clamp(0.0, 1.0);
        let clamped = if next_v.length_squared() > MAX_EVA_DRIFT * MAX_EVA_DRIFT {
            next_v.normalize() * MAX_EVA_DRIFT
        } else {
            next_v
        };
        let (next_pos, guarded_v) = EvaHullGuard::new(surface_up, world).step_clear(
            position,
            clamped * dt,
            clamped,
        );
        self.trajectory = EvaTrajectory::Inertial(guarded_v);
        next_pos
    }
}
