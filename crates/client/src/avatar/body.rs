use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld};
use crate::attire::{BodyPose, LimbFrame, TabletPresentation};
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls};
use crate::envelope::{BodyEnvelope, PhysicalEnvelope};
use crate::flight::GravitationalFlight;
use crate::order::LocomotionOrder;
use crate::posture::AvatarPosture;
use super::berth::{CockpitBerth, SeatTransition};
use super::ladder::{FlightMotion, MotionStep, PedestrianMotion, RungMotion};
use super::sight::AvatarSight;
use super::span::BodySpan;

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
    pub fn eye_offset(&self, terrain_up: Vec3) -> Vec3 { terrain_up * self.posture.eye_elevation() }
    pub fn relocate(&mut self, next_pos: Vec3) { self.span = self.span.advanced(next_pos); }
    pub fn settle_span(&mut self) { self.span = self.span.settled(); }
    pub fn shape_pose(&self, pose: BodyPose) -> BodyPose { self.berth.shape_pose(pose) }
    pub fn pilot_craft(&self) -> world::PilotCraft { self.berth.pilot_craft() }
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
    pub fn emit_vehicle(&self, target: &mut dyn MeshTarget) { self.berth.emit(target); }
    pub fn present_vessel(&self, sink: &mut dyn world::VesselSink) { self.berth.present_vessel(sink); }
    pub fn hull_camera_lens(&self) -> Option<(Vec3, Vec3, Vec3, f32)> { self.berth.hull_camera_lens() }
    pub fn push_hull_camera_rays(&self, out: &mut Vec<(Vec3, Vec3, Vec3)>) -> u8 { self.berth.push_hull_camera_rays(out) }
    pub fn cockpit_screen_feed(&self) -> Option<(world::CockpitScreen, (Vec3, Vec3, Vec3, f32))> { self.berth.cockpit_screen_feed() }
    pub fn intercom_gimbal(&self) -> Option<Option<(f32, f32)>> { self.berth.intercom_gimbal() }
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
    pub fn close_controls_tablet(&mut self) { self.berth.close_controls_tablet(); }
    pub fn snap_stowed_controls_tablet(&mut self) { self.berth.snap_stowed_controls_tablet(); }
    pub const fn controls_tablet_open(&self) -> bool { self.berth.controls_tablet_open() }
    pub const fn controls_tablet_visible(&self) -> bool { self.berth.controls_tablet_visible() }
    pub const fn controls_tablet_presentation(&self) -> TabletPresentation {
        self.berth.controls_tablet_presentation()
    }
    pub fn emit_controls_tablet(&self, view_frame: &LimbFrame, bindings: &ActionBindings, target: &mut dyn MeshTarget) {
        self.berth.emit_controls_tablet(view_frame, bindings, target);
    }
    pub fn emit_hud(
        &self,
        sight: &AvatarSight,
        bindings: &ActionBindings,
        vp: Mat4,
        aspect: f32,
        target: &mut dyn MeshTarget,
    ) {
        self.berth.emit_hud(self.posture, sight, bindings, vp, aspect, target);
    }
    pub fn rotate_view(&mut self, dx: f32, dy: f32, sight_line: &mut AvatarSight) {
        self.berth.rotate_view(dx, dy, sight_line);
    }
    pub fn handle_cockpit_trigger(&mut self, trigger: InputTrigger, bindings: &ActionBindings) -> bool {
        self.berth.handle_cockpit_trigger(trigger, bindings)
    }

    pub fn visual_position(&self) -> Vec3 {
        if self.berth.standing() || self.berth.riding() {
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

    pub fn land(&mut self, world: &dyn PlanetaryWorld) {
        self.span = BodySpan::landed_on(world);
        self.posture = AvatarPosture::standing();
        self.berth = CockpitBerth::pedestrian();
        self.flight.ground();
    }

    pub fn respawn(&mut self, world: &dyn PlanetaryWorld) {
        self.span = BodySpan::spawned_on(world);
        self.posture = AvatarPosture::standing();
        self.berth = CockpitBerth::pedestrian();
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
        &mut self, eye: Vec3, view_dir: Vec3, sight_line: &mut AvatarSight, world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let Some(pos) = self.berth.perch(eye, view_dir, sight_line, world) else {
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
        &mut self, dt: f32, cargo_mass: f32, controls: &dyn KeyboardControls, sight_line: &mut AvatarSight, world: &dyn PlanetaryWorld,
    ) -> bool {
        let Some((next_span, next_posture, ground_flight)) =
            self.berth.step_driving(dt, cargo_mass, controls, self.span, self.posture, sight_line, world)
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

    pub fn advance_perish(&mut self, dt: f32) -> (bool, bool) {
        let (next_posture, beat) = self.posture.perish().advance_perish(dt);
        if next_posture.blackout_complete() {
            return (true, false);
        }
        self.posture = next_posture;
        (false, beat)
    }

    pub fn prepare_stride(
        &mut self, order: &LocomotionOrder, standing_env: BodyEnvelope, terrain_up: Vec3, dt: f32, world: &dyn PlanetaryWorld,
    ) -> BodyEnvelope {
        let pos = self.span.current();
        order.dispatch_jump(&mut *self.flight);
        let next_posture = order.advance_posture(self.posture, dt);
        self.posture = if standing_env.crust(world).overhead_obstructed(pos, terrain_up, EYE_SUPPORT_HEIGHT) {
            self.posture.crouch_down(dt)
        } else {
            next_posture
        };
        let active_env = standing_env.with_crouch_and_facing(self.posture.crouch_drop(), Vec3::ZERO);
        self.flight.apply_envelope(active_env);
        active_env
    }

    pub fn advance_leap(&mut self, next_pos: Vec3, terrain_up: Vec3, dt: f32) {
        let leaped = self.posture.advance_leap(self.span.current(), next_pos, terrain_up, dt);
        self.posture = leaped.step_vital_recovery(dt);
    }

    pub fn park_helmed_craft(&mut self, world: &mut dyn PlanetaryWorld) {
        self.berth.park_helmed_craft(world);
    }

    pub fn step_ship_deck(
        &mut self,
        order: &LocomotionOrder,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> Option<(Vec3, Vec3)> {
        let (final_pos, deck_up) = self.berth.step_aboard(
            self.span.current(),
            order,
            6.0,
            EYE_SUPPORT_HEIGHT,
            dt,
            world,
        )?;
        self.posture = order.advance_posture(self.posture, dt);
        self.advance_leap(final_pos, deck_up, dt);
        Some((final_pos, deck_up))
    }

    /// Confines pedestrian flight against deep shafts and subterranean crust ceilings, returning `(final_pos, wedged, lethal_hit)`.
    pub fn step_pedestrian(
        &mut self,
        order: &LocomotionOrder,
        standing_env: BodyEnvelope,
        facing: Vec3,
        terrain_up: Vec3,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> (Vec3, bool, bool) {
        let _ = self.prepare_stride(order, standing_env, terrain_up, dt, world);
        let active_env = standing_env.with_crouch_and_facing(self.posture.crouch_drop(), facing);
        let active_crust = active_env.crust(world);
        let mut motion = RungMotion::new(FlightMotion::new(&mut *self.flight, active_env, 6.0));
        let raw_next = match motion.advance(self.span.current(), order, facing, terrain_up, dt, world) {
            MotionStep::OnRung(climbed) => {
                self.span = BodySpan::anchored(climbed);
                return (climbed, false, false);
            }
            MotionStep::OnTerrain(next) => next,
        };
        if world.lethal_at(raw_next) {
            self.span = BodySpan::anchored(raw_next);
            return (raw_next, false, true);
        }
        let in_shaft = active_crust.in_deep_shaft(raw_next, terrain_up, EYE_SUPPORT_HEIGHT);
        let pre_eye = self.eye_offset(terrain_up);
        let next_pos = if in_shaft { world.confine_beneath_crust(raw_next + pre_eye) - pre_eye } else { active_crust.confine(raw_next, terrain_up) };
        self.advance_leap(next_pos, terrain_up, dt);
        let post_eye = self.eye_offset(terrain_up);
        let final_pos = if in_shaft { world.confine_beneath_crust(next_pos + post_eye) - post_eye } else { active_crust.confine(next_pos, terrain_up) };
        let wedged = active_env.wedged_in_shaft(final_pos, terrain_up, EYE_SUPPORT_HEIGHT, world);
        (final_pos, wedged, false)
    }
}
