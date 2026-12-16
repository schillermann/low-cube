mod console;
mod seat_allowance;

use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld, VehicleAssembly};
use crate::attire::{BodyPose, LimbFrame, TabletPresentation};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls};
use crate::drive::{VehiclePilot, WheelRelease};
use crate::order::LocomotionOrder;
use crate::posture::AvatarPosture;
use super::deck::DeckFooting;
use super::sight::AvatarSight;
use super::span::BodySpan;
use self::console::CockpitConsole;
pub use self::seat_allowance::{AnySurfaceSeat, ExplicitSeatAllowance, SeatAllowance};

/// Polymorphic cockpit interaction transition (`Mounted`, `Perched`, or `ReleasedToDeck` in flight).
#[derive(Clone, Copy, Debug)]
pub(super) enum SeatTransition {
    Mounted(Vec3),
    Perched(Vec3),
    ReleasedToDeck(Vec3),
}

/// Encapsulated cockpit seating, ship-deck footing, and console optics (`3` private fields).
pub(super) struct CockpitBerth {
    pilot: VehiclePilot,
    footing: DeckFooting,
    console: CockpitConsole,
}

impl CockpitBerth {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        pilot: VehiclePilot,
        footing: DeckFooting,
        console: CockpitConsole,
    ) -> Self {
        Self { pilot, footing, console }
    }

    pub(super) fn pedestrian() -> Self {
        Self::new(VehiclePilot::Pedestrian, DeckFooting::Planetary, CockpitConsole::cockpit())
    }

    pub(super) const fn standing(&self) -> bool { self.pilot.standing() }
    pub(super) const fn driving(&self) -> bool { self.pilot.driving() }
    pub(super) const fn riding(&self) -> bool { self.pilot.riding() }

    pub(super) fn blend_subtick(&mut self, alpha: f32) {
        self.pilot.blend_subtick(alpha);
    }

    pub(super) fn shape_pose(&self, pose: BodyPose) -> BodyPose {
        self.pilot.shape_pose(pose)
    }

    pub(super) fn pilot_craft(&self) -> world::PilotCraft {
        self.pilot.pilot_craft()
    }

    pub(super) fn active_hull(&self, world: &dyn PlanetaryWorld) -> Option<(world::CraftIdentity, world::CraftPose)> {
        self.pilot.active_hull(world).or_else(|| self.footing.active_hull(world))
    }

    pub(super) fn emit(&self, target: &mut dyn MeshTarget) {
        self.pilot.emit(target);
    }

    pub(super) fn present_vessel(&self, sink: &mut dyn world::VesselSink) {
        self.pilot.present_vessel(sink);
    }

    pub(super) fn push_hull_camera_rays(&self, out: &mut Vec<(Vec3, Vec3, Vec3)>) -> u8 {
        self.console.push_hull_camera_rays(&self.pilot, out)
    }

    pub(super) fn cockpit_screen_feed(&self) -> Option<(world::CockpitScreen, (Vec3, Vec3, Vec3, f32))> {
        self.console.cockpit_screen_feed(&self.pilot)
    }

    pub(super) fn launch_triptych(&self) -> Option<world::LaunchTriptych> {
        self.pilot.launch_triptych()
    }

    pub(super) fn intercom_gimbal(&self) -> Option<Option<(f32, f32)>> {
        self.console.intercom_gimbal(&self.pilot)
    }

    pub(super) fn solar_chart_snapshot(&self) -> Option<(crate::drive::OrrerySnapshot, f32, bool)> {
        self.pilot.solar_chart_snapshot()
    }

    pub(super) fn install_course(&mut self, course: crate::drive::NavigationCourse) {
        self.pilot.install_course(course);
    }

    pub(super) fn driving_state(&self) -> Option<(Vec3, Vec3)> {
        self.pilot.driving_state()
    }

    pub(super) fn apply_frame_handoff(&mut self, handoff: world::FrameHandoff, world: &dyn PlanetaryWorld) -> Option<Vec3> {
        self.pilot.apply_frame_handoff(handoff, world)
    }

    pub(super) fn mark_nose_target(&mut self, world: &dyn PlanetaryWorld) -> bool {
        let Some(rays) = self.console.nose_sight_rays(&self.pilot) else {
            return false;
        };
        self.pilot.mark_nose_target(rays, world)
    }

    pub(super) fn hull_camera_lens(&self) -> Option<(Vec3, Vec3, Vec3, f32)> {
        self.console.hull_camera_lens(&self.pilot)
    }

    pub(super) fn rotate_view(&mut self, dx: f32, dy: f32, sight_line: &mut AvatarSight) {
        self.console.rotate_view(&self.pilot, dx, dy, sight_line);
    }

    pub(super) fn step_console(&mut self, dt: f32) { self.console.step(dt); }
    pub(super) fn close_controls_tablet(&mut self) { self.console.close_slate(); }
    pub(super) fn snap_stowed_controls_tablet(&mut self) { self.console.snap_stowed_slate(); }
    pub(super) const fn controls_tablet_open(&self) -> bool { self.console.slate_open() }
    pub(super) const fn controls_tablet_visible(&self) -> bool { self.console.slate_visible() }
    pub(super) const fn controls_tablet_presentation(&self) -> TabletPresentation {
        self.console.slate_presentation()
    }

    pub(super) fn emit_controls_tablet(
        &self,
        view_frame: &LimbFrame,
        bindings: &ActionBindings,
        target: &mut dyn MeshTarget,
    ) {
        self.console.emit_controls_tablet(&self.pilot, view_frame, bindings, target);
    }

    pub(super) fn emit_hud(
        &self,
        posture: AvatarPosture,
        sight: &AvatarSight,
        bindings: &ActionBindings,
        vp: Mat4,
        aspect: f32,
        target: &mut dyn MeshTarget,
    ) {
        self.console.emit_hud(&self.pilot, posture, sight, bindings, vp, aspect, target);
    }

    pub(super) fn handle_cockpit_trigger(&mut self, trigger: InputTrigger, bindings: &ActionBindings) -> bool {
        self.console.handle_trigger(&mut self.pilot, trigger, bindings)
    }

    pub(super) fn step_aboard(
        &mut self,
        pos: Vec3,
        order: &LocomotionOrder,
        pace: f32,
        player_height: f32,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> Option<(Vec3, Vec3)> {
        self.footing.step_aboard(pos, order, pace, player_height, dt, world)
    }

    fn mount_with_momentum(
        &mut self,
        assembly: VehicleAssembly,
        momentum: (Vec3, Vec3),
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        self.footing.reset();
        let (pos, heading) = self.pilot.mount_with_momentum(assembly, momentum.0, momentum.1, world);
        self.console.select_channel(self.pilot.helm_optic_channel());
        sight_line.anchor_vehicle_heading(heading);
        if self.pilot.free_look() {
            sight_line.constrain_shoulders(false, 0.0);
        }
        pos
    }

    pub(super) fn interact_seated(
        &mut self,
        eye: Vec3,
        view_dir: Vec3,
        sight_line: &mut AvatarSight,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<SeatTransition> {
        if self.pilot.driving() {
            if let Some(release) = self.pilot.release_wheel(world) {
                self.console.reset();
                return Some(match release {
                    WheelRelease::Perched(perch_pos) => {
                        sight_line.constrain_shoulders(true, 1.42);
                        SeatTransition::Perched(perch_pos)
                    }
                    WheelRelease::FreeDeck { craft, world_pos, local_pos } => {
                        self.footing = DeckFooting::boarded(craft, local_pos);
                        sight_line.constrain_shoulders(false, 0.0);
                        SeatTransition::ReleasedToDeck(world_pos)
                    }
                });
            }
        }
        if self.pilot.seated() {
            if let Some(assembly) = world.board_vehicle(eye, view_dir, true) {
                let pos = self.mount_with_momentum(assembly, (Vec3::ZERO, Vec3::ZERO), sight_line, world);
                return Some(SeatTransition::Mounted(pos));
            }
        }
        None
    }

    pub(super) fn perch(
        &mut self,
        eye: Vec3,
        view_dir: Vec3,
        allowance: &dyn SeatAllowance,
        sight_line: &mut AvatarSight,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<Vec3> {
        if let Some(momentum) = self.footing.active_flight_momentum(world) {
            if let Some(assembly) = world.board_vehicle(eye, view_dir, true) {
                self.console.reset();
                return Some(self.mount_with_momentum(assembly, momentum, sight_line, world));
            }
        }
        if let Some((craft, local_seat, frame)) = world.board_passenger_seat(eye, view_dir) {
            self.console.reset();
            self.footing.reset();
            let (pos, heading) = self.pilot.mount_passenger(craft, local_seat, frame);
            sight_line.anchor_vehicle_heading(heading);
            return Some(pos);
        }
        let perch = world.board_vehicle(eye, view_dir, false)?;
        if !allowance.admit(&perch, eye, view_dir, world) {
            return None;
        }
        self.console.reset();
        Some(self.mount_with_momentum(perch, (Vec3::ZERO, Vec3::ZERO), sight_line, world))
    }

    pub(super) fn reconcile_helm(&mut self, sight_line: &mut AvatarSight, world: &mut dyn PlanetaryWorld) -> Option<Vec3> {
        let fallback = self.pilot.reconcile_helm(world)?;
        self.console.reset();
        sight_line.constrain_shoulders(false, 0.0);
        Some(fallback)
    }

    pub(super) fn drain_flight_residue(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.pilot.drain_flight_residue(world)
    }

    pub(super) fn step_driving(
        &mut self,
        dt: f32,
        cargo_mass: f32,
        controls: &dyn KeyboardControls,
        span: BodySpan,
        posture: AvatarPosture,
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) -> Option<(BodySpan, AvatarPosture, bool)> {
        self.pilot.sync_cargo_ballast(cargo_mass);
        let was_riding = self.pilot.riding();
        let (seat_pos, seat_up, steer_px) = self.pilot.step(dt, controls, world)?;
        let next_span = if was_riding && self.pilot.riding() {
            span.advanced(seat_pos)
        } else {
            BodySpan::anchored(seat_pos)
        };
        let (next_posture, ground_flight) = if self.pilot.standing() {
            self.console.reset();
            sight_line.constrain_shoulders(false, 0.0);
            sight_line.reorient_surface(seat_up, dt);
            (AvatarPosture::standing(), true)
        } else {
            sight_line.constrain_shoulders(!self.pilot.free_look(), 1.42);
            if steer_px.abs() > 1e-5 {
                sight_line.steer_vehicle(steer_px);
            }
            sight_line.reorient_cockpit(seat_up, dt);
            let (g_load, onset_g) = (self.pilot.proper_g_load(), self.pilot.high_g_onset());
            (posture.crouch_down(dt).sustain_high_g(g_load, onset_g, dt), false)
        };
        Some((next_span, next_posture, ground_flight))
    }

    pub(super) fn park_helmed_craft(&mut self, world: &mut dyn PlanetaryWorld) {
        if self.pilot.driving() {
            let _ = self.pilot.release_wheel(world);
            self.console.reset();
        }
    }
}
