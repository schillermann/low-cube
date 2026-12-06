use world::{MeshTarget, PlanetaryWorld, PlannedMount};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor};
use crate::controls::{ActionBindings, ControlAction, InputTrigger, KeyboardControls};
use crate::holo_slate::SightCapture;
use super::beam_stream::BeamStream;
use super::build_projection::{BuildBlockProjection, TintedProjection};
use super::impulse::{
    EmptyHandGuardImpulse, HandImpulse, ModalGuardImpulse, OriginImpulse, ToolHandImpulse,
};
use super::marker_mount::{
    BlueprintFirstMount, PlannedBlockMount, SatchelDeductedMount, SilentMount,
};
use super::projection::{
    BrightenedProjection, ExtractionParticles, FaceGlowProjection, HoloProjection,
    PyramidBeamProjection, SilentProjection,
};
use super::stance::{GripManifest, SatchelBlockChoice, ToolHand, ToolPosture, ToolStance};

/// Pure-OOP `Avatar` decorator orchestrating ambidextrous Multi-Tool posture, holo-beam, and particles (`4` fields).
pub struct MultiToolAvatar {
    pub(super) origin: Box<dyn Avatar>,
    posture: ToolPosture,
    stream: BeamStream,
    bindings: ActionBindings,
}

impl MultiToolAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        origin: Box<dyn Avatar>,
        posture: ToolPosture,
        stream: BeamStream,
        bindings: ActionBindings,
    ) -> Self {
        Self { origin, posture, stream, bindings }
    }

    /// Secondary constructor starting in `Excavate` mode while respecting whichever hand grips the Multi-Tool.
    pub fn wrapping(origin: Box<dyn Avatar>, bindings: ActionBindings) -> Self {
        let observed = GripManifest::new(origin.snapshot_manifest())
            .active_hand(HeldRelic::RigWrench.code())
            .unwrap_or(ToolHand::Right);
        Self::new(origin, ToolPosture::excavating(observed), BeamStream::dormant(), bindings)
    }

    pub(super) fn active_stance(&self) -> ToolStance {
        self.posture.stance(self.origin.tool_muzzle().is_some())
    }

    #[cfg(test)]
    pub fn stance(&self) -> ToolStance {
        self.active_stance()
    }

    pub(super) fn land_on_tooled_world(&mut self, world: &dyn PlanetaryWorld) {
        self.origin.land_on_world(world);
        let observed = GripManifest::new(self.origin.snapshot_manifest())
            .active_hand(HeldRelic::RigWrench.code());
        self.posture = self.posture.reset_excavate(observed);
        self.stream = self.stream.cease();
    }

    fn toggle_holster_in_origin(&mut self) {
        let nozzle = self.origin.mounted_nozzle();
        let grip = GripManifest::new(self.origin.snapshot_manifest());
        let (updated, next_posture, changed) = self.posture.toggle_in(grip, HeldRelic::RigWrench.code());
        self.posture = next_posture;
        if changed {
            self.origin.commit_manifest(updated);
            self.origin.mount_nozzle(nozzle);
        }
    }

    pub(super) fn construct_mount(&self, world: &dyn PlanetaryWorld) -> Option<PlannedMount> {
        if let Some(armed) = self.origin.planned_mount(world) {
            return Some(armed);
        }
        let (_, mold) = SatchelBlockChoice::new(self.origin.snapshot_manifest()).selected_block()?;
        let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        world.plan_molded_block(eye, forward, foot_pos, mold)
    }

    pub(super) fn project_excavate(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        let Some(muzzle) = self.origin.tool_muzzle() else {
            SilentProjection::new().project(target);
            return;
        };
        if let Some((face, phase)) = self.stream.active_face() {
            let pyramid = PyramidBeamProjection::new(FaceGlowProjection::cyan(face, phase), muzzle, face);
            let brightened = BrightenedProjection::new(pyramid, phase);
            ExtractionParticles::new(brightened, muzzle, face, phase).project(target);
            return;
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        let edge = self.origin.mounted_nozzle().mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                PyramidBeamProjection::new(FaceGlowProjection::cyan(face, 0.0), muzzle, face)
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
        self.posture = self.posture.with_observed_hand(observed);
        self.stream = self.stream.cease();
    }

    pub(super) fn apply_tool_bindings(&mut self, bindings: ActionBindings) {
        self.bindings = bindings;
        self.origin.apply_bindings(bindings);
    }

    pub(super) fn dispatch_tool_trigger(&mut self, trigger: InputTrigger) -> bool {
        if self.origin.typing_text() || self.origin.satchel_open() || self.origin.helm_occupied() {
            return self.origin.dispatch_trigger(trigger);
        }
        if self.bindings.matches(ControlAction::SatchelRight, trigger) {
            self.stream = self.stream.cease();
            self.toggle_holster_in_origin();
            return true;
        }
        if self.bindings.matches(ControlAction::SatchelLeft, trigger) {
            if self.origin.tool_muzzle().is_none() {
                return false;
            }
            self.stream = self.stream.cease();
            self.posture = self.posture.toggled_mode();
            return true;
        }
        self.origin.dispatch_trigger(trigger)
    }

    pub(super) fn project_construct(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if let Some(planned) = self.construct_mount(world) {
            TintedProjection::excavate_cyan(BuildBlockProjection::new(planned)).project(target);
        } else {
            SilentProjection::new().project(target);
        }
    }
}

impl AvatarMotor for MultiToolAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) { self.origin.rotate_view(dx, dy); }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        let stance = self.active_stance();
        let planned = stance.constructing_mode().then(|| self.construct_mount(world)).flatten();
        match planned {
            Some(mount) => mount.transfer_mold(|mold| {
                let marker = BlueprintFirstMount::new(SatchelDeductedMount::new(
                    PlannedBlockMount::new(mount),
                    mold.medium(),
                ));
                ModalGuardImpulse::new(EmptyHandGuardImpulse::new(ToolHandImpulse::new(
                    OriginImpulse::new(),
                    stance,
                    marker,
                )))
                .act(side, self.origin.as_mut(), &mut self.stream, world)
            }),
            None => ModalGuardImpulse::new(EmptyHandGuardImpulse::new(ToolHandImpulse::new(
                OriginImpulse::new(),
                stance,
                SilentMount::new(),
            )))
            .act(side, self.origin.as_mut(), &mut self.stream, world),
        }
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.stream = self.stream.cease();
        self.origin.release_hand(world)
    }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let changed = self.origin.step_digging(world);
        if self.origin.satchel_open() || self.origin.helm_occupied() || !self.active_stance().excavating_mode() {
            self.stream = self.stream.cease();
            return changed;
        }
        if self.stream.extracting() {
            let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
            let edge = self.origin.mounted_nozzle().mining_edge();
            if let Some(face) = world.aimed_surface_face(eye, forward) {
                if world.surface_yields_to(eye, forward, edge) {
                    self.stream = self.stream.sustain(face, 1.0 / 120.0);
                } else {
                    self.stream = self.stream.cease();
                }
            } else {
                self.stream = self.stream.cease();
            }
        }
        changed
    }

    fn adjust_aimed_rig(&mut self, trigger: InputTrigger, world: &mut dyn PlanetaryWorld) -> bool {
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
    }

    fn emit_reticle_for_aspect(&self, aspect: f32, target: &mut dyn MeshTarget) {
        self.origin.emit_reticle_for_aspect(aspect, target);
    }
}
