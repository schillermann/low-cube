use glam::Vec3;
use world::{CraftIdentity, HullOptic, MeshTarget, OpticMount, PilotCraft, PlanetaryWorld, VehicleAssembly};
use crate::controls::KeyboardControls;
use super::helmed::HelmRelease;
use super::passenger::PassengerBerth;
use super::track::FaceContact;
use super::{HelmedCraft, PedalInput, WheelRelease, SEAT_EYE_SUPPORT};

/// Polymorphic avatar driving and passenger state avoiding `Option<HelmedCraft>`.
pub enum VehiclePilot {
    Pedestrian,
    Perch(HelmedCraft),
    Passenger(PassengerBerth),
    Driving(HelmedCraft),
}

impl VehiclePilot {
    pub const fn standing(&self) -> bool { matches!(self, Self::Pedestrian) }
    pub const fn seated(&self) -> bool { matches!(self, Self::Perch(_) | Self::Passenger(_)) }
    pub const fn driving(&self) -> bool { matches!(self, Self::Driving(_)) }
    pub const fn riding(&self) -> bool { matches!(self, Self::Driving(_) | Self::Passenger(_)) }

    fn driving_map<T>(&self, fallback: T, query: impl FnOnce(&HelmedCraft) -> T) -> T {
        match self {
            Self::Driving(craft) => query(craft),
            _ => fallback,
        }
    }

    pub fn free_look(&self) -> bool { self.driving_map(false, HelmedCraft::free_look) }
    pub fn helm_optic_channel(&self) -> u8 { self.driving_map(0, HelmedCraft::helm_optic_channel) }
    pub fn high_g_onset(&self) -> f32 { self.driving_map(4.0, HelmedCraft::high_g_onset) }

    fn driving_toggle(&mut self, action: impl FnOnce(&mut HelmedCraft) -> bool) -> bool {
        match self {
            Self::Driving(craft) => action(craft),
            _ => false,
        }
    }

    pub fn toggle_retro_flip(&mut self) -> bool { self.driving_toggle(HelmedCraft::toggle_retro_flip) }
    pub fn toggle_flight_guidance(&mut self) -> bool { self.driving_toggle(HelmedCraft::toggle_flight_guidance) }
    pub fn toggle_landing_gear(&mut self) -> bool { self.driving_toggle(HelmedCraft::toggle_landing_gear) }
    pub fn gear_stowed(&self) -> bool { self.driving_map(false, HelmedCraft::gear_stowed) }
    pub fn toggle_boarding_ladder(&mut self) -> bool { self.driving_toggle(HelmedCraft::toggle_boarding_ladder) }
    pub fn toggle_engine(&mut self) -> bool { self.driving_toggle(HelmedCraft::toggle_engine) }
    pub fn cutoff_engine(&mut self) {
        if let Self::Driving(craft) = self {
            craft.cutoff_engine();
        }
    }
    pub fn toggle_overdrive(&mut self) -> bool { self.driving_toggle(HelmedCraft::toggle_overdrive) }
    pub fn engine_ignition(&self) -> super::EngineIgnition { self.driving_map(super::EngineIgnition::Online, HelmedCraft::engine_ignition) }

    pub fn guidance_readout(&self) -> crate::menu::GuidanceReadout {
        self.driving_map(crate::menu::GuidanceReadout::Absent, HelmedCraft::guidance_readout)
    }

    pub fn proper_g_load(&self, world: &dyn PlanetaryWorld) -> f32 {
        match self {
            Self::Driving(craft) => craft.proper_g_load(),
            Self::Passenger(berth) => berth.proper_g_load(world),
            _ => 0.0,
        }
    }

    pub fn sync_cargo_ballast(&mut self, cargo_mass: f32) {
        if let Self::Driving(craft) = self {
            craft.sync_cargo_ballast(cargo_mass);
        }
    }

    pub fn drain_flight_residue(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        match self {
            Self::Driving(craft) => craft.drain_flight_residue(world),
            _ => false,
        }
    }

