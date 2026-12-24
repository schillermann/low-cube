use glam::Vec3;
use world::PlanetaryWorld;
use crate::envelope::BodyEnvelope;
use crate::eva_hull::{EvaContact, EvaHullGuard, EvaHullSurvey, HandholdStride};
use crate::flight::GravitationalFlight;
use crate::gait::LocomotionGait;

const EVA_PUSH_OFF_SPEED: f32 = 2.6;
const PUSH_OFF_CLEAR_SPEED: f32 = 0.45;
const HANDHOLD_GRIP_GAIN: f32 = 10.0;
const JETPACK_ACCEL: f32 = 6.5;
const JETPACK_ASCEND_BURST: f32 = 2.4;
const JETPACK_MAX_SPEED: f32 = 8.5;

/// Polymorphic EVA velocity regime (`Inertial` local `0 g` drift vs. `FreeFall` inherited ship velocity).
#[derive(Clone, Copy, Debug)]
enum EvaTrajectory {
    Inertial(Vec3),
    FreeFall(Vec3),
}

impl EvaTrajectory {
    const fn velocity(self) -> Vec3 {
        match self {
            Self::Inertial(v) | Self::FreeFall(v) => v,
        }
    }

    const fn with_velocity(self, vel: Vec3) -> Self {
        match self {
            Self::Inertial(_) => Self::Inertial(vel),
            Self::FreeFall(_) => Self::FreeFall(vel),
        }
    }

    const fn free_fall(self) -> bool {
        matches!(self, Self::FreeFall(_))
    }
}

/// Polymorphic EVA magnetic boot switch and exterior hull-normal latch (`Disengaged`, `Armed`, or `Latched`).
#[derive(Clone, Copy, Debug)]
enum MagBootLatch {
    Disengaged,
    Armed,
    Latched(Vec3),
}

impl MagBootLatch {
    const fn toggled(self) -> Self {
        match self {
            Self::Disengaged => Self::Armed,
            Self::Armed | Self::Latched(_) => Self::Disengaged,
        }
    }

    const fn armed(self) -> bool {
        !matches!(self, Self::Disengaged)
    }

    const fn latched(self) -> bool {
        matches!(self, Self::Latched(_))
    }

    const fn latched_up(self) -> Option<Vec3> {
        match self {
            Self::Latched(up) => Some(up),
            Self::Disengaged | Self::Armed => None,
        }
    }

    const fn active_up(self, fallback: Vec3) -> Vec3 {
        match self {
            Self::Latched(up) => up,
            Self::Disengaged | Self::Armed => fallback,
        }
    }

    const fn released_to_armed(self) -> Self {
        match self {
            Self::Disengaged => Self::Disengaged,
            Self::Armed | Self::Latched(_) => Self::Armed,
        }
    }
}

/// Queued push-off impulse, 3D gaze direction, and worn jetpack availability (`3` fields).
#[derive(Clone, Copy, Debug)]
struct EvaPilotCue {
    ascend_queued: bool,
    gaze: Vec3,
    jetpack_equipped: bool,
}

impl EvaPilotCue {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(ascend_queued: bool, gaze: Vec3, jetpack_equipped: bool) -> Self {
        Self { ascend_queued, gaze, jetpack_equipped }
    }

    const fn calm() -> Self {
        Self::new(false, Vec3::NEG_Z, false)
    }

    fn take_kick(&mut self) -> bool {
        std::mem::take(&mut self.ascend_queued)
    }
}

/// `GravitationalFlight` decorator enabling realistic `0 g` EVA drift, hull handholds, push-off, and Mag-Boots (`4` fields).
pub struct ZeroGFlight<F> {
    origin: F,
    trajectory: EvaTrajectory,
    boots: MagBootLatch,
    cue: EvaPilotCue,
}

