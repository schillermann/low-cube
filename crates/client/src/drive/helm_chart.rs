use glam::Vec3;
use world::{CelestialAtlas, HullWireframe, OpticMount, PilotOrder, PlanetaryWorld, VehicleAssembly};
use super::clearance::{HullClearance, PadClearance};
use super::kinematics::FlightKinematics;
use super::space_step::PadContact;
use super::touchdown_trace::TouchdownTrace;
use super::rocket::OverdriveReadout;
use super::transfer_arc::{FlipBurnReadout, NavigationCourse};

/// Immutable telemetry packet for the Solar-Chart modal and Nose-Camera flight director (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct OrrerySnapshot {
    atlas: CelestialAtlas,
    kinematics: FlightKinematics,
    course: NavigationCourse,
}

impl OrrerySnapshot {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_kinematics(
        atlas: CelestialAtlas,
        kinematics: FlightKinematics,
        course: NavigationCourse,
    ) -> Self {
        Self { atlas, kinematics, course }
    }

    pub const fn new(
        atlas: CelestialAtlas,
        ship_pos: Vec3,
        ship_motion: (Vec3, Vec3),
        course: NavigationCourse,
    ) -> Self {
        Self::with_kinematics(
            atlas,
            FlightKinematics::new(ship_pos, ship_motion.0, ship_motion.1),
            course,
        )
    }

    /// Transfers `(atlas, ship_pos, (nose_axis, velocity), course)` to a HUD view without getters.
    pub fn transfer<R>(
        self,
        f: impl FnOnce(CelestialAtlas, Vec3, (Vec3, Vec3), NavigationCourse) -> R,
    ) -> R {
        self.kinematics
            .transfer(|pos, nose, vel| f(self.atlas, pos, (nose, vel), self.course))
    }

    /// Transfers `(atlas, FlightKinematics, course)` to Nose-Camera flight overlays without getters.
    pub fn transfer_flight<R>(
        self,
        f: impl FnOnce(CelestialAtlas, FlightKinematics, NavigationCourse) -> R,
    ) -> R {
        f(self.atlas, self.kinematics, self.course)
    }
}

/// Immutable telemetry packet for the Belly-Camera ventral radar, touchdown ghost, and target brackets (`<= 4` fields).
#[derive(Clone, Copy, Debug)]
pub struct BellySnapshot {
    clearance: PadClearance,
    trace: TouchdownTrace,
    course: NavigationCourse,
    ship_pos: Vec3,
}

impl BellySnapshot {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        clearance: PadClearance,
        trace: TouchdownTrace,
        course: NavigationCourse,
        ship_pos: Vec3,
    ) -> Self {
        Self { clearance, trace, course, ship_pos }
    }

    /// Transfers `(clearance, touchdown_trace, course, ship_pos)` to a HUD view without getters.
    pub fn transfer<R>(
        self,
        f: impl FnOnce(PadClearance, TouchdownTrace, NavigationCourse, Vec3) -> R,
    ) -> R {
        f(self.clearance, self.trace, self.course, self.ship_pos)
    }
}

/// Polymorphic hull-optic HUD telemetry eliminating `Option` across cockpit, nose, belly, and flank channels.
#[derive(Clone, Copy, Debug)]
pub enum OpticTelemetry {
    Silent,
    Nose(OrrerySnapshot, HullWireframe, (f32, f32, OverdriveReadout)),
    Belly(BellySnapshot, HullWireframe, (f32, f32, f32, OverdriveReadout)),
    Flank(HullWireframe, (f32, f32, f32, OverdriveReadout)),
}

/// Encapsulated celestial atlas, plotted `NavigationCourse`, ventral `PadClearance`, and `TouchdownTrace` (`<= 4` fields).
#[derive(Clone, Copy, Debug)]
pub struct HelmChart {
    atlas: CelestialAtlas,
    course: NavigationCourse,
    pad: PadClearance,
    trace: TouchdownTrace,
}

