use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::relief::CockpitScreen;
use crate::MeshTarget;
use super::cell::GridCell;
use super::cockpit_bulkhead::BulkheadFrame;
use super::wedge::WedgeHeading;

const CASING_DARK: Vec3 = Vec3::new(0.11, 0.13, 0.16);
const BEZEL_METAL: Vec3 = Vec3::new(0.22, 0.26, 0.31);
const SCREEN_OBSIDIAN: Vec3 = Vec3::new(0.02, 0.04, 0.07);
const RIM_CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);

/// Thin wall-mounted Expanse digital signage panel flush against any block face (`1` private field).
pub struct WallDisplayMesh {
    heading: WedgeHeading,
}

impl WallDisplayMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    /// World-space 3D screen quad aligned to the front glass of this wall display facing the viewer.
    pub fn screen_at(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame) -> CockpitScreen {
        let wall = BulkheadFrame::mounted(cell, floor_elev, self.heading, frame);
        let width = 0.42_f32;
        let height = 0.36_f32;
        let bl = wall.point(-width * 0.5, 0.179, 0.07);
        let br = wall.point(width * 0.5, 0.179, 0.07);
        let tl = wall.point(-width * 0.5, 0.179, 0.07 + height);
        CockpitScreen::new(bl, br - bl, tl - bl, width / height)
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let wall = BulkheadFrame::mounted(cell, floor_elev, self.heading, frame);
        wall.emit_prism([-0.24, 0.205, 0.04], [0.24, 0.250, 0.46], CASING_DARK, target);
        wall.emit_prism([-0.23, 0.185, 0.05], [0.23, 0.208, 0.45], BEZEL_METAL, target);
        wall.emit_inward_glow(-0.21, 0.21, 0.185, 0.07, 0.43, SCREEN_OBSIDIAN, 0.45, target);
        wall.emit_inward_glow(-0.205, 0.205, 0.184, 0.422, 0.434, RIM_CYAN, 0.90, target);
    }
}
