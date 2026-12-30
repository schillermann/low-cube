mod aperture;
mod aperture_mesh;
mod assembly;
mod dock_lintels;
mod ladder;
mod placed;

#[cfg(test)]
mod tests;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::airlock_panel::JambPanels;
use super::cell::GridCell;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;
use self::assembly::{
    DockingCollar, FloorPocketLeaf, FloorPocketSlot, HatchFrame, HatchParts, PlugPocketLeaf,
    RecessedBay, SealBeacon,
};

pub use self::aperture::HatchAperture;
pub use self::assembly::HatchAssembly;
pub use self::dock_lintels::HatchFaction;
pub use voxel_prism::{HatchForm, HatchPose};
pub use self::ladder::BoardingLadderMesh;
pub(crate) use self::placed::PlacedHatch;

pub(self) const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
pub(self) const GUNMETAL: Vec3 = Vec3::new(0.20, 0.22, 0.26);
pub(self) const RAIL_STEEL: Vec3 = Vec3::new(0.64, 0.69, 0.75);
pub(self) const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
pub(self) const HATCH_EMERALD: Vec3 = Vec3::new(0.20, 0.94, 0.58);
pub(self) const LADDER_AMBER: Vec3 = Vec3::new(0.96, 0.62, 0.16);
pub(self) const HATCH_SPAN_HEIGHT: f32 = 2.50;
pub(self) const DOCK_HEADER_HEIGHT: f32 = 0.45;
pub(self) const HATCH_FRAME_HEIGHT: f32 = HATCH_SPAN_HEIGHT + DOCK_HEADER_HEIGHT;
pub(self) const HATCH_HALF_WIDTH: f32 = 0.75;
pub(self) const FRAME_RECESS: f32 = 0.08;
pub(self) const FRAME_DEPTH: f32 = 0.12;
pub(self) const FRAME_WALL: f32 = 0.08;
pub(self) const FRAME_JAMB: f32 = 0.25;
pub(self) const LEAF_SLIDE_SPAN: f32 = 1.04;
pub(self) const LEAF_DROP_SPAN: f32 = HATCH_SPAN_HEIGHT - FRAME_WALL;

/// Upright walk-through (`1.00 m` 2-block opening in recessed `1.50 m × 2.95 m` bay with faction docking lintel) Expanse pressure hatch (`4` fields).
pub struct CockpitHatchMesh {
    heading: WedgeHeading,
    form: HatchForm,
    progress: f32,
    faction: HatchFaction,
}

impl CockpitHatchMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_faction(
        heading: WedgeHeading,
        form: HatchForm,
        progress: f32,
        faction: HatchFaction,
    ) -> Self {
        Self { heading, form, progress, faction }
    }

    #[cfg(test)]
    pub const fn with_form(heading: WedgeHeading, form: HatchForm, progress: f32) -> Self {
        Self::with_faction(heading, form, progress, HatchFaction::Mcrn)
    }

    /// Secondary constructor decoding a `MoldArchetype` code into its `HatchForm` and actuation progress for `medium`.
    pub fn for_medium(medium: BlockMedium, heading: WedgeHeading, code: u8) -> Self {
        let pose = HatchPose::from_code(code);
        Self::with_faction(heading, pose.form(), pose.progress(), HatchFaction::from_medium(medium))
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let aperture = HatchAperture::around(cell, floor_elev, self.heading);
        let hatch_frame = HatchFrame::new(self.faction);
        let recess = RecessedBay::new();
        let jambs = JambPanels::new(self.progress);
        let beacon = SealBeacon::new(self.progress);
        let collar = DockingCollar::new(self.faction);
        match self.form {
            HatchForm::FloorPocket => {
                let slot = FloorPocketSlot::new();
                let leaf = FloorPocketLeaf::new(self.progress, self.faction);
                let parts: [&dyn HatchAssembly; 7] = [&hatch_frame, &recess, &jambs, &slot, &leaf, &beacon, &collar];
                HatchParts::new(&parts).emit_hatch(&aperture, frame, target);
            }
            HatchForm::LateralPocket => {
                let leaf = PlugPocketLeaf::new(self.progress, self.faction);
                let parts: [&dyn HatchAssembly; 6] = [&hatch_frame, &recess, &jambs, &leaf, &beacon, &collar];
                HatchParts::new(&parts).emit_hatch(&aperture, frame, target);
            }
        }
    }
}
