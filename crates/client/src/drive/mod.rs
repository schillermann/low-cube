mod brake_phase;
mod clearance;
mod crane_dock;
mod egress;
mod helm_chart;
mod helmed;
mod kinematics;
mod pad_stiction;
mod passenger;
mod pilot;
mod reentry_step;
mod road;
mod rocket;
mod space_step;
mod touchdown_trace;
mod track;
mod transfer_arc;
mod wheeled;
#[cfg(test)]
mod camera_look_tests;
#[cfg(test)]
mod expanse_acoustics_tests;
#[cfg(test)]
mod expanse_hull_tests;
#[cfg(test)]
mod expanse_tests;
#[cfg(test)]
mod flight_director_tests;
#[cfg(test)]
mod hard_scifi_sandbox_tests;
#[cfg(test)]
mod hollow_nozzle_tests;
#[cfg(test)]
mod liftoff_tests;
#[cfg(test)]
mod lunar_tests;
#[cfg(test)]
mod multiplayer_tests;
#[cfg(test)]
mod nozzle_tests;
#[cfg(test)]
mod optic_scale_tests;
#[cfg(test)]
mod orrery_route_tests;
#[cfg(test)]
mod boarding_bridge_tests;
#[cfg(test)]
mod preview_vessel_tests;
#[cfg(test)]
mod rcs_guidance_tests;
#[cfg(test)]
mod rocket_pose_tests;
#[cfg(test)]
mod rocket_tests;
#[cfg(test)]
mod seam_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wireframe_hud_tests;

use glam::Vec3;
use world::{OpticMount, PlanetaryWorld, VehicleAssembly};
use crate::attire::BodyPose;
use crate::controls::{KeyboardControls, LocomotionTarget};
pub use self::brake_phase::BrakePhase;
#[cfg(test)]
pub use self::clearance::{HullClearance, PadClearance};
pub use self::crane_dock::CraneDockStatus;
pub use self::helm_chart::{BellySnapshot, OpticTelemetry, OrrerySnapshot};
pub use self::kinematics::FlightKinematics;
#[cfg(test)]
pub use self::kinematics::BurnVector;
pub use self::touchdown_trace::{TOUCHDOWN_NODES, TouchdownFootprint, TouchdownTrace};
#[cfg(test)]
pub use self::touchdown_trace::TouchdownTone;
pub use self::helmed::HelmedCraft;
pub use self::pilot::VehiclePilot;
pub use self::transfer_arc::{
    ARC_NODES, CourseMode, FlipBurnReadout, NavigationCourse, TransferArc,
};
pub use self::rocket::{EngineIgnition, LaunchCaution, OverdrivePhase, OverdriveReadout};
#[cfg(test)]
pub use self::transfer_arc::{BrachistochroneArc, CourseProfile, SymplecticOrbit};

pub(super) const SEAT_EYE_SUPPORT: f32 = 1.0;

/// Outcome of toggling retrograde flip-and-burn attitude alignment on a craft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetroFlipOutcome {
    Rejected,
    Engaged,
    Cancelled,
}