    pub fn flip_burn_readout(&self) -> super::FlipBurnReadout { self.driving_map(super::FlipBurnReadout::Inactive, HelmedCraft::flip_burn_readout) }
    pub fn launch_caution(&self) -> super::LaunchCaution { self.driving_map(super::LaunchCaution::Clear, HelmedCraft::launch_caution) }
    pub fn solar_chart_snapshot(&self) -> Option<(super::OrrerySnapshot, f32, bool)> { self.driving_map(None, HelmedCraft::solar_chart_snapshot) }

    pub fn install_course(&mut self, course: super::NavigationCourse) {
        if let Self::Driving(craft) = self {
            craft.install_course(course);
        }
    }

    pub fn driving_state(&self) -> Option<(Vec3, Vec3)> {
        match self {
            Self::Driving(craft) | Self::Perch(craft) => Some(craft.flight_state()),
            _ => None,
        }
    }

    pub fn apply_frame_handoff(&mut self, handoff: world::FrameHandoff, world: &dyn PlanetaryWorld) -> Option<Vec3> {
        match self {
            Self::Driving(craft) | Self::Perch(craft) => Some(craft.apply_frame_handoff(handoff, world)),
            Self::Passenger(berth) => {
                let (next_berth, eye_pos) = berth.apply_handoff(handoff);
                *self = Self::Passenger(next_berth);
                Some(eye_pos)
            }
            Self::Pedestrian => None,
        }
    }

    pub fn active_hull(&self, world: &dyn PlanetaryWorld) -> Option<(CraftIdentity, world::CraftPose)> {
        match self {
            Self::Driving(craft) if craft.identity().assigned() => {
                Some((craft.identity(), craft.visual_pose()))
            }
            Self::Passenger(berth) if berth.craft_id().assigned() => {
                world.resolve_deck_pose(berth.craft_id()).map(|(pose, _)| (berth.craft_id(), pose))
            }
            _ => None,
        }
    }

    pub fn mark_nose_target(&mut self, rays: ((Vec3, Vec3), (Vec3, Vec3)), world: &dyn PlanetaryWorld) -> bool {
        match self {
            Self::Driving(craft) => craft.mark_nose_target(rays, world),
            _ => false,
        }
    }

    pub fn optic_telemetry(&self, mount: OpticMount) -> super::OpticTelemetry {
        match self {
            Self::Driving(craft) => craft.optic_telemetry(mount),
            _ => super::OpticTelemetry::Silent,
        }
    }

    pub fn camera_views(&self, out: &mut Vec<HullOptic>) {
        if let Self::Driving(craft) = self {
            craft.camera_views(out);
        }
    }

    pub fn collected_views(&self) -> Vec<HullOptic> {
        let mut views = Vec::new();
        self.camera_views(&mut views);
        views
    }
    pub fn cockpit_screen_feed(&self) -> Option<(world::CockpitScreen, (Vec3, Vec3, Vec3))> {
        match self { Self::Driving(c) | Self::Perch(c) => c.cockpit_screen_feed(), _ => None }
    }
    pub fn optic_strip(&self, cameras: u8) -> crate::menu::BoundStrip {
        if self.cockpit_screen_feed().is_some() {
            crate::menu::BoundStrip::exterior(cameras)
        } else {
            crate::menu::BoundStrip::with_intercom(cameras)
        }
    }
    pub fn launch_triptych(&self) -> Option<world::LaunchTriptych> {
        match self { Self::Driving(c) | Self::Perch(c) => c.launch_triptych(), _ => None }
    }

    pub fn mount_with_momentum(
        &mut self,
        assembly: VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, Vec3) {
        let heading = assembly.heading();
        let drivable = assembly.drivable();
        let craft = HelmedCraft::boarded_with_momentum(assembly, linear_vel, angular_vel, world);
        let pos = if drivable { craft.seat_position(world) } else { craft.perch_position() };
        *self = if drivable { Self::Driving(craft) } else { Self::Perch(craft) };
        (pos, heading)
    }

    pub fn mount_passenger(
        &mut self,
        craft: CraftIdentity,
        local_seat: Vec3,
        frame: (Vec3, Vec3, Vec3),
    ) -> (Vec3, Vec3) {
        let (berth, eye_pos, heading) = PassengerBerth::mounted(craft, local_seat, frame);
        *self = Self::Passenger(berth);
        (eye_pos, heading)
    }

