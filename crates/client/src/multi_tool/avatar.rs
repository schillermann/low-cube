use world::{MeshTarget, PlanetaryWorld, PlannedMount};
use crate::attire::EvaAttire;
use crate::avatar::{Avatar, AvatarMotor};
use crate::controls::{ActionBindings, ControlAction, InputTrigger, KeyboardControls};
use crate::holo_slate::SightCapture;
use super::build_projection::{BuildBlockProjection, RisePlane, RisingBuildProjection, TintedProjection};
use super::deck_hologram::StanceDeckStage;
use super::impulse::{HandImpulse, ModalGuardImpulse};
use super::impulse_stack::{FreeHandGuards, ToolActionImpulse};
use super::marker_mount::{
    BlueprintFirstMount, MarkerMount, PlannedBlockMount, PlannedSeed, SatchelDeductedMount,
    SilentSeed, TripodSyncedMount,
};
use super::nozzle_notice::ToolDeck;
use super::projection::{
    BrightenedProjection, ExtractionParticles, FaceGlowProjection, HoloProjection,
    PyramidBeamProjection, SilentProjection,
};
use super::satchel_confirm::SatchelConfirmImpulse;
use super::stance::{SatchelBlockChoice, ToolStance};
use super::trigger::{ModalBypassTrigger, NozzleTriggers, SatchelHoloTrigger, ToolTrigger};
use super::weld_action::WeldDeck;
use super::weld_projection::WELD_ORANGE;
use super::MultiToolAvatar;

impl MultiToolAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn with_weld(origin: Box<dyn Avatar>, deck: ToolDeck, weld: WeldDeck, bindings: ActionBindings) -> Self {
        Self { origin, deck, weld, bindings }
    }

    /// Secondary constructor starting in `Excavate` mode on the right-hand Multi-Tool.
    pub fn wrapping(origin: Box<dyn Avatar>, bindings: ActionBindings) -> Self {
        Self::with_weld(origin, ToolDeck::excavating(), WeldDeck::dormant(), bindings)
    }

    pub(super) fn active_stance(&self) -> ToolStance {
        let holds_multi = super::stance::GripManifest::new(self.origin.snapshot_manifest())
            .holds_any(crate::attire::HeldRelic::RigWrench.code());
        let drawn = holds_multi && self.origin.tool_muzzle().is_some();
        if drawn && self.origin.mounted_nozzle().coating_nozzle() {
            return ToolStance::Equipped(super::stance::ToolMode::Excavate);
        }
        self.deck.stance(drawn)
    }

    #[cfg(test)]
    pub fn stance(&self) -> ToolStance { self.active_stance() }
    #[cfg(test)]
    pub(super) fn active_notice(&self) -> super::nozzle_notice::NozzleNotice { self.deck.notice() }
    #[cfg(test)]
    pub(super) fn feedstock_notice(&self) -> super::weld_action::FeedstockNotice { self.weld.feedstock_notice() }
    #[cfg(test)]
    pub(super) fn active_weld_progress(&self) -> Option<f32> { self.weld.active_weld_progress() }
    #[cfg(test)]
    pub(super) fn nozzle_spin(&self) -> f32 { self.deck.nozzle_spin() }
    #[cfg(test)]
    pub(super) fn build_progress(&self) -> Option<f32> { self.deck.active_build().map(|(_, p)| p) }

    pub(super) fn land_on_tooled_world(&mut self, world: &mut dyn PlanetaryWorld) {
        self.origin.land_on_world(world);
        self.deck = self.deck.reset_excavate();
        self.weld = WeldDeck::dormant();
        self.origin.turn_nozzle(self.deck.nozzle_spin());
    }

    pub(super) fn construct_mount(&self, world: &dyn PlanetaryWorld) -> Option<PlannedMount> {
        if let Some(armed) = self.origin.planned_mount(world) {
            return Some(armed);
        }
        let (_, mold) = SatchelBlockChoice::new(self.origin.snapshot_manifest()).selected_block()?;
        let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        world.plan_molded_block(eye, forward, foot_pos, mold)
    }

    pub(super) fn deck_stage(&self) -> StanceDeckStage<'_> {
        let manifest = self.origin.snapshot_manifest();
        let coat = self.deck.reconcile_coat(&manifest).active_coat();
        StanceDeckStage::new(self.origin.as_ref(), self.active_stance(), coat)
    }

    pub(super) fn project_excavate(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        let Some(muzzle) = self.origin.tool_muzzle() else {
            SilentProjection::new().project(target);
            return;
        };
        let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        let nozzle = self.origin.mounted_nozzle();
        if nozzle.coating_nozzle() {
            if let Some(face) = world.aimed_surface_face(eye, forward) {
                if !face.medium().settles_under_gravity() && !face.medium().indestructible() {
                    let manifest = self.origin.snapshot_manifest();
                    let tint = self.deck.reconcile_coat(&manifest).active_coat().beam_tint();
                    TintedProjection::new(
                        PyramidBeamProjection::new(FaceGlowProjection::cyan(face, 0.0), muzzle, face),
                        tint,
                    )
                    .project(target);
                    return;
                }
            }
            SilentProjection::new().project(target);
            return;
        }
        if let Some((face, phase)) = self.deck.active_face() {
            let pyramid = PyramidBeamProjection::new(FaceGlowProjection::cyan(face, phase), muzzle, face);
            let brightened = BrightenedProjection::new(pyramid, phase);
            ExtractionParticles::new(brightened, muzzle, face, phase).project(target);
            return;
        }
        let edge = nozzle.mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                PyramidBeamProjection::new(FaceGlowProjection::cyan(face, 0.0), muzzle, face)
                    .project(target);
                return;
            }
            if face.medium().ore() {
                TintedProjection::crimson_warning(PyramidBeamProjection::new(
                    FaceGlowProjection::cyan(face, 0.0),
                    muzzle,
                    face,
                ))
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
        ModalBypassTrigger::new(SatchelHoloTrigger::new(NozzleTriggers::assembled()))
            .dispatch(trigger, self.bindings, self.origin.as_mut(), &mut self.deck)
    }

    pub(super) fn project_construct(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if let Some((mount, progress)) = self.deck.active_build() {
            let (floor_origin, up) = mount.floor_plane();
            let plane = RisePlane::from_progress(floor_origin, up, mount.build_height(), progress);
            let rising = RisingBuildProjection::new(BuildBlockProjection::new(mount), plane);
            TintedProjection::new(rising, WELD_ORANGE).project(target);
        } else if let Some(planned) = self.construct_mount(world) {
            if planned.transfer_mold(|m| m.medium().hand_placed()) {
                planned.emit_alignment_lines(target);
            } else {
                let projection = BuildBlockProjection::new(planned);
                if planned.obstructed() {
                    TintedProjection::crimson_warning(projection).project(target);
                } else {
                    TintedProjection::new(projection, WELD_ORANGE).project(target);
                }
            }
        } else {
            SilentProjection::new().project(target);
        }
    }

    fn commit_mount(&mut self, mount: PlannedMount, world: &mut dyn PlanetaryWorld) -> bool {
        mount.transfer_mold(|mold| {
            BlueprintFirstMount::new(TripodSyncedMount::new(
                SatchelDeductedMount::new(PlannedBlockMount::new(mount), mold.medium()),
                mold.medium(),
            ))
            .commit(self.origin.as_mut(), world)
        })
    }
    fn run_impulse<S: super::marker_mount::BuildSeed>(
        &mut self,
        side: f32,
        stance: ToolStance,
        seed: S,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let action = ToolActionImpulse::armed(stance, seed);
        let guarded = FreeHandGuards::around(&action);
        ModalGuardImpulse::new(SatchelConfirmImpulse::new(guarded))
            .act(side, self.origin.as_mut(), &mut self.deck, world)
    }
}

