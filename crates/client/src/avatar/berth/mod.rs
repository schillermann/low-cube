mod console;
#[cfg(test)]
mod console_tests;
mod seat_allowance;
mod seating;

use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld};
use crate::attire::{BodyPose, LimbFrame, TabletPresentation};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls};
use crate::drive::VehiclePilot;
use crate::eva_hull::MagBootLock;
use crate::order::LocomotionOrder;
use crate::posture::AvatarPosture;
use super::deck::{DeckFooting, DeckStep};
use super::sight::AvatarSight;
use super::span::BodySpan;
use self::console::CockpitConsole;
pub use self::seat_allowance::{AnySurfaceSeat, CabinSeatAllowance, SeatAllowance};
use self::seating::CockpitSeating;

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
    pub(super) const fn aboard_deck(&self) -> bool { self.footing.aboard() }

    pub(super) fn blend_subtick(&mut self, alpha: f32) { self.pilot.blend_subtick(alpha); }
    pub(super) fn shape_pose(&self, pose: BodyPose) -> BodyPose { self.pilot.shape_pose(pose) }
    pub(super) fn pilot_craft(&self) -> world::PilotCraft { self.pilot.pilot_craft() }
    pub(super) fn survivor_stance(&self) -> world::SurvivorStance { self.console.survivor_stance(&self.pilot) }

    pub(super) fn active_hull(&self, world: &dyn PlanetaryWorld) -> Option<(world::CraftIdentity, world::CraftPose)> {
        self.pilot.active_hull(world).or_else(|| self.footing.active_hull(world))
    }

    pub(super) fn emit(&self, target: &mut dyn MeshTarget) { self.pilot.emit(target); }
    pub(super) fn present_vessel(&self, sink: &mut dyn world::VesselSink) { self.pilot.present_vessel(sink); }

    pub(super) fn push_hull_camera_rays(&self, out: &mut Vec<(Vec3, Vec3, Vec3)>) -> u8 {
        self.console.push_hull_camera_rays(&self.pilot, out)
    }

    pub(super) fn cockpit_screen_feed(&self) -> Option<(world::CockpitScreen, (Vec3, Vec3, Vec3, f32))> {
        self.console.cockpit_screen_feed(&self.pilot)
    }

    pub(super) fn launch_triptych(&self) -> Option<world::LaunchTriptych> {
        self.pilot.launch_triptych()
    }

    pub(super) fn intercom_portrait(&self) -> crate::menu::IntercomPortrait {
        self.console.intercom_portrait(&self.pilot)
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
    pub(super) fn trigger_visor_boot(&mut self) { self.console.trigger_visor_boot(); }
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
        canvas: crate::menu::AspectCanvas,
        bindings: &ActionBindings,
        target: &mut dyn MeshTarget,
    ) {
        self.console.emit_controls_tablet(&self.pilot, view_frame, canvas, bindings, target);
    }

    pub(super) fn emit_hud(
        &self,
        posture: AvatarPosture,
        suit: crate::menu::SuitTelemetry,
        sight: &AvatarSight,
        bindings: &ActionBindings,
        vp: Mat4,
        frame: crate::surface::DisplayFrame,
        target: &mut dyn MeshTarget,
    ) {
        self.console.emit_hud(&self.pilot, posture, suit, sight, bindings, vp, frame, target);
    }

    pub(super) fn handle_cockpit_trigger(&mut self, trigger: InputTrigger, bindings: &ActionBindings) -> bool {
        self.console.handle_trigger(&mut self.pilot, trigger, bindings)
    }

    pub(super) fn sync_visor_cues(&mut self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) {
        let desk = if self.pilot.driving() {
            crate::menu::DeskAimReadout::Absent
        } else {
            crate::menu::DeskAimReadout::from_option(world.aimed_rig_control(eye, view_dir))
        };
        let dock = self.pilot.crane_dock_status(world);
        self.console.sync_cues(desk, dock);
    }

    pub(super) fn toggle_crane_dock(&mut self, world: &mut dyn PlanetaryWorld) -> Option<Vec3> {
        let pos = self.pilot.toggle_crane_dock(world)?;
        let dock = self.pilot.crane_dock_status(world);
        self.console.sync_cues(crate::menu::DeskAimReadout::Absent, dock);
        Some(pos)
    }

    pub(super) fn step_aboard(
        &mut self,
        pos: Vec3,
        order: &LocomotionOrder,
        pace: f32,
        player_height: f32,
        suit_gear: (MagBootLock, bool),
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> DeckStep {
        self.footing.step_aboard(pos, order, pace, player_height, suit_gear, dt, world)
    }

    pub(super) fn interact_seated(
        &mut self,
        eye: Vec3,
        view_dir: Vec3,
        sight_line: &mut AvatarSight,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<SeatTransition> {
        CockpitSeating::new(&mut self.pilot, &mut self.footing, &mut self.console)
            .interact_seated(eye, view_dir, sight_line, world)
    }

    pub(super) fn perch(
        &mut self,
        eye: Vec3,
        view_dir: Vec3,
        allowance: &dyn SeatAllowance,
        sight_line: &mut AvatarSight,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<Vec3> {
        CockpitSeating::new(&mut self.pilot, &mut self.footing, &mut self.console)
            .perch(eye, view_dir, allowance, sight_line, world)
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
        g_vest: bool,
        controls: &dyn KeyboardControls,
        span: BodySpan,
        posture: AvatarPosture,
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) -> Option<(BodySpan, AvatarPosture, bool)> {
        CockpitSeating::new(&mut self.pilot, &mut self.footing, &mut self.console)
            .step_driving(dt, cargo_mass, g_vest, controls, span, posture, sight_line, world)
    }

    pub(super) fn board_restored(
        &mut self,
        assembly: world::VehicleAssembly,
        optic_channel: u8,
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        CockpitSeating::new(&mut self.pilot, &mut self.footing, &mut self.console)
            .board_restored(assembly, optic_channel, sight_line, world)
    }

    pub(super) fn cutoff_engine(&mut self) {
        self.pilot.cutoff_engine();
    }

    pub(super) fn park_helmed_craft(&mut self, world: &mut dyn PlanetaryWorld) {
        if self.pilot.driving() {
            let _ = self.pilot.release_wheel(world);
            self.console.reset();
        }
    }
}
