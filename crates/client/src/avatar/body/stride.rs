use glam::Vec3;
use world::PlanetaryWorld;
use crate::envelope::{BodyEnvelope, PhysicalEnvelope};
use crate::flight::GravitationalFlight;
use crate::order::LocomotionOrder;
use crate::posture::AvatarPosture;
use super::super::ladder::{FlightMotion, MotionStep, PedestrianMotion, RungMotion};
use super::super::span::BodySpan;
use super::EYE_SUPPORT_HEIGHT;

impl super::AvatarBody {
    pub fn sync_visor_cues(&mut self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) {
        self.berth.sync_visor_cues(eye, view_dir, world);
    }

    pub fn post_visor_notice(&mut self, kind: crate::menu::VisorNoticeKind) {
        self.berth.post_visor_notice(kind);
    }

    pub fn reconcile_jetpack_notice(&mut self, equipped: bool) {
        self.berth.reconcile_jetpack_notice(equipped);
    }

    pub fn toggle_crane_dock(
        &mut self,
        trigger: crate::controls::InputTrigger,
        bindings: &crate::controls::ActionBindings,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        if !bindings.matches(crate::controls::ControlAction::CraneDock, trigger) {
            return false;
        }
        let Some(pos) = self.berth.toggle_crane_dock(world) else {
            return false;
        };
        self.span = BodySpan::anchored(pos);
        true
    }
}

/// Focused pedestrian crust & subterranean shaft stride collaborator (`2` fields).
pub(super) struct PedestrianStride<'a> {
    standing_env: BodyEnvelope,
    world: &'a dyn PlanetaryWorld,
}

impl<'a> PedestrianStride<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(standing_env: BodyEnvelope, world: &'a dyn PlanetaryWorld) -> Self {
        Self { standing_env, world }
    }

    pub(super) fn advance(
        &self,
        span: &mut BodySpan,
        flight: &mut dyn GravitationalFlight,
        posture: &mut AvatarPosture,
        order: &LocomotionOrder,
        facing: Vec3,
        terrain_up: Vec3,
        dt: f32,
    ) -> (Vec3, bool) {
        let pos = span.current();
        let on_crust = self.world.surface_contact(pos, EYE_SUPPORT_HEIGHT).landable();
        order.dispatch_jump(flight);
        flight.command_vertical_thrust(order.vertical_thrust());
        flight.orient_gaze(facing);
        *posture = if !on_crust {
            posture.stand_up_recovering(dt)
        } else if self.standing_env.crust(self.world).overhead_obstructed(pos, terrain_up, EYE_SUPPORT_HEIGHT) {
            posture.crouch_down(dt)
        } else {
            order.advance_posture(*posture, dt)
        };
        let env_base = self.standing_env.with_crouch_and_facing(posture.crouch_drop(), Vec3::ZERO);
        flight.apply_envelope(env_base);
        let active_env = self.standing_env.with_crouch_and_facing(posture.crouch_drop(), facing);
        let active_crust = active_env.crust(self.world);
        let mut motion = RungMotion::new(FlightMotion::new(flight, active_env, 6.0));
        let raw_next = match motion.advance(span.current(), order, facing, terrain_up, dt, self.world) {
            MotionStep::OnRung(climbed) => {
                *span = BodySpan::anchored(climbed);
                return (climbed, false);
            }
            MotionStep::OnTerrain(next) => next,
        };
        if self.world.lethal_at(raw_next) {
            *span = BodySpan::anchored(raw_next);
            return (raw_next, false);
        }
        if !self.world.surface_contact(raw_next, EYE_SUPPORT_HEIGHT).landable() {
            *posture = posture.advance_leap(span.current(), raw_next, terrain_up, dt).step_vital_recovery(dt);
            return (raw_next, false);
        }
        let in_shaft = active_crust.in_deep_shaft(raw_next, terrain_up, EYE_SUPPORT_HEIGHT);
        let pre_eye = terrain_up * posture.eye_elevation();
        let next_pos = if in_shaft {
            self.world.confine_beneath_crust(raw_next + pre_eye) - pre_eye
        } else {
            active_crust.confine(raw_next, terrain_up)
        };
        *posture = posture.advance_leap(span.current(), next_pos, terrain_up, dt).step_vital_recovery(dt);
        let post_eye = terrain_up * posture.eye_elevation();
        let final_pos = if in_shaft {
            self.world.confine_beneath_crust(next_pos + post_eye) - post_eye
        } else {
            active_crust.confine(next_pos, terrain_up)
        };
        let wedged = active_env.wedged_in_shaft(final_pos, terrain_up, EYE_SUPPORT_HEIGHT, self.world);
        (final_pos, wedged)
    }
}

/// Ship-deck posture integrator suppressing crouching in weightless `0 g` space while applying high-G strain (`1` field).
pub(super) struct DeckPosture<'a> {
    world: &'a dyn PlanetaryWorld,
}

impl<'a> DeckPosture<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(world: &'a dyn PlanetaryWorld) -> Self {
        Self { world }
    }

    pub(super) fn advance(
        &self,
        posture: AvatarPosture,
        order: &LocomotionOrder,
        prev_pos: Vec3,
        final_pos: Vec3,
        deck_up: Vec3,
        deck_g: Option<f32>,
        g_vest: bool,
        dt: f32,
    ) -> AvatarPosture {
        let on_crust = self.world.surface_contact(final_pos, EYE_SUPPORT_HEIGHT).landable();
        let weightless = !on_crust && deck_g.is_none_or(|g| g < 0.05);
        let base = if weightless { posture.stand_up_recovering(dt) } else { order.advance_posture(posture, dt) };
        let next = base.advance_leap(prev_pos, final_pos, deck_up, dt);
        match deck_g {
            Some(proper_g) => {
                let crouch_g = if g_vest { 4.0 } else { 2.5 };
                let onset_g = if g_vest { 7.5 } else { 4.0 };
                let weighted = if proper_g >= crouch_g { next.crouch_down(dt) } else { next };
                weighted.sustain_high_g(proper_g, onset_g, dt)
            }
            None => next.step_vital_recovery(dt),
        }
    }
}
