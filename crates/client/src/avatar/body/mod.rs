mod stride;

use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld};
use crate::attire::{BodyPose, LimbFrame, TabletPresentation};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls};
use crate::envelope::BodyEnvelope;
use crate::flight::GravitationalFlight;
use crate::order::LocomotionOrder;
use crate::posture::AvatarPosture;
use super::berth::{CockpitBerth, SeatAllowance, SeatTransition};
use super::condition::BlackoutStep;
use super::deck::DeckStep;
use super::sight::AvatarSight;
use super::span::BodySpan;
use self::stride::{DeckPosture, PedestrianStride};

const EYE_SUPPORT_HEIGHT: f32 = 1.0;

/// Encapsulated physical avatar body state: interpolated position span, gravitational flight, posture, and cockpit berth.
pub struct AvatarBody {
    span: BodySpan,
    flight: Box<dyn GravitationalFlight>,
    posture: AvatarPosture,
    berth: CockpitBerth,
}

impl AvatarBody {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn with_berth(span: BodySpan, flight: Box<dyn GravitationalFlight>, posture: AvatarPosture, berth: CockpitBerth) -> Self {
        Self { span, flight, posture, berth }
    }

    pub fn new(position: Vec3, flight: Box<dyn GravitationalFlight>, posture: AvatarPosture) -> Self {
        Self::with_berth(BodySpan::anchored(position), flight, posture, CockpitBerth::pedestrian())
    }

    pub const fn position(&self) -> Vec3 { self.span.current() }
    pub const fn posture(&self) -> AvatarPosture { self.posture }
    pub const fn standing(&self) -> bool { self.berth.standing() }
    pub const fn driving(&self) -> bool { self.berth.driving() }
    pub fn perished(&self) -> bool { self.posture.perished() }
    pub fn relocate(&mut self, next_pos: Vec3) { self.span = self.span.advanced(next_pos); }
    pub fn nudge_position(&mut self, next_pos: Vec3) {
        if (next_pos - self.span.current()).length_squared() > 1e-8 {
            self.span = self.span.advanced(next_pos);
        }
    }
    pub fn settle_span(&mut self) { self.span = self.span.settled(); }
    pub fn shape_pose(&self, pose: BodyPose) -> BodyPose { self.berth.shape_pose(pose) }
    pub fn pilot_craft(&self) -> world::PilotCraft { self.berth.pilot_craft() }
    pub fn survivor_stance(&self) -> world::SurvivorStance { self.berth.survivor_stance() }
    pub fn berth_presence(
        &self,
        world_presence: world::CompanionPresence,
        world: &dyn PlanetaryWorld,
    ) -> (world::CompanionPresence, world::VesselBerth) {
        if let Some((craft_id, hull_pose)) = self.berth.active_hull(world) {
            let berth = world.resolve_nested_berth(world::VesselBerth::aboard(craft_id));
            (world_presence.localized_to_hull(hull_pose), berth)
        } else {
            (world_presence, world::VesselBerth::planetary())
        }
    }
    pub fn active_deck_up(&self, world: &dyn PlanetaryWorld) -> Option<Vec3> {
        self.berth.active_hull(world).map(|(_, pose)| pose.normal().normalize_or_zero())
    }
    pub fn emit_vehicle(&self, target: &mut dyn MeshTarget) { self.berth.emit(target); }
    pub fn present_vessel(&self, sink: &mut dyn world::VesselSink) { self.berth.present_vessel(sink); }
    pub fn hull_camera_lens(&self) -> Option<(Vec3, Vec3, Vec3, f32)> { self.berth.hull_camera_lens() }
    pub fn push_hull_camera_rays(&self, out: &mut Vec<(Vec3, Vec3, Vec3)>) -> u8 { self.berth.push_hull_camera_rays(out) }
    pub fn cockpit_screen_feed(&self) -> Option<(world::CockpitScreen, (Vec3, Vec3, Vec3, f32))> { self.berth.cockpit_screen_feed() }
    pub fn launch_triptych(&self) -> Option<world::LaunchTriptych> { self.berth.launch_triptych() }
    pub fn intercom_portrait(&self) -> crate::menu::IntercomPortrait { self.berth.intercom_portrait() }
    pub fn mark_nose_target(&mut self, world: &dyn PlanetaryWorld) -> bool {
        self.berth.mark_nose_target(world)
    }
    pub fn solar_chart_snapshot(&self) -> Option<(crate::drive::OrrerySnapshot, f32, bool)> {
        self.berth.solar_chart_snapshot()
    }
    pub fn install_course(&mut self, course: crate::drive::NavigationCourse) {
        self.berth.install_course(course);
    }