impl HelmChart {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        atlas: CelestialAtlas,
        course: NavigationCourse,
        pad: PadClearance,
        trace: TouchdownTrace,
    ) -> Self {
        Self { atlas, course, pad, trace }
    }

    pub fn boarded(assembly: &VehicleAssembly, world: &dyn PlanetaryWorld) -> Self {
        let atlas = world.celestial_atlas();
        let pad = HullClearance::at_pose(assembly, Vec3::ZERO).sample_pad(atlas, world);
        let trace = TouchdownTrace::sample(assembly, Vec3::ZERO, pad, world);
        Self::new(atlas, NavigationCourse::Uncharted, pad, trace)
    }

    pub fn install_course(&mut self, course: NavigationCourse) {
        self.course = course;
    }

    pub fn shift_frame(&mut self, delta: Vec3, world: &dyn PlanetaryWorld) {
        self.course.shift_frame(delta);
        self.trace = self.trace.shifted_by(delta);
        self.atlas = world.celestial_atlas();
        self.course.sync_ephemeris(self.atlas);
    }

    pub(super) fn sync_flight(
        &mut self,
        assembly: &VehicleAssembly,
        velocity: Vec3,
        contact: PadContact,
        world: &dyn PlanetaryWorld,
    ) {
        self.atlas = world.celestial_atlas();
        self.course.sync_ephemeris(self.atlas);
        if let PadContact::Grounded { surface_up, .. } = contact {
            if velocity.length_squared() <= 1e-4 {
                self.pad = PadClearance::GravityWell { altitude: 0.0, range_rate: 0.0 };
                self.trace = TouchdownTrace::grounded(assembly, surface_up, velocity);
                return;
            }
        }
        self.pad = HullClearance::at_pose(assembly, velocity).sample_pad(self.atlas, world);
        self.trace = TouchdownTrace::sample(assembly, velocity, self.pad, world);
    }

    pub fn mark_target(
        &mut self,
        rays: ((Vec3, Vec3), (Vec3, Vec3)),
        ship_state: (Vec3, Vec3),
        world: &dyn PlanetaryWorld,
    ) -> bool {
        self.atlas = world.celestial_atlas();
        self.course.mark_along(rays, ship_state, world)
    }

    pub fn cockpit_snapshot(&self, assembly: &VehicleAssembly, velocity: Vec3) -> OrrerySnapshot {
        self.cockpit_snapshot_with_accel(assembly, velocity, 0.0)
    }

    pub fn cockpit_snapshot_with_accel(
        &self,
        assembly: &VehicleAssembly,
        velocity: Vec3,
        max_accel: f32,
    ) -> OrrerySnapshot {
        let nose = assembly.normal().normalize_or_zero();
        OrrerySnapshot::with_kinematics(
            self.atlas,
            FlightKinematics::calibrated(assembly.origin(), nose, velocity, max_accel),
            self.course,
        )
    }

    pub fn flip_burn_readout(
        &self,
        assembly: &VehicleAssembly,
        velocity: Vec3,
        live_accel: f32,
    ) -> FlipBurnReadout {
        match self.course {
            NavigationCourse::Uncharted => FlipBurnReadout::Inactive,
            NavigationCourse::Charted(ref arc) => {
                arc.sample_flip_burn_with_accel(assembly.origin(), velocity, assembly.normal(), live_accel)
            }
        }
    }

    pub fn optic_telemetry(
        &self,
        mount: OpticMount,
        assembly: &VehicleAssembly,
        velocity: Vec3,
        order: &PilotOrder,
        dynamics: (f32, (f32, f32), OverdriveReadout),
    ) -> OpticTelemetry {
        let (max_accel, (g_load, onset_g), overdrive) = dynamics;
        let pos = assembly.origin();
        let speed = velocity.length();
        match mount {
            OpticMount::RocketNose => OpticTelemetry::Nose(
                self.cockpit_snapshot_with_accel(assembly, velocity, max_accel),
                assembly.sample_wireframe(order),
                (g_load, onset_g, overdrive),
            ),
            OpticMount::RocketBelly => OpticTelemetry::Belly(
                BellySnapshot::new(self.pad, self.trace, self.course, pos),
                assembly.sample_wireframe(order),
                (speed, g_load, onset_g, overdrive),
            ),
            OpticMount::RocketSideLeft
            | OpticMount::RocketSideRight
            | OpticMount::RocketSideFore
            | OpticMount::RocketSideAft => {
                OpticTelemetry::Flank(assembly.sample_wireframe(order), (speed, g_load, onset_g, overdrive))
            }
            _ => OpticTelemetry::Silent,
        }
    }
}
