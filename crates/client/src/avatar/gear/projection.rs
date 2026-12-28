use glam::{Mat4, Vec3};
use world::{MeshTarget, PlanetaryWorld, PlannedMount};
use crate::attire::{
    BodyPose, EvaAttire, IntercomBust, SightMode, StrideRhythm, TabletPresentation, ToolHologram,
};
use crate::blueprint::BlueprintFolio;
use crate::earthworks::{PalmEarthworks, SurfaceReach};

/// Focused read-only appearance, hologram, and preview stage for an avatar's equipped EVA gear (`4` fields).
#[derive(Clone, Copy)]
pub struct GearStage<'a> {
    attire: &'a EvaAttire,
    earthworks: &'a PalmEarthworks,
    folio: &'a BlueprintFolio,
    console_tablet: TabletPresentation,
}

impl<'a> GearStage<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_console_tablet(
        attire: &'a EvaAttire,
        earthworks: &'a PalmEarthworks,
        folio: &'a BlueprintFolio,
        console_tablet: TabletPresentation,
    ) -> Self {
        Self { attire, earthworks, folio, console_tablet }
    }

    pub const fn new(attire: &'a EvaAttire, earthworks: &'a PalmEarthworks, folio: &'a BlueprintFolio) -> Self {
        Self::with_console_tablet(attire, earthworks, folio, TabletPresentation::stowed())
    }

    fn tablet_presentation(&self) -> TabletPresentation {
        let base = if self.folio.open() {
            TabletPresentation::raised()
        } else {
            self.earthworks.arm_presentation()
        };
        base.dominant(self.console_tablet)
    }

    pub fn scale_pose(&self, pose: BodyPose) -> BodyPose {
        self.attire.scaled_pose(&pose)
    }

    pub fn emit_appearance(
        &self,
        pose: &BodyPose,
        sight: SightMode,
        view_dir: Vec3,
        up: Vec3,
        rhythm: StrideRhythm,
        target: &mut dyn MeshTarget,
    ) {
        self.earthworks.emit_attire(self.attire, pose, sight, self.tablet_presentation(), target);
        self.earthworks.emit_debris(view_dir, up, rhythm, target);
    }

    pub fn emit_tool_hologram(
        &self,
        pose: &BodyPose,
        sight: SightMode,
        hologram: ToolHologram,
        target: &mut dyn MeshTarget,
    ) {
        self.attire.emit_tool_hologram(pose, sight, self.tablet_presentation(), hologram, target);
    }

    pub fn tool_muzzle(&self, pose: &BodyPose, sight: SightMode) -> Option<Vec3> {
        self.attire.tool_muzzle(pose, sight, self.tablet_presentation(), self.earthworks.mounted_nozzle())
    }

    pub fn emit_inspection(&self, pose: &BodyPose, canvas: crate::menu::AspectCanvas, target: &mut dyn MeshTarget) {
        self.earthworks.emit_inspection(self.folio, *self.attire, pose, canvas, target);
    }

    pub fn planned_mount(&self, reach: SurfaceReach, world: &dyn PlanetaryWorld) -> Option<PlannedMount> {
        (!self.folio.open()).then(|| self.earthworks.planned_mount(reach, *self.attire, world)).flatten()
    }

    pub fn emit_preview(&self, reach: SurfaceReach, world: &dyn PlanetaryWorld, target: &mut dyn MeshTarget) {
        self.folio.emit_crane_weld(target);
        if !self.folio.open() {
            self.earthworks.emit_preview(reach, *self.attire, world, target);
        }
    }

    pub fn emit_intercom(&self, aspect: f32, head_angles: (f32, f32), target: &mut dyn MeshTarget) -> Mat4 {
        IntercomBust::new(*self.attire, head_angles).emit(aspect, target)
    }
}
