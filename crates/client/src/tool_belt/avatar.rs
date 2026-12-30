use world::{MeshTarget, PlanetaryWorld};
use crate::attire::EvaAttire;
use crate::avatar::{Avatar, AvatarMotor};
use crate::controls::{ActionBindings, ControlAction, InputTrigger, KeyboardControls};
use crate::holo_slate::SightCapture;
use super::impulse::{HandImpulse, ModalGuardImpulse};
use super::impulse_stack::{FreeHandGuards, ToolActionImpulse};
use super::nozzle_notice::ToolDeck;
use super::projection::{
    CoatSprayProjection, ExtractionParticles, FaceGlowProjection, HoloProjection, SilentProjection,
    TintedProjection,
};
use super::satchel_confirm::SatchelConfirmImpulse;
use super::stance::{BeltTool, GripManifest};
use super::trigger::{BeltTriggers, ModalBypassTrigger, SatchelBeltTrigger, ToolTrigger};
use super::weld_action::WeldDeck;
use super::ToolBeltAvatar;

impl ToolBeltAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn with_weld(origin: Box<dyn Avatar>, deck: ToolDeck, weld: WeldDeck, bindings: ActionBindings) -> Self {
        Self { origin, deck, weld, bindings }
    }

    /// Secondary constructor wrapping an avatar with ready industrial belt decks.
    pub fn wrapping(origin: Box<dyn Avatar>, bindings: ActionBindings) -> Self {
        Self::with_weld(origin, ToolDeck::ready(), WeldDeck::dormant(), bindings)
    }

    pub(super) fn active_tool(&self) -> BeltTool {
        if self.origin.tool_muzzle().is_none() {
            return BeltTool::HandsFree;
        }
        GripManifest::new(self.origin.snapshot_manifest()).active_belt_tool()
    }

    #[cfg(test)]
    pub fn belt_tool(&self) -> BeltTool { self.active_tool() }
    #[cfg(test)]
    pub(super) fn active_notice(&self) -> super::nozzle_notice::BitNotice { self.deck.notice() }
    #[cfg(test)]
    pub(super) fn feedstock_notice(&self) -> super::weld_action::FeedstockNotice { self.weld.feedstock_notice() }
    #[cfg(test)]
    pub(super) fn active_weld_progress(&self) -> Option<f32> { self.weld.active_weld_progress() }
    #[cfg(test)]
    pub(super) fn active_coat(&self) -> world::SurfaceCoat { self.deck.active_coat() }

    pub(super) fn land_on_tooled_world(&mut self, world: &mut dyn PlanetaryWorld) {
        self.origin.land_on_world(world);
        self.deck = self.deck.reset();
        self.weld = WeldDeck::dormant();
        self.origin.turn_bit(self.deck.bit_spin());
    }

    pub(super) fn project_drill(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        let Some(muzzle) = self.origin.tool_muzzle() else {
            SilentProjection::new().project(target);
            return;
        };
        if let Some((face, phase)) = self.deck.active_face() {
            ExtractionParticles::new(FaceGlowProjection::amber(face, phase), muzzle, face, phase)
                .project(target);
            return;
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        let edge = self.origin.mounted_bit().mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                FaceGlowProjection::amber(face, 0.0).project(target);
                return;
            }
            if face.medium().heavy_stratum() {
                TintedProjection::crimson_warning(FaceGlowProjection::amber(face, 0.0)).project(target);
                return;
            }
        }
        SilentProjection::new().project(target);
    }

    pub(super) fn project_coat(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        let Some(muzzle) = self.origin.tool_muzzle() else {
            SilentProjection::new().project(target);
            return;
        };
        let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if !face.medium().settles_under_gravity() && !face.medium().indestructible() {
                let manifest = self.origin.snapshot_manifest();
                let tint = self.deck.reconcile_coat(&manifest).active_coat().beam_tint();
                TintedProjection::new(
                    CoatSprayProjection::new(FaceGlowProjection::amber(face, 0.0), muzzle, face),
                    tint,
                )
                .project(target);
                return;
            }
        }
        SilentProjection::new().project(target);
    }

    pub(super) fn apply_tool_attire(&mut self, attire: EvaAttire) {
        self.origin.apply_attire(attire);
        self.deck = self.deck.without_stream();
    }

    pub(super) fn apply_tool_bindings(&mut self, bindings: ActionBindings) {
        self.bindings = bindings;
        self.origin.apply_bindings(bindings);
    }

    pub(super) fn dispatch_tool_trigger(&mut self, trigger: InputTrigger) -> bool {
        ModalBypassTrigger::new(SatchelBeltTrigger::new(BeltTriggers::assembled()))
            .dispatch(trigger, self.bindings, self.origin.as_mut(), &mut self.deck)
    }
}

