use glam::{Mat3, Quat, Vec3};
use world::{HullOptic, MeshTarget, OpticMount, PlanetaryWorld, VehicleAssembly};
use crate::attire::BodyPose;
use crate::controls::KeyboardControls;
use super::helm_chart::OpticTelemetry;
use super::rocket::RocketDrive;
use super::track::FaceContact;
use super::wheeled::WheeledDrive;
use super::{CraftDrive, SEAT_EYE_SUPPORT};

/// Polymorphic outcome of releasing a vehicle helm (`Perched` on ground, `Harnessed` at `> 2 G`, or `FreeDeck` in flight).
pub(super) enum HelmRelease {
    Perched(HelmedCraft),
    Harnessed {
        craft: world::CraftIdentity,
        local_seat: Vec3,
        seat_frame: (Vec3, Vec3, Vec3),
    },
    FreeDeck {
        craft: world::CraftIdentity,
        world_pos: Vec3,
        local_pos: Vec3,
    },
}

/// Active helmed vehicle uniting `VehicleAssembly`, polymorphic `CraftDrive`, and sub-tick origin span.
pub struct HelmedCraft {
    pub(super) assembly: VehicleAssembly,
    pub(super) drive: Box<dyn CraftDrive>,
    origin_span: (Vec3, f32),
}

impl HelmedCraft {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(assembly: VehicleAssembly, drive: Box<dyn CraftDrive>, origin_span: (Vec3, f32)) -> Self {
        Self { assembly, drive, origin_span }
    }

    pub fn boarded_in(assembly: VehicleAssembly, world: &dyn PlanetaryWorld) -> Self {
        Self::boarded_with_momentum(assembly, Vec3::ZERO, Vec3::ZERO, world)
    }