    pub fn reconcile_helm(&mut self, world: &mut dyn PlanetaryWorld) -> Option<Vec3> {
        let revoked_id = match self {
            Self::Driving(craft) => Some(craft.identity()),
            _ => None,
        }?;
        if !world.helm_revoked(revoked_id) {
            return None;
        }
        let fallback = match std::mem::replace(self, Self::Pedestrian) {
            Self::Driving(craft) => FaceContact::new(craft.perch_position()).ground(SEAT_EYE_SUPPORT, world),
            _ => Vec3::ZERO,
        };
        Some(fallback)
    }

    pub fn shape_pose(&self, pose: crate::attire::BodyPose) -> crate::attire::BodyPose {
        match self {
            Self::Pedestrian => pose,
            Self::Perch(craft) => pose.with_surface_rotation(craft.body_rotation()).with_seated(1.0),
            Self::Passenger(berth) => berth.shape_pose(pose),
            Self::Driving(craft) => craft.shape_pilot_pose(pose),
        }
    }

    pub fn release_wheel(&mut self, world: &mut dyn PlanetaryWorld) -> Option<WheelRelease> {
        if let Self::Driving(craft) = std::mem::replace(self, Self::Pedestrian) {
            match craft.release_wheel(world) {
                HelmRelease::Perched(perch_craft) => {
                    let pos = perch_craft.perch_position();
                    *self = Self::Perch(perch_craft);
                    Some(WheelRelease::Perched(pos))
                }
                HelmRelease::Harnessed { craft, local_seat, seat_frame } => {
                    let (eye_pos, _) = self.mount_passenger(craft, local_seat, seat_frame);
                    Some(WheelRelease::Harnessed(eye_pos))
                }
                HelmRelease::FreeDeck { craft, world_pos, local_pos } => {
                    Some(WheelRelease::FreeDeck { craft, world_pos, local_pos })
                }
            }
        } else {
            None
        }
    }

    pub fn step(
        &mut self,
        dt: f32,
        controls: &dyn KeyboardControls,
        world: &dyn PlanetaryWorld,
    ) -> Option<(Vec3, Vec3, f32)> {
        match self {
            Self::Pedestrian => None,
            Self::Perch(craft) => {
                if !craft.seat_intact(world) {
                    let pos = FaceContact::new(craft.perch_position()).ground(SEAT_EYE_SUPPORT, world);
                    let up = world.surface_up_at(pos);
                    *self = Self::Pedestrian;
                    return Some((pos, up, 0.0));
                }
                let mut pedals = PedalInput::idle();
                controls.drive_locomotion(Vec3::Y, Vec3::X, &mut pedals);
                if pedals.dismount_requested() {
                    let exit = craft.dismount_with(&pedals, world);
                    let up = world.surface_up_at(exit);
                    *self = Self::Pedestrian;
                    Some((exit, up, 0.0))
                } else {
                    Some((craft.perch_position(), craft.chassis_up(), 0.0))
                }
            }
            Self::Passenger(berth) => {
                let mut pedals = PedalInput::idle();
                controls.drive_locomotion(Vec3::Y, Vec3::X, &mut pedals);
                let (next_berth, pos, up, steer_px) = berth.step(&pedals, world);
                *self = match next_berth {
                    Some(b) => Self::Passenger(b),
                    None => Self::Pedestrian,
                };
                Some((pos, up, steer_px))
            }
            Self::Driving(craft) => Some(craft.step(dt, controls, world)),
        }
    }

    pub fn emit(&self, target: &mut dyn MeshTarget) {
        if let Self::Driving(craft) = self {
            craft.emit(target);
        }
    }

    pub fn present_vessel(&self, sink: &mut dyn world::VesselSink) {
        if let Self::Driving(craft) = self {
            craft.present_vessel(sink);
        }
    }

    pub fn blend_subtick(&mut self, alpha: f32) {
        if let Self::Driving(craft) = self {
            craft.blend_subtick(alpha);
        }
    }

    pub fn pilot_craft(&self) -> PilotCraft {
        match self {
            Self::Driving(craft) => craft.pilot_craft(),
            Self::Pedestrian | Self::Perch(_) | Self::Passenger(_) => PilotCraft::Pedestrian,
        }
    }
}
