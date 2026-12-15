use std::collections::HashMap;
use glam::{Mat4, Vec3};
use engine::{FramePass, Mesh, QuadBatch};
use world::{
    BlueprintScreen, CraftBlueprint, CraftIdentity, CraftPose, LaunchTriptych, MeshTarget,
    PerchedOptic, VesselSink,
};
use crate::surface::PlatformSurface;

/// Immutable GPU hull cache signature pairing structural fingerprint with stationary baking mode (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HullSignature {
    fingerprint: u64,
    stationary: bool,
}

impl HullSignature {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(fingerprint: u64, stationary: bool) -> Self {
        Self { fingerprint, stationary }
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
    scratch: QuadBatch,
    screen: (Vec3, PerchedOptic, NearbyTriptych),
}

impl VesselStage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        hulls: HashMap<CraftIdentity, (HullSignature, Box<dyn Mesh>)>,
        instances: Vec<(CraftIdentity, Mat4)>,
        scratch: QuadBatch,
        screen: (Vec3, PerchedOptic, NearbyTriptych),
    ) -> Self {
        Self { hulls, instances, scratch, screen }
    }

    pub fn empty() -> Self {
        Self::new(
            HashMap::new(),
            Vec::with_capacity(16),
            QuadBatch::with_quad_capacity(1_024),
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
        let id = blueprint.identity();
        if id.assigned() {
            let stationary = pose.stationary();
            let sig = HullSignature::new(blueprint.hull_fingerprint(), stationary);
            let stale = self.hulls.get(&id).is_none_or(|(cached, _)| *cached != sig);
            if stale {
                self.scratch.clear();
                if stationary {
                    blueprint.emit_stationary_hull(&mut self.scratch);
                } else {
                    blueprint.emit_local_hull(&mut self.scratch);
                }
                let uploaded = match self.hulls.remove(&id) {
                    Some((_, prev)) => surface.replace_mesh(&*prev, &self.scratch),
                    None => surface.upload_mesh(&self.scratch),
                };
                self.hulls.insert(id, (sig, uploaded));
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
