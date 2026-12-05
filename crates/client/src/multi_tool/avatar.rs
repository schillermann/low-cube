use glam::Vec3;
use world::{MeshTarget, PlanetaryWorld, PlannedMount};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar, AvatarMotor};
use crate::controls::{ActionBindings, ControlAction, InputTrigger, KeyboardControls};
use crate::holo_slate::SightCapture;
use super::beam_stream::BeamStream;
use super::projection::{
    ActiveBeamProjection, BuildBlockProjection, ExtractionParticles, FaceGlowProjection,
    HoloProjection, PyramidBeamProjection, SilentProjection,
};
use super::stance::{SatchelBlockChoice, ToolStance};

/// Pure-OOP `Avatar` decorator orchestrating the 3-state Multi-Tool stance, face highlight, holo-beam, and particles (`4` fields).
pub struct MultiToolAvatar {
    pub(super) origin: Box<dyn Avatar>,
    pub(super) stance: ToolStance,
    stream: BeamStream,
    bindings: ActionBindings,
}

impl MultiToolAvatar {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        origin: Box<dyn Avatar>,
        stance: ToolStance,
        stream: BeamStream,
        bindings: ActionBindings,
    ) -> Self {
        Self { origin, stance, stream, bindings }
    }

    /// Secondary constructor aligning initial stance with the avatar's currently held hands (always right hand when drawn).
    pub fn wrapping(origin: Box<dyn Avatar>, bindings: ActionBindings) -> Self {
        let initial = ToolStance::from_hand_codes(origin.snapshot_manifest().held_codes());
        let mut this = Self::new(origin, initial, BeamStream::dormant(), bindings);
        this.ensure_right_hand();
        this
    }

    #[cfg(test)]
    pub const fn stance(&self) -> ToolStance {
        self.stance
    }

    fn ensure_right_hand(&mut self) {
        if self.stance.hands_free() {
            return;
        }
        let tool = HeldRelic::RigWrench.code();
        let (right, left) = self.origin.snapshot_manifest().held_codes();
        if right != tool && left == tool {
            let nozzle = self.origin.mounted_nozzle();
            let mut manifest = self.origin.snapshot_manifest();
            manifest.reconcile_hands(tool, right);
            self.origin.commit_manifest(manifest);
            self.origin.mount_nozzle(nozzle);
        }
    }

    fn muzzle_origin(&self) -> Vec3 {
        self.origin.tool_muzzle().unwrap_or_else(|| {
            let (eye, forward, _, right, cam_up) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
            eye + right * 0.21 - cam_up * 0.15 + forward * 0.56
        })
    }

    fn sync_hands_to_stance(&mut self) {
        let nozzle = self.origin.mounted_nozzle();
        let mut manifest = self.origin.snapshot_manifest();
        if self.stance.hands_free() {
            manifest.reconcile_hands(0, 0);
        } else {
            let tool = HeldRelic::RigWrench.code();
            if manifest.count_of(tool) > 0 {
                manifest.reconcile_hands(tool, 0);
            } else {
                self.stance = self.stance.toggle_holster();
                return;
            }
        }
        self.origin.commit_manifest(manifest);
        self.origin.mount_nozzle(nozzle);
    }

    pub(super) fn construct_mount(&self, world: &dyn PlanetaryWorld) -> Option<PlannedMount> {
        if let Some(armed) = self.origin.planned_mount(world) {
            return Some(armed);
        }
        let (_, mold) = SatchelBlockChoice::new(self.origin.snapshot_manifest()).selected_block()?;
        let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        world.plan_molded_block(eye, forward, foot_pos, mold)
    }

    fn place_construct_block(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        if self.origin.planned_mount(world).is_some() && self.origin.act_hand(1.0, world) {
            return true;
        }
        let manifest = self.origin.snapshot_manifest();
        let Some((relic, mold)) = SatchelBlockChoice::new(manifest).selected_block() else {
            return false;
        };
        let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        if !world.place_molded_surface_block(eye, forward, foot_pos, mold) {
            return false;
        }
        let nozzle = self.origin.mounted_nozzle();
        let mut updated = manifest;
        updated.deduct_code_if_present(relic.code(), 1);
        self.origin.commit_manifest(updated);
        self.origin.mount_nozzle(nozzle);
        true
    }

    fn begin_excavation(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        let edge = self.origin.mounted_nozzle().mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                self.stream = BeamStream::begin(face);
            }
        }
        self.origin.act_hand(-1.0, world)
    }

    pub(super) fn project_excavate(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        let muzzle = self.muzzle_origin();
        if let Some((face, phase)) = self.stream.active_face() {
            let pyramid = PyramidBeamProjection::new(FaceGlowProjection::cyan(face, phase), muzzle, face, 0.18);
            let beam = ActiveBeamProjection::new(pyramid, muzzle, face, phase);
            ExtractionParticles::new(beam, muzzle, face, phase).project(target);
            return;
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(self.origin.as_ref()).aim_ray();
        let edge = self.origin.mounted_nozzle().mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                PyramidBeamProjection::new(FaceGlowProjection::cyan(face, 0.0), muzzle, face, 0.10)
                    .project(target);
                return;
            }
        }
        SilentProjection::new().project(target);
    }
    pub(super) fn apply_tool_attire(&mut self, attire: EvaAttire) {
        self.origin.apply_attire(attire);
        self.stance = ToolStance::from_hand_codes(self.origin.snapshot_manifest().held_codes());
        self.ensure_right_hand();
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
            self.stance = self.stance.toggle_holster();
            self.sync_hands_to_stance();
            return true;
        }
        if self.bindings.matches(ControlAction::SatchelLeft, trigger) {
            if self.stance.hands_free() {
                return false;
            }
            self.stream = self.stream.cease();
            self.stance = self.stance.toggle_mode();
            self.sync_hands_to_stance();
            return true;
        }
        self.origin.dispatch_trigger(trigger)
    }

    pub(super) fn project_construct(&self, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        if let Some(planned) = self.construct_mount(world) {
            BuildBlockProjection::new(planned).project(target);
        } else {
            SilentProjection::new().project(target);
        }
    }
}

impl AvatarMotor for MultiToolAvatar {
    fn rotate_view(&mut self, dx: f32, dy: f32) { self.origin.rotate_view(dx, dy); }

    fn act_hand(&mut self, side: f32, world: &mut dyn PlanetaryWorld) -> bool {
        if self.origin.satchel_open() || self.origin.helm_occupied() {
            self.stream = self.stream.cease();
            return self.origin.act_hand(side, world);
        }
        self.stance.dispatch_with(
            (self, world),
            |(this, w)| {
                this.stream = this.stream.cease();
                this.origin.act_hand(side, w)
            },
            |(this, w)| this.begin_excavation(w),
            |(this, w)| {
                this.stream = this.stream.cease();
                this.place_construct_block(w)
            },
        )
    }

    fn release_hand(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        self.stream = self.stream.cease();
        self.origin.release_hand(world)
    }

    fn step_digging(&mut self, world: &mut dyn PlanetaryWorld) -> bool {
        let changed = self.origin.step_digging(world);
        if self.origin.satchel_open() || self.origin.helm_occupied() || !self.stance.excavating_mode() {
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