impl AvatarMotor for ToolBeltAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) { self.origin.rotate_view(dx, dy); }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        if let Some(acted) = self.weld.try_act_hand(side, self.origin.as_mut(), world) {
            return acted;
        }
        let action = ToolActionImpulse::armed();
        let guarded = FreeHandGuards::around(&action);
        ModalGuardImpulse::new(SatchelConfirmImpulse::new(guarded))
            .act(side, self.origin.as_mut(), &mut self.deck, world)
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.deck = self.deck.without_stream();
        self.weld = self.weld.cease();
        self.origin.turn_bit(0.0);
        self.origin.release_hand(world)
    }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let changed = self.origin.step_digging(world);
        if self.weld.step_weld(1.0 / 120.0, self.origin.as_mut(), world) {
            return true;
        }
        if self.origin.satchel_open() || self.origin.helm_occupied() {
            self.deck = self.deck.without_stream();
            return changed;
        }
        if self.active_tool().drilling() && self.deck.extracting() {
            let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
            let edge = self.origin.mounted_bit().mining_edge();
            if let Some(face) = world.aimed_surface_face(eye, forward) {
                if world.surface_yields_to(eye, forward, edge) {
                    self.deck = self.deck.sustained_stream(face, 1.0 / 120.0);
                    self.origin.turn_bit(self.deck.bit_spin());
                } else {
                    self.deck = self.deck.without_stream();
                }
            } else {
                self.deck = self.deck.without_stream();
            }
            return changed;
        }
        self.deck = self.deck.without_stream();
        changed
    }

    fn adjust_aimed_rig(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        if !self.origin.satchel_open()
            && !self.origin.helm_occupied()
            && self.active_tool().coating()
            && (self.bindings.matches(ControlAction::ToolMode, trigger) || trigger == InputTrigger::WheelClick)
        {
            let (next_deck, aimed) = self.deck.try_pipette(self.origin.as_ref(), world);
            self.deck = next_deck;
            return aimed;
        }
        self.origin.adjust_aimed_rig(trigger, world)
    }

    fn cast_triggered_relic(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        if !self.origin.satchel_open()
            && !self.origin.helm_occupied()
            && (self.bindings.matches(ControlAction::BeltTool, trigger)
                || self.bindings.matches(ControlAction::ToolMode, trigger))
        {
            return false;
        }
        self.origin.cast_triggered_relic(trigger, world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        self.origin.step_motion(dt, controls, world);
        self.deck = self.deck.advanced_notice(dt, self.origin.mounted_bit());
        self.weld = self.weld.advance_notice(dt);
        self.weld.observe_aim(self.origin.as_ref(), world);
    }

    fn emit_reticle_for_frame(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_reticle_for_frame(frame, target);
        if !self.origin.satchel_open() && !self.origin.helm_occupied() {
            let bit_key = self.bindings.label_for(ControlAction::BitCycle);
            let satchel_key = self.bindings.label_for(ControlAction::Satchel);
            let belt_key = self.bindings.label_for(ControlAction::BeltTool);
            self.deck.emit_notice(bit_key, satchel_key, target);
            self.weld.emit_notice(belt_key, target);
        }
    }
}
