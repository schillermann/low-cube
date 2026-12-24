use glam::Vec3;
use world::PlanetaryWorld;
use crate::envelope::BodyEnvelope;
use crate::eva_hull::{EvaContact, EvaHullGuard, EvaHullSurvey, HandholdStride, MagBootLock};
use crate::eva_jetpack::{EvaJetpackDrive, EvaPilotCue, EvaTrajectory};
use crate::flight::GravitationalFlight;
use crate::gait::LocomotionGait;

const EVA_PUSH_OFF_SPEED: f32 = 2.6;
const JETPACK_PUSH_OFF_SPEED: f32 = 1.5;
const PUSH_OFF_CLEAR_SPEED: f32 = 0.45;
const HANDHOLD_GRIP_GAIN: f32 = 10.0;

/// `GravitationalFlight` decorator enabling realistic `0 g` EVA drift, hull handholds, push-off, and Mag-Boots (`4` fields).
pub struct ZeroGFlight<F> {
    origin: F,
    trajectory: EvaTrajectory,
    boots: MagBootLock,
    cue: EvaPilotCue,
}

impl<F> ZeroGFlight<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_state(origin: F, trajectory: EvaTrajectory, boots: MagBootLock, cue: EvaPilotCue) -> Self {
        Self { origin, trajectory, boots, cue }
    }

    pub const fn wrapping(origin: F) -> Self {
        Self::with_state(origin, EvaTrajectory::resting(), MagBootLock::disengaged(), EvaPilotCue::calm())
    }

    fn step_jetpack(
        &mut self,
        dt: f32,
        velocity: Vec3,
        anchor: Vec3,
        g_dv: Vec3,
        stride: Vec3,
        vertical: f32,
        boosted: bool,
        active_up: Vec3,
    ) -> Vec3 {
        let drive = if boosted { EvaJetpackDrive::cold_gas_boost() } else { EvaJetpackDrive::cold_gas() };
        let (vel, firing) = drive.step_free_drift(
            dt, velocity, anchor, g_dv, stride, vertical, self.cue.gaze(), active_up,
        );
        if firing { self.cue.thrust_jetpack(boosted); } else { self.cue.release_jetpack(); }
        vel
    }

    fn step_vacuum(
        &mut self,
        dt: f32,
        position: Vec3,
        stride: Vec3,
        up_kick: bool,
        vertical: f32,
        boosted: bool,
        on_crust: bool,
        surface_up: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, Vec3) {
        let velocity = self.trajectory.velocity();
        let active_up = self.boots.active_up(surface_up);
        let contact = EvaHullSurvey::new(active_up, world).contact(position, self.boots.armed());
        let g_dv = if on_crust { Vec3::ZERO } else { world.apply_pull(position, dt) };
        let push_speed = if self.cue.jetpack_equipped() { JETPACK_PUSH_OFF_SPEED } else { EVA_PUSH_OFF_SPEED };
        match contact {
            EvaContact::MagSurface { hull_normal, surface_vel, standoff_target, clearance } => {
                self.cue.release_jetpack();
                self.trajectory = self.trajectory.with_anchor(surface_vel);
                let rel_v = velocity - surface_vel;
                if up_kick {
                    self.boots = self.boots.release_contact();
                    let next_v = surface_vel + hull_normal * push_speed + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(hull_normal, world).step_clear(position, delta, next_v);
                }
                self.boots = self.boots.engage_exterior(hull_normal, clearance, rel_v.dot(hull_normal));
                if !self.boots.active_contact() {
                    let next_v = velocity + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(hull_normal, world).step_clear(position, delta, next_v);
                }
                let (base_pos, delta, next_v) = self.boots.step_exterior(
                    position, velocity, stride, hull_normal, surface_vel, standoff_target, dt,
                );
                EvaHullGuard::new(hull_normal, world).step_clear(base_pos, delta, next_v)
            }
            EvaContact::Handhold { away_normal, surface_vel } => {
                self.trajectory = self.trajectory.with_anchor(surface_vel);
                self.boots = self.boots.release_contact();
                if self.cue.jetpack_equipped() {
                    let next_v = self.step_jetpack(dt, velocity, surface_vel, g_dv, stride, vertical, boosted, active_up);
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v);
                }
                self.cue.release_jetpack();
                let rel_v = velocity - surface_vel;
                if up_kick {
                    let push = HandholdStride::new(active_up, self.cue.gaze()).push_off(away_normal, push_speed);
                    let next_v = surface_vel + push + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v);
                }
                if rel_v.dot(away_normal) > PUSH_OFF_CLEAR_SPEED {
                    let next_v = velocity + g_dv;
                    let delta = (velocity + next_v) * (0.5 * dt);
                    return EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v);
                }
                let crawl = HandholdStride::new(active_up, self.cue.gaze()).crawl_along(stride, away_normal, dt);
                let blend = (HANDHOLD_GRIP_GAIN * dt).clamp(0.0, 1.0);
                let next_v = surface_vel + rel_v.lerp(crawl, blend) + g_dv;
                let delta = (velocity + next_v) * (0.5 * dt);
                EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v)
            }
            EvaContact::FreeDrift => {
                self.boots = self.boots.release_contact();
                let next_v = if self.cue.jetpack_equipped() {
                    self.step_jetpack(dt, velocity, self.trajectory.anchor(), g_dv, stride, vertical, boosted, active_up)
                } else {
                    self.cue.release_jetpack();
                    velocity + g_dv
                };
                let delta = (velocity + next_v) * (0.5 * dt);
                EvaHullGuard::new(active_up, world).step_clear(position, delta, next_v)
            }
        }
    }
}