impl<F> ZeroGFlight<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_state(origin: F, trajectory: EvaTrajectory, boots: MagBootLatch, cue: EvaPilotCue) -> Self {
        Self { origin, trajectory, boots, cue }
    }

    pub const fn wrapping(origin: F) -> Self {
        Self::with_state(origin, EvaTrajectory::Inertial(Vec3::ZERO), MagBootLatch::Disengaged, EvaPilotCue::calm())
    }

    fn step_vacuum(
        &mut self,
        dt: f32,
        position: Vec3,
        stride: Vec3,
        up_kick: bool,
        on_crust: bool,
        surface_up: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, Vec3) {
        let velocity = self.trajectory.velocity();
        let active_up = self.boots.active_up(surface_up);
        let contact = EvaHullSurvey::new(active_up, world).contact(position, self.boots.armed());
        let g_dv = if on_crust { Vec3::ZERO } else { world.apply_pull(position, dt) };
        match contact {
            EvaContact::MagLatched { hull_normal, surface_vel, standoff_target } => {
                let rel_v = velocity - surface_vel;
                if up_kick {
                    self.boots = self.boots.released_to_armed();
                    let next_v = surface_vel + hull_normal * EVA_PUSH_OFF_SPEED + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(hull_normal, world).step_clear(position, delta, next_v);
                }
                if rel_v.dot(hull_normal) > PUSH_OFF_CLEAR_SPEED {
                    self.boots = self.boots.released_to_armed();
                    let next_v = velocity + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(hull_normal, world).step_clear(position, delta, next_v);
                }
                self.boots = MagBootLatch::Latched(hull_normal);
                let tangent_stride = stride - hull_normal * stride.dot(hull_normal);
                let (base_pos, pull) = if (standoff_target - position).length_squared() > 1e-4 {
                    (standoff_target, Vec3::ZERO)
                } else {
                    (position, -hull_normal * (0.45 * dt))
                };
                let delta = tangent_stride + pull + surface_vel * dt;
                let (next_pos, _) = EvaHullGuard::new(hull_normal, world).step_clear(base_pos, delta, surface_vel);
                (next_pos, surface_vel)
            }
            EvaContact::Handhold { away_normal, surface_vel } => {
                self.boots = self.boots.released_to_armed();
                let rel_v = velocity - surface_vel;
                if up_kick {
                    let push = HandholdStride::new(active_up, self.cue.gaze).push_off(away_normal, EVA_PUSH_OFF_SPEED);
                    let next_v = surface_vel + push + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v);
                }
                if rel_v.dot(away_normal) > PUSH_OFF_CLEAR_SPEED {
                    let next_v = velocity + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v);
                }
                let crawl = HandholdStride::new(active_up, self.cue.gaze).crawl_along(stride, away_normal, dt);
                let blend = (HANDHOLD_GRIP_GAIN * dt).clamp(0.0, 1.0);
                let next_v = surface_vel + rel_v.lerp(crawl, blend) + g_dv;
                let delta = (velocity + next_v) * (0.5 * dt);
                EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v)
            }
            EvaContact::FreeDrift => {
                self.boots = self.boots.released_to_armed();
                let mut jet_dv = Vec3::ZERO;
                if self.cue.jetpack_equipped {
                    if stride.length_squared() > 1e-6 {
                        jet_dv += stride.normalize() * (JETPACK_ACCEL * dt);
                    }
                    if up_kick {
                        jet_dv += active_up * JETPACK_ASCEND_BURST;
                    }
                }
                let mut next_v = velocity + g_dv + jet_dv;
                if self.cue.jetpack_equipped && jet_dv.length_squared() > 0.0 && next_v.length() > JETPACK_MAX_SPEED {
                    next_v = next_v.normalize() * JETPACK_MAX_SPEED;
                }
                let delta = (velocity + next_v) * (0.5 * dt);
                EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v)
            }
        }
    }
}

impl<F: GravitationalFlight> GravitationalFlight for ZeroGFlight<F> {
    fn jump(&mut self) {
        self.cue.ascend_queued = true;
        self.origin.jump();
    }

    fn ground(&mut self) {
        self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
        self.boots = self.boots.released_to_armed();
        self.cue.ascend_queued = false;
        self.origin.ground();
    }

    fn inherit_velocity(&mut self, velocity: Vec3) {
        self.trajectory = EvaTrajectory::FreeFall(velocity);
        self.boots = self.boots.released_to_armed();
        self.cue.ascend_queued = false;
    }

    fn apply_envelope(&mut self, envelope: BodyEnvelope) {
        self.origin.apply_envelope(envelope);
    }

    fn toggle_mag_boots(&mut self) -> bool {
        self.boots = self.boots.toggled();
        true
    }

    fn disarm_mag_boots(&mut self) {
        self.boots = MagBootLatch::Disengaged;
    }

    fn sync_jetpack(&mut self, equipped: bool) {
        self.cue.jetpack_equipped = equipped;
        self.origin.sync_jetpack(equipped);
    }

    fn mag_boots_armed(&self) -> bool {
        self.boots.armed()
    }

    fn mag_boots_latched(&self) -> bool {
        self.boots.latched()
    }

    fn latched_hull_up(&self) -> Option<Vec3> {
        self.boots.latched_up()
    }

    fn orient_gaze(&mut self, facing: Vec3) {
        if facing.length_squared() > 1e-4 {
            self.cue.gaze = facing.normalize();
        }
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
        let up_kick = self.cue.take_kick();
        let on_crust = world.surface_contact(position, 1.0).landable();
        if !self.trajectory.free_fall() && on_crust && world.apply_pull(position, 1.0).length_squared() > 1e-4 {
            self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
            self.boots = self.boots.released_to_armed();
            return self.origin.advance(dt, position, stride, gait, surface_up, world);
        }
        let (next_pos, guarded_v) = self.step_vacuum(dt, position, stride, up_kick, on_crust, surface_up, world);
        if self.trajectory.free_fall() {
            let toward_crust = guarded_v.dot(surface_up) <= 0.0;
            if toward_crust && world.surface_contact(next_pos, 1.0).landable() {
                self.trajectory = EvaTrajectory::Inertial(Vec3::ZERO);
                self.boots = self.boots.released_to_armed();
                return self.origin.advance(dt, next_pos, stride, gait, surface_up, world);
            }
        }
        self.trajectory = self.trajectory.with_velocity(guarded_v);
        next_pos
    }
}