    pub fn reconcile_cosmic_frame(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let (probe_pos, probe_vel) = self.berth.driving_state().unwrap_or((self.span.current(), Vec3::ZERO));
        let Some(handoff) = world.reconcile_cosmic_frame(probe_pos, probe_vel) else {
            return false;
        };
        let next_body = self
            .berth
            .apply_frame_handoff(handoff, world)
            .unwrap_or_else(|| handoff.next_pos());
        self.span = BodySpan::anchored(next_body);
        true
    }
    pub fn step_console(&mut self, dt: f32) { self.berth.step_console(dt); }
    pub fn trigger_visor_boot(&mut self) { self.berth.trigger_visor_boot(); }
    pub fn close_controls_tablet(&mut self) { self.berth.close_controls_tablet(); }
    pub fn snap_stowed_controls_tablet(&mut self) { self.berth.snap_stowed_controls_tablet(); }
    pub const fn controls_tablet_open(&self) -> bool { self.berth.controls_tablet_open() }
    pub const fn controls_tablet_visible(&self) -> bool { self.berth.controls_tablet_visible() }
    pub const fn controls_tablet_presentation(&self) -> TabletPresentation {
        self.berth.controls_tablet_presentation()
    }
    pub fn emit_controls_tablet(&self, view_frame: &LimbFrame, canvas: crate::menu::AspectCanvas, bindings: &ActionBindings, target: &mut dyn MeshTarget) {
        self.berth.emit_controls_tablet(view_frame, canvas, bindings, target);
    }
    pub fn toggle_mag_boots(&mut self) -> bool { self.flight.toggle_mag_boots() }
    pub fn jetpack_firing(&self) -> bool { self.flight.jetpack_firing() }
    pub fn sync_suit_rig(&mut self, rig: world::SuitRig) {
        self.flight.sync_jetpack(rig.jetpack_equipped());
        if !rig.mag_boots_equipped() {
            self.flight.disarm_mag_boots();
        }
    }
    pub fn mag_boots_latched(&self) -> bool {
        self.flight.mag_boots_armed() && (self.flight.mag_boots_latched() || self.berth.deck_mag_latched())
    }
    pub fn latched_hull_up(&self) -> Option<Vec3> { self.flight.latched_hull_up() }
    pub fn emit_hud(
        &self, sight: &AvatarSight, suit_gear: (bool, crate::attire::ToolNozzle, world::SuitRig),
        bindings: &ActionBindings, vp: Mat4, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget,
    ) {
        let (lamp, nozzle, rig) = suit_gear;
        let boots = crate::menu::SuitBootsState::from_rig(rig.mag_boots_equipped(), self.flight.mag_boots_armed(), self.mag_boots_latched());
        let suit = crate::menu::SuitTelemetry::from_rig(boots, lamp, nozzle, rig);
        self.berth.emit_hud(self.posture, suit, sight, bindings, vp, frame, target);
    }
    pub fn rotate_view(&mut self, dx: f32, dy: f32, sight_line: &mut AvatarSight) {
        self.berth.rotate_view(dx, dy, sight_line);
    }
    pub fn handle_cockpit_trigger(&mut self, trigger: InputTrigger, bindings: &ActionBindings) -> bool {
        self.berth.handle_cockpit_trigger(trigger, bindings)
    }

    pub fn visual_position(&self) -> Vec3 {
        if (self.berth.standing() && !self.berth.aboard_deck()) || self.berth.riding() {
            self.span.visual()
        } else {
            self.span.current()
        }
    }

    pub fn blend_subtick(&mut self, alpha: f32) {
        self.span = self.span.blended(alpha);
        self.berth.blend_subtick(alpha);
    }

    pub fn sector_stamp(&self) -> (u8, i32, i32, i32) {
        self.span.sector_stamp()
    }

    pub fn drain_flight_residue(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.berth.drain_flight_residue(world)
    }

    pub fn visible_slices(&self, world: &dyn PlanetaryWorld) -> u32 {
        world.visible_slice_mask(self.span.current())
    }

    pub fn drain_meadow(&self, world: &dyn PlanetaryWorld, ring: &mut world::MeadowRing, target: &mut dyn MeshTarget) -> Option<usize> {
        world.drain_stale_meadow_patch(self.span.current(), ring, target)
    }

    pub fn respawn_at(&mut self, spawn: Vec3) {
        self.span = BodySpan::anchored(spawn);
        self.posture = AvatarPosture::standing();
        self.berth = CockpitBerth::pedestrian();
        self.berth.trigger_visor_boot();
        self.flight.ground();
    }