    pub fn boarded_with_momentum(
        assembly: VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> Self {
        let origin = assembly.origin();
        let drive: Box<dyn CraftDrive> = if assembly.spacefaring() {
            Box::new(RocketDrive::boarded_with_momentum(&assembly, linear_vel, angular_vel, world))
        } else {
            Box::new(WheeledDrive::parked())
        };
        Self::new(assembly, drive, (origin, 1.0))
    }

    pub const fn identity(&self) -> world::CraftIdentity { self.assembly.identity() }
    pub fn shape_pilot_pose(&self, pose: BodyPose) -> BodyPose {
        self.drive.shape_pilot_pose(pose.with_surface_rotation(self.body_rotation()))
    }
    pub fn free_look(&self) -> bool { self.drive.free_look() }
    pub fn proper_g_load(&self) -> f32 { self.drive.proper_g_load() }
    pub fn high_g_onset(&self) -> f32 { self.drive.high_g_onset(&self.assembly) }
    pub fn sync_cargo_ballast(&mut self, cargo_mass: f32) { self.drive.sync_cargo_ballast(cargo_mass); }
    pub fn drain_flight_residue(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.drive.drain_flight_residue(world)
    }
    pub fn helm_optic_channel(&self) -> u8 { self.drive.helm_optic_channel(&self.assembly) }
    pub fn chassis_up(&self) -> Vec3 { self.assembly.normal().normalize_or_zero() }
    pub fn blend_subtick(&mut self, alpha: f32) { self.origin_span.1 = alpha.clamp(0.0, 1.0); }
    pub fn toggle_retro_flip(&mut self) -> super::RetroFlipOutcome {
        self.drive.toggle_retro_flip(&self.assembly)
    }
    pub fn toggle_flight_guidance(&mut self) -> bool { self.drive.toggle_flight_guidance(&self.assembly) }
    pub fn toggle_landing_gear(&mut self) -> bool { self.drive.toggle_landing_gear(&self.assembly) }
    pub fn gear_stowed(&self) -> bool { self.drive.gear_stowed() }
    pub fn toggle_engine(&mut self) -> bool {
        !self.assembly.crane_clamped() && self.assembly.gate_docked().is_none() && self.drive.toggle_engine()
    }
    pub fn cutoff_engine(&mut self) { self.drive.cutoff_engine(); }
    pub fn toggle_overdrive(&mut self) -> bool { self.drive.toggle_overdrive(&self.assembly) }
    pub fn engine_ignition(&self) -> super::EngineIgnition { self.drive.engine_ignition() }
    pub fn guidance_readout(&self) -> crate::menu::GuidanceReadout { self.drive.guidance_readout() }
    pub fn flip_burn_readout(&self) -> super::FlipBurnReadout { self.drive.flip_burn_readout(&self.assembly) }
    pub fn launch_caution(&self) -> super::LaunchCaution { self.drive.launch_caution() }
    pub fn solar_chart_snapshot(&self) -> Option<(super::OrrerySnapshot, f32, bool)> {
        self.drive.solar_chart_snapshot(&self.assembly)
    }
    pub fn install_course(&mut self, course: super::NavigationCourse) {
        self.drive.install_course(course);
    }
    pub fn flight_state(&self) -> (Vec3, Vec3) {
        (self.assembly.origin(), self.drive.space_velocity())
    }
    pub fn apply_frame_handoff(&mut self, handoff: world::FrameHandoff, world: &dyn PlanetaryWorld) -> Vec3 {
        let next_origin = handoff.next_pos();
        self.assembly.translate_to(next_origin);
        self.origin_span = (next_origin, 1.0);
        self.drive.apply_handoff(handoff.next_vel(), handoff.pos_shift(), world);
        let up = self.assembly.normal().normalize_or_zero();
        next_origin + up * (SEAT_EYE_SUPPORT + 0.12 + self.assembly.seat_floor_offset())
    }
    pub fn mark_nose_target(&mut self, rays: ((Vec3, Vec3), (Vec3, Vec3)), world: &dyn PlanetaryWorld) -> bool {
        self.drive.mark_nose_target(rays, &self.assembly, world)
    }
    pub fn optic_telemetry(&self, mount: OpticMount) -> OpticTelemetry {
        self.drive.optic_telemetry(mount, &self.assembly)
    }

    pub fn visual_pose(&self) -> world::CraftPose {
        let (prev, alpha) = self.origin_span;
        let cur = self.assembly.origin();
        let visual_origin = if (cur - prev).length_squared() > 36_000_000.0 {
            cur
        } else {
            prev.lerp(cur, alpha)
        };
        let (m0, m1) = self.drive.motion_channels();
        self.assembly.pose().with_origin(visual_origin).with_motion(m0, m1)
    }

    pub fn camera_views(&self, out: &mut Vec<HullOptic>) {
        let visual_shift = self.visual_pose().origin() - self.assembly.origin();
        let start = out.len();
        self.assembly.push_camera_views(out);
        for view in &mut out[start..] {
            *view = view.shifted(visual_shift);
        }
    }

    pub fn cockpit_screen_feed(&self) -> Option<(world::CockpitScreen, (Vec3, Vec3, Vec3))> {
        let visual_shift = self.visual_pose().origin() - self.assembly.origin();
        let (screen, (eye, fwd, up)) = self.assembly.cockpit_screen_feed()?;
        Some((screen.shifted(visual_shift), (eye + visual_shift, fwd, up)))
    }

    pub fn launch_triptych(&self) -> Option<world::LaunchTriptych> {
        let visual_shift = self.visual_pose().origin() - self.assembly.origin();
        self.assembly.launch_triptych().map(|t| t.shifted(visual_shift))
    }

    pub fn pilot_craft(&self) -> world::PilotCraft {
        if self.assembly.crane_clamped() {
            world::PilotCraft::Pedestrian
        } else {
            world::PilotCraft::Driving(world::DrivenCraft::new(0, self.assembly.identity(), self.visual_pose()))
        }
    }

    pub fn body_rotation(&self) -> Quat {
        let up = self.assembly.normal().normalize_or_zero();
        let raw_fwd = self.assembly.heading();
        let fwd = (raw_fwd - up * raw_fwd.dot(up)).normalize_or_zero();
        let right = fwd.cross(up).normalize_or_zero();
        Quat::from_mat3(&Mat3::from_cols(right, up, -fwd)).normalize()
    }

    pub fn perch_position(&self) -> Vec3 {
        self.assembly.origin() + self.assembly.normal().normalize_or_zero() * (SEAT_EYE_SUPPORT + 0.12)
    }

    pub fn seat_intact(&self, world: &dyn PlanetaryWorld) -> bool {
        FaceContact::new(self.assembly.origin()).seat_intact(world)
    }

    pub fn seat_position(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        let origin = self.assembly.origin();
        if self.assembly.crane_clamped() || self.assembly.gate_docked().is_some() || Self::orbital_at(origin, world) {
            let up = self.assembly.normal().normalize_or_zero();
            return origin + up * (SEAT_EYE_SUPPORT + 0.12 + self.assembly.seat_floor_offset());
        }
        let up = world.surface_up_at(origin);
        FaceContact::new(origin).ground(SEAT_EYE_SUPPORT, world) + up * (0.12 + self.assembly.seat_floor_offset())
    }

    pub fn step(
        &mut self,
        dt: f32,
        controls: &dyn KeyboardControls,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, Vec3, f32) {
        if self.assembly.crane_clamped() || self.assembly.gate_docked().is_some() {
            return (self.seat_position(world), self.chassis_up(), 0.0);
        }
        let prev_origin = self.assembly.origin();
        let out = self.drive.advance(&mut self.assembly, dt, controls, world);
        self.origin_span = (prev_origin, 1.0);
        out
    }

    pub fn emit(&self, target: &mut dyn MeshTarget) {
        if self.assembly.crane_clamped() { return; }
        let pose = self.visual_pose();
        self.assembly.emit_driven_at(pose.origin(), pose.wheel_spin(), pose.steer_turn(), target);
    }

    pub fn present_vessel(&self, sink: &mut dyn world::VesselSink) {
        if !self.assembly.crane_clamped() {
            sink.receive_vessel(self.assembly.blueprint(), self.visual_pose());
        }
    }
}