impl<F: GravitationalFlight> GravitationalFlight for ZeroGFlight<F> {
    fn jump(&mut self) {
        self.cue.queue_ascend();
        self.origin.jump();
    }

    fn ground(&mut self) {
        self.trajectory = EvaTrajectory::resting();
        self.boots = self.boots.release_contact();
        self.cue.clear_ascend();
        self.cue.release_jetpack();
        self.origin.ground();
    }

    fn inherit_velocity(&mut self, velocity: Vec3, reference_velocity: Vec3) {
        self.trajectory = EvaTrajectory::FreeFall { velocity, anchor: reference_velocity };
        self.cue.clear_ascend();
        self.cue.release_jetpack();
    }

    fn apply_envelope(&mut self, envelope: BodyEnvelope) { self.origin.apply_envelope(envelope); }

    fn toggle_mag_boots(&mut self) -> bool {
        self.boots = self.boots.toggle();
        true
    }

    fn disarm_mag_boots(&mut self) { self.boots = self.boots.disarm(); }

    fn sync_jetpack(&mut self, equipped: bool) {
        self.cue.set_jetpack(equipped);
        self.origin.sync_jetpack(equipped);
    }

    fn command_vertical_thrust(&mut self, vertical: f32) {
        self.cue.set_vertical(vertical);
    }

    fn jetpack_firing(&self) -> bool {
        self.cue.jetpack_firing() || self.origin.jetpack_firing()
    }

    fn mag_boot_lock(&self) -> MagBootLock { self.boots }
    fn sync_mag_boots(&mut self, boots: MagBootLock) { self.boots = boots; }
    fn orient_gaze(&mut self, facing: Vec3) { self.cue.set_gaze(facing); }

    fn advance(
        &mut self,
        dt: f32,
        position: Vec3,
        stride: Vec3,
        gait: &dyn LocomotionGait,
        surface_up: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        self.cue.decay_plume(dt);
        let up_kick = self.cue.take_kick();
        let vertical = self.cue.take_vertical();
        let on_crust = world.surface_contact(position, 1.0).landable();
        if !self.trajectory.free_fall() && on_crust && world.apply_pull(position, 1.0).length_squared() > 1e-4 {
            self.trajectory = EvaTrajectory::resting();
            self.boots = self.boots.release_contact();
            self.cue.release_jetpack();
            return self.origin.advance(dt, position, stride, gait, surface_up, world);
        }
        let (next_pos, guarded_v) = self.step_vacuum(
            dt, position, stride, up_kick, vertical, gait.boosted(), on_crust, surface_up, world,
        );
        if self.trajectory.free_fall() {
            let toward_crust = guarded_v.dot(surface_up) <= 0.0;
            if toward_crust && world.surface_contact(next_pos, 1.0).landable() {
                self.trajectory = EvaTrajectory::resting();
                self.boots = self.boots.release_contact();
                self.cue.release_jetpack();
                return self.origin.advance(dt, next_pos, stride, gait, surface_up, world);
            }
        }
        self.trajectory = self.trajectory.with_velocity(guarded_v);
        next_pos
    }
}