    pub fn interact_seated_vehicle(
        &mut self, eye: Vec3, view_dir: Vec3, sight_line: &mut AvatarSight, world: &mut dyn PlanetaryWorld,
    ) -> Option<bool> {
        match self.berth.interact_seated(eye, view_dir, sight_line, world)? {
            SeatTransition::Mounted(pos) => {
                self.span = BodySpan::anchored(pos);
                self.posture = AvatarPosture::crouching();
                self.flight.ground();
            }
            SeatTransition::Perched(pos) => {
                self.span = BodySpan::anchored(pos);
            }
            SeatTransition::ReleasedToDeck(pos) => {
                self.span = BodySpan::anchored(pos);
                self.posture = AvatarPosture::standing();
                self.flight.ground();
            }
        }
        Some(true)
    }

    pub fn perch_vehicle(
        &mut self, eye: Vec3, view_dir: Vec3, allowance: &dyn SeatAllowance, sight_line: &mut AvatarSight, world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let Some(pos) = self.berth.perch(eye, view_dir, allowance, sight_line, world) else {
            return false;
        };
        self.span = BodySpan::anchored(pos);
        self.posture = AvatarPosture::crouching();
        self.flight.ground();
        true
    }

    pub fn reconcile_helm(&mut self, sight_line: &mut AvatarSight, world: &mut dyn PlanetaryWorld) {
        if let Some(fallback) = self.berth.reconcile_helm(sight_line, world) {
            self.span = BodySpan::anchored(fallback);
            self.posture = AvatarPosture::standing();
            self.flight.ground();
        }
    }

    pub fn step_driving(
        &mut self, dt: f32, cargo_mass: f32, g_vest: bool, controls: &dyn KeyboardControls, sight_line: &mut AvatarSight, world: &dyn PlanetaryWorld,
    ) -> bool {
        let Some((next_span, next_posture, ground_flight)) =
            self.berth.step_driving(dt, cargo_mass, g_vest, controls, self.span, self.posture, sight_line, world)
        else {
            return false;
        };
        self.span = next_span;
        self.posture = next_posture;
        if ground_flight {
            self.flight.ground();
        }
        true
    }

    pub fn advance_perish(&mut self, dt: f32) -> BlackoutStep {
        let (next_posture, beat) = self.posture.perish().advance_perish(dt);
        if next_posture.blackout_complete() {
            BlackoutStep::Revive
        } else {
            self.posture = next_posture;
            if beat { BlackoutStep::Pulse } else { BlackoutStep::Silent }
        }
    }

    pub fn board_restored(
        &mut self,
        assembly: world::VehicleAssembly,
        optic_channel: u8,
        sight_line: &mut AvatarSight,
        world: &dyn PlanetaryWorld,
    ) {
        let up = assembly.normal().normalize_or_zero();
        let pos = self.berth.board_restored(assembly, optic_channel, sight_line, world);
        self.span = BodySpan::anchored(pos);
        self.flight.ground();
        self.posture = AvatarPosture::crouching();
        sight_line.reorient_cockpit(if up.length_squared() > 0.25 { up } else { Vec3::Y }, 32.0);
    }

    pub fn cutoff_engine(&mut self) { self.berth.cutoff_engine(); }
    pub fn park_helmed_craft(&mut self, world: &mut dyn PlanetaryWorld) { self.berth.park_helmed_craft(world); }

    pub fn step_ship_deck(
        &mut self,
        order: &LocomotionOrder,
        g_vest: bool,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> Option<(Vec3, Vec3)> {
        let prev = self.span.current();
        let armed = self.flight.mag_boots_armed();
        let (final_pos, deck_up, deck_g) = match self.berth.step_aboard(prev, order, 6.0, EYE_SUPPORT_HEIGHT, (armed, g_vest), dt, world) {
            DeckStep::Aboard { position, deck_up, proper_g } => (position, deck_up, Some(proper_g)),
            DeckStep::Disembarked { position, deck_up, world_vel, ship_vel } => {
                self.flight.inherit_velocity(world_vel, ship_vel);
                (position, deck_up, None)
            }
            DeckStep::Planetary => return None,
        };
        self.posture = DeckPosture::new(world).advance(self.posture, order, prev, final_pos, deck_up, deck_g, g_vest, dt);
        Some((final_pos, deck_up))
    }

    /// Confines pedestrian flight against deep shafts and subterranean crust ceilings, returning `(final_pos, wedged)`.
    pub fn step_pedestrian(
        &mut self,
        order: &LocomotionOrder,
        standing_env: BodyEnvelope,
        facing: Vec3,
        terrain_up: Vec3,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, bool) {
        PedestrianStride::new(standing_env, world).advance(
            &mut self.span,
            &mut *self.flight,
            &mut self.posture,
            order,
            facing,
            terrain_up,
            dt,
        )
    }
}