impl AvatarMotor for MultiToolAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) { self.origin.rotate_view(dx, dy); }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        if let Some(acted) = self.weld.try_act_hand(side, self.origin.as_mut(), world) {
            return acted;
        }
        let stance = self.active_stance();
        match stance
            .constructing_mode()
            .then(|| self.construct_mount(world))
            .flatten()
            .filter(|mount| !mount.obstructed())
        {
            Some(mount) => self.run_impulse(side, stance, PlannedSeed::new(mount), world),
            None => self.run_impulse(side, stance, SilentSeed::new(), world),
        }
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.deck = self.deck.without_stream();
        self.weld = self.weld.cease();
        self.origin.turn_nozzle(0.0);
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
        let stance = self.active_stance();
        if stance.excavating_mode() && self.deck.extracting() {
            let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
            let edge = self.origin.mounted_nozzle().mining_edge();
            if let Some(face) = world.aimed_surface_face(eye, forward) {
                if world.surface_yields_to(eye, forward, edge) {
                    self.deck = self.deck.sustained_stream(face, 1.0 / 120.0);
                    self.origin.turn_nozzle(self.deck.nozzle_spin());
                } else {
                    self.deck = self.deck.without_stream();
                }
            } else {
                self.deck = self.deck.without_stream();
            }
            return changed;
        }
        if stance.constructing_mode() && self.deck.constructing() {
            if let Some(mount) = self.construct_mount(world) {
                let (next_deck, completed) = self.deck.sustained_build(mount, 1.0 / 120.0);
                self.deck = next_deck;
                self.origin.turn_nozzle(self.deck.nozzle_spin());
                if let Some(finished) = completed {
                    return self.commit_mount(finished, world) || changed;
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
            && self.origin.tool_muzzle().is_some()
            && self.origin.mounted_nozzle().coating_nozzle()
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
            && (self.bindings.matches(ControlAction::MultiTool, trigger)
                || self.bindings.matches(ControlAction::ToolMode, trigger))
        {
            return false;
        }
        self.origin.cast_triggered_relic(trigger, world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        self.origin.step_motion(dt, controls, world);
        self.deck = self.deck.advanced_notice(dt, self.origin.mounted_nozzle());
        self.weld = self.weld.advance_notice(dt);
    }

    fn emit_reticle_for_frame(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        self.origin.emit_reticle_for_frame(frame, target);
        if !self.origin.satchel_open() && !self.origin.helm_occupied() {
            let slate_key = self.bindings.label_for(ControlAction::GlassSlate);
            let satchel_key = self.bindings.label_for(ControlAction::Satchel);
            self.deck.emit_notice(slate_key, satchel_key, target);
            self.weld.emit_notice(target);
        }
    }
}
