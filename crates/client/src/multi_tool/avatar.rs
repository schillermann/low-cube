use world::{MeshTarget, PlanetaryWorld, PlannedMount};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor};
use crate::controls::{ActionBindings, ControlAction, InputTrigger, KeyboardControls};
use crate::holo_slate::SightCapture;
use super::build_projection::{BuildBlockProjection, RisingBuildProjection, TintedProjection};
use super::deck_hologram::StanceDeckStage;
use super::impulse::{
    CoatNozzleImpulse, CockpitPerchImpulse, EmptyHandGuardImpulse, HandImpulse, ModalGuardImpulse,
    OreWarningImpulse, OriginImpulse, ToolHandImpulse,
};
use super::marker_mount::{
    BlueprintFirstMount, MarkerMount, PlannedBlockMount, PlannedSeed, SatchelDeductedMount,
    SilentSeed,
};
use super::nozzle_notice::ToolDeck;
use super::projection::{
    BrightenedProjection, ExtractionParticles, FaceGlowProjection, HoloProjection,
    PyramidBeamProjection, SilentProjection,
};
use super::stance::{GripManifest, SatchelBlockChoice, ToolHand, ToolStance};
use super::trigger::{
    CoatWheelTrigger, ModalBypassTrigger, NozzleCycleTrigger, OriginTrigger, SatchelHoloTrigger,
    ToolStanceTrigger, ToolTrigger,
};

/// Pure-OOP `Avatar` decorator orchestrating ambidextrous Multi-Tool posture, holo-beam, and particles (`3` fields).
pub struct MultiToolAvatar {
    pub(super) origin: Box<dyn Avatar>,
    deck: ToolDeck,
    bindings: ActionBindings,
}

impl MultiToolAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: Box<dyn Avatar>, deck: ToolDeck, bindings: ActionBindings) -> Self {
        Self { origin, deck, bindings }
    }

    /// Secondary constructor starting in `Excavate` mode while respecting whichever hand grips the Multi-Tool.
    pub fn wrapping(origin: Box<dyn Avatar>, bindings: ActionBindings) -> Self {
        let observed = GripManifest::new(origin.snapshot_manifest())
            .active_hand(HeldRelic::RigWrench.code())
            .unwrap_or(ToolHand::Right);
        Self::new(origin, ToolDeck::excavating(observed), bindings)
    }

    pub(super) fn active_stance(&self) -> ToolStance {
        let drawn = self.origin.tool_muzzle().is_some();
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
    pub(super) fn nozzle_spin(&self) -> f32 { self.deck.nozzle_spin() }
    #[cfg(test)]
    pub(super) fn build_progress(&self) -> Option<f32> { self.deck.active_build().map(|(_, p)| p) }

    pub(super) fn land_on_tooled_world(&mut self, world: &dyn PlanetaryWorld) {
        self.origin.land_on_world(world);
        let observed = GripManifest::new(self.origin.snapshot_manifest())
            .active_hand(HeldRelic::RigWrench.code());
        self.deck = self.deck.reset_excavate(observed);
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
        let observed = GripManifest::new(self.origin.snapshot_manifest())
            .active_hand(HeldRelic::RigWrench.code());
        self.deck = self.deck.with_observed_hand(observed);
    }

    pub(super) fn apply_tool_bindings(&mut self, bindings: ActionBindings) {
        self.bindings = bindings;
        self.origin.apply_bindings(bindings);
    }

    pub(super) fn dispatch_tool_trigger(&mut self, trigger: InputTrigger) -> bool {
        ModalBypassTrigger::new(SatchelHoloTrigger::new(
            NozzleCycleTrigger::new(
                CoatWheelTrigger::new(ToolStanceTrigger::new(OriginTrigger::new(), self.bindings), self.bindings),
                self.bindings,
            ),
            self.bindings,
        ))
        .dispatch(trigger, self.origin.as_mut(), &mut self.deck)
    }

    pub(super) fn project_construct(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if let Some((mount, progress)) = self.deck.active_build() {
            let (floor_origin, up) = mount.floor_plane();
            let rising = RisingBuildProjection::new(
                BuildBlockProjection::new(mount),
                floor_origin,
                up,
                progress,
            );
            TintedProjection::excavate_cyan(rising).project(target);
        } else if let Some(planned) = self.construct_mount(world) {
            TintedProjection::excavate_cyan(BuildBlockProjection::new(planned)).project(target);
        } else {
            SilentProjection::new().project(target);
        }
    }

    fn commit_mount(&mut self, mount: PlannedMount, world: &mut dyn PlanetaryWorld) -> bool {
        mount.transfer_mold(|mold| {
            BlueprintFirstMount::new(SatchelDeductedMount::new(
                PlannedBlockMount::new(mount),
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
        ModalGuardImpulse::new(CockpitPerchImpulse::new(EmptyHandGuardImpulse::new(
            CoatNozzleImpulse::new(OreWarningImpulse::new(
                ToolHandImpulse::new(OriginImpulse::new(), stance, seed),
                stance,
            )),
        )))
        .act(side, self.origin.as_mut(), &mut self.deck, world)
    }
}

impl AvatarMotor for MultiToolAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) { self.origin.rotate_view(dx, dy); }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        let stance = self.active_stance();
        match stance.constructing_mode().then(|| self.construct_mount(world)).flatten() {
            Some(mount) => self.run_impulse(side, stance, PlannedSeed::new(mount), world),
            None => self.run_impulse(side, stance, SilentSeed::new(), world),
        }
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.deck = self.deck.without_stream();
        self.origin.release_hand(world)
    }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let changed = self.origin.step_digging(world);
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
            && trigger == InputTrigger::WheelClick
        {
            self.deck = self.deck.try_pipette(self.origin.as_ref(), world);
            return true;
        }
        self.origin.adjust_aimed_rig(trigger, world)
    }

    fn cast_triggered_relic(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
        if !self.origin.satchel_open()
            && !self.origin.helm_occupied()
            && (self.bindings.matches(ControlAction::SatchelRight, trigger)
                || self.bindings.matches(ControlAction::SatchelLeft, trigger))
        {
            return false;
        }
        self.origin.cast_triggered_relic(trigger, world)
    }

    fn step_motion(&mut self, dt: f32, controls: &dyn KeyboardControls, world: &dyn PlanetaryWorld) {
        self.origin.step_motion(dt, controls, world);
        self.deck = self.deck.advanced_notice(dt, self.origin.mounted_nozzle());
    }

    fn emit_reticle_for_aspect(&self, aspect: f32, target: &mut dyn MeshTarget) {
        self.origin.emit_reticle_for_aspect(aspect, target);
        if !self.origin.satchel_open() && !self.origin.helm_occupied() {
            let slate_key = self.bindings.label_for(ControlAction::GlassSlate);
            let satchel_key = self.bindings.label_for(ControlAction::Satchel);
            self.deck.emit_notice(slate_key, satchel_key, target);
        }
    }
}
