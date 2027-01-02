use std::collections::HashMap;
use glam::{Mat4, Vec3};
use engine::{FramePass, Mesh};
use world::{
    BlueprintScreen, CraftBlueprint, CraftIdentity, CraftPose, LaunchTriptych, MeshTarget,
    PerchedOptic, VesselSink,
};
use crate::surface::PlatformSurface;
use super::hull_worker::HullMeshDeck;

/// Immutable GPU hull cache signature pairing structural fingerprint with stationary baking mode (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HullSignature {
    fingerprint: u64,
    stationary: bool,
}

impl HullSignature {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(fingerprint: u64, stationary: bool) -> Self {
        Self { fingerprint, stationary }
    }

    pub(super) const fn stationary(self) -> bool {
        self.stationary
    }
}

/// Polymorphic nearby cockpit launch-triptych detection state (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum NearbyTriptych {
    Absent,
    Detected(LaunchTriptych),
}

/// GPU-cached local-space vehicle hull registry transforming hulls via `FramePass::apply_model` (`4` fields).
pub struct VesselStage {
    hulls: HashMap<CraftIdentity, (HullSignature, Box<dyn Mesh>)>,
    instances: Vec<(CraftIdentity, Mat4)>,
    foundry: HullMeshDeck,
    screen: (Vec3, PerchedOptic, NearbyTriptych),
}

impl VesselStage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(
        hulls: HashMap<CraftIdentity, (HullSignature, Box<dyn Mesh>)>,
        instances: Vec<(CraftIdentity, Mat4)>,
        foundry: HullMeshDeck,
        screen: (Vec3, PerchedOptic, NearbyTriptych),
    ) -> Self {
        Self { hulls, instances, foundry, screen }
    }

    pub fn empty() -> Self {
        Self::new(
            HashMap::new(),
            Vec::with_capacity(16),
            HullMeshDeck::spawned(),
            (Vec3::ZERO, PerchedOptic::Absent, NearbyTriptych::Absent),
        )
    }

    pub fn clear_frame(&mut self, viewer: Vec3) {
        self.instances.clear();
        self.screen = (viewer, PerchedOptic::Absent, NearbyTriptych::Absent);
    }

    pub const fn cockpit_screen(&self) -> PerchedOptic {
        self.screen.1
    }

    pub const fn launch_triptych(&self) -> Option<LaunchTriptych> {
        match self.screen.2 {
            NearbyTriptych::Detected(t) => Some(t),
            NearbyTriptych::Absent => None,
        }
    }

    pub fn record_vessel(
        &mut self,
        surface: &dyn PlatformSurface,
        blueprint: &CraftBlueprint,
        pose: CraftPose,
        kinematic_out: &mut dyn MeshTarget,
    ) {
        if matches!(self.screen.1, PerchedOptic::Absent) {
            if let Some((screen, ray)) = BlueprintScreen::new(blueprint).resolve_feed(pose) {
                let to_eye = self.screen.0 - screen.center();
                if to_eye.length_squared() < 16.0 && to_eye.dot(screen.inward_normal()) > 0.0 {
                    self.screen.1 = PerchedOptic::Mounted(screen, ray);
                }
            }
        }
        if matches!(self.screen.2, NearbyTriptych::Absent) {
            if let Some(triptych) = LaunchTriptych::resolve(blueprint, pose) {
                if triptych.within_sight(self.screen.0, 16.0) {
                    self.screen.2 = NearbyTriptych::Detected(triptych);
                }
            }
        }
        self.foundry.drain_completed(|done| {
            let (done_id, done_sig, batch) = done.into_parts();
            let uploaded = match self.hulls.remove(&done_id) {
                Some((_, prev)) => surface.replace_mesh(&*prev, &batch),
                None => surface.upload_mesh(&batch),
            };
            self.hulls.insert(done_id, (done_sig, uploaded));
        });
        let id = blueprint.identity();
        if id.assigned() {
            let stationary = pose.stationary();
            let sig = HullSignature::new(blueprint.hull_fingerprint(), stationary);
            let cached_entry = self.hulls.get(&id).map(|(cached, _)| *cached);
            let stale = cached_entry.is_none_or(|cached| cached != sig);
            if stale {
                if HullMeshDeck::should_async(blueprint, cached_entry.is_some()) {
                    self.foundry.dispatch_async(id, sig, blueprint);
                } else {
                    let batch = self.foundry.build_sync(sig, blueprint);
                    let uploaded = match self.hulls.remove(&id) {
                        Some((_, prev)) => surface.replace_mesh(&*prev, batch),
                        None => surface.upload_mesh(batch),
                    };
                    self.hulls.insert(id, (sig, uploaded));
                }
            }
            self.instances.push((id, pose.model_matrix()));
            if !stationary {
                blueprint.emit_kinematic_parts(pose, kinematic_out);
            }
        } else {
            blueprint.emit_at(pose, kinematic_out);
        }
    }
}

impl Mesh for VesselStage {
    fn draw(&self, pass: &mut dyn FramePass) {
        if self.instances.is_empty() {
            return;
        }
        for (id, model) in &self.instances {
            if let Some((_, hull)) = self.hulls.get(id) {
                pass.apply_model(*model);
                hull.draw(pass);
            }
        }
        pass.apply_model(Mat4::IDENTITY);
    }

    fn release(&self, reclaim: &mut dyn engine::SlotReclamation) {
        for (_, hull) in self.hulls.values() {
            hull.release(reclaim);
        }
    }
}

/// Frame-scoped `VesselSink` routing GPU hulls to `VesselStage` and animated sub-parts to `MeshTarget` (`3` fields).
pub(super) struct VesselFrameSink<'a> {
    stage: &'a mut VesselStage,
    surface: &'a dyn PlatformSurface,
    figures: &'a mut dyn MeshTarget,
}

impl<'a> VesselFrameSink<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(
        stage: &'a mut VesselStage,
        surface: &'a dyn PlatformSurface,
        figures: &'a mut dyn MeshTarget,
    ) -> Self {
        Self { stage, surface, figures }
    }
}

impl VesselSink for VesselFrameSink<'_> {
    fn receive_vessel(&mut self, blueprint: &CraftBlueprint, pose: CraftPose) {
        self.stage.record_vessel(self.surface, blueprint, pose, self.figures);
    }
}