/// Polymorphic propulsion strategy driving a `HelmedCraft` without car-vs-rocket type inspection.
pub trait CraftDrive: Send + Sync {
    fn motion_channels(&self) -> (f32, f32);
    fn shape_pilot_pose(&self, pose: BodyPose) -> BodyPose;
    fn free_look(&self) -> bool;
    fn proper_g_load(&self) -> f32 { 0.0 }
    fn sync_cargo_ballast(&mut self, _cargo_mass: f32) {}
    fn drain_flight_residue(&mut self, _world: &mut dyn PlanetaryWorld) -> bool { false }
    fn helm_optic_channel(&self, _assembly: &VehicleAssembly) -> u8 { 0 }
    fn toggle_retro_flip(&mut self, _assembly: &VehicleAssembly) -> RetroFlipOutcome {
        RetroFlipOutcome::Rejected
    }
    fn toggle_flight_guidance(&mut self, _assembly: &VehicleAssembly) -> bool { false }
    fn toggle_landing_gear(&mut self, _assembly: &VehicleAssembly) -> bool { false }
    fn gear_stowed(&self) -> bool { false }
    fn toggle_engine(&mut self) -> bool { false }
    fn cutoff_engine(&mut self) {}
    fn toggle_overdrive(&mut self, _assembly: &VehicleAssembly) -> bool { false }
    fn high_g_onset(&self, assembly: &VehicleAssembly) -> f32 {
        if assembly.crash_couch_equipped() { 8.5 } else { 4.0 }
    }
    fn engine_ignition(&self) -> EngineIgnition { EngineIgnition::Online }
    fn guidance_readout(&self) -> crate::menu::GuidanceReadout { crate::menu::GuidanceReadout::Absent }
    fn flip_burn_readout(&self, _assembly: &VehicleAssembly) -> FlipBurnReadout { FlipBurnReadout::Inactive }
    fn launch_caution(&self) -> LaunchCaution { LaunchCaution::Clear }
    fn solar_chart_snapshot(&self, _assembly: &VehicleAssembly) -> Option<(OrrerySnapshot, f32, bool)> { None }
    fn install_course(&mut self, _course: NavigationCourse) {}
    fn space_velocity(&self) -> Vec3 { Vec3::ZERO }
    fn flight_dynamics(&self, _assembly: &VehicleAssembly) -> (Vec3, Vec3, Vec3) {
        (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO)
    }
    fn apply_handoff(&mut self, _next_vel: Vec3, _pos_shift: Vec3, _world: &dyn PlanetaryWorld) {}
    fn mark_nose_target(
        &mut self,
        _rays: ((Vec3, Vec3), (Vec3, Vec3)),
        _assembly: &VehicleAssembly,
        _world: &dyn PlanetaryWorld,
    ) -> bool {
        false
    }
    fn optic_telemetry(&self, _mount: OpticMount, _assembly: &VehicleAssembly) -> OpticTelemetry {
        OpticTelemetry::Silent
    }
    fn advance(
        &mut self,
        assembly: &mut VehicleAssembly,
        dt: f32,
        controls: &dyn KeyboardControls,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, Vec3, f32);
}

/// Polymorphic outcome of releasing the cockpit helm (`Perched`, `Harnessed` at `> 2 G`, or `FreeDeck` in flight).
#[derive(Clone, Copy, Debug)]
pub enum WheelRelease {
    Perched(Vec3),
    Harnessed(Vec3),
    FreeDeck {
        craft: world::CraftIdentity,
        world_pos: Vec3,
        local_pos: Vec3,
    },
}

/// Immutable acceleration restraint keeping crew strapped into a crash couch during high-G burns (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct GForceHarness {
    max_proper_accel: f32,
}

impl GForceHarness {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(max_proper_accel: f32) -> Self {
        Self { max_proper_accel }
    }

    pub(super) const fn seat_belt() -> Self {
        Self::new(2.0 * 9.81)
    }

    pub(super) fn restrains(self, proper_accel: Vec3) -> bool {
        proper_accel.length_squared() > self.max_proper_accel * self.max_proper_accel
    }
}

/// Encapsulated cockpit pedal and steering command captured from `KeyboardControls`.
pub(super) struct PedalInput {
    throttle: f32,
    steer: f32,
    handbrake: bool,
}

impl PedalInput {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(throttle: f32, steer: f32, handbrake: bool) -> Self {
        Self { throttle, steer, handbrake }
    }

    pub(super) const fn idle() -> Self {
        Self::new(0.0, 0.0, false)
    }

    pub(super) fn transfer<R>(&self, f: impl FnOnce(f32, f32, bool) -> R) -> R {
        f(self.throttle, self.steer, self.handbrake)
    }

    pub(super) fn dismount_requested(&self) -> bool {
        self.throttle.abs() > 0.1 || self.steer.abs() > 0.1
    }

    pub(super) fn dismount_vector(&self, fwd: Vec3, right: Vec3) -> Vec3 {
        (fwd * self.throttle + right * self.steer).normalize_or_zero()
    }
}

impl LocomotionTarget for PedalInput {
    fn travel(&mut self, direction: Vec3) {
        (self.throttle, self.steer) = (direction.y, direction.x);
    }
    fn jump(&mut self) { self.handbrake = true; }
    fn sneak(&mut self) { self.handbrake = true; }
    fn sprint(&mut self) {}
}
