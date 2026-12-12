use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::cell::GridCell;
use super::cockpit_bulkhead::{ArmorBulkhead, BulkheadFixture, BulkheadFrame};
use super::wedge::WedgeHeading;

const GUNMETAL: Vec3 = Vec3::new(0.18, 0.20, 0.23);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
const VISOR_GLOW: Vec3 = Vec3::new(0.95, 0.56, 0.18);

/// `BulkheadFixture` decorator adding the exterior MCRN amber visor slit and calm armored interior rib (`1` field).
struct VisorBulkhead<P> {
    origin: P,
}

impl<P> VisorBulkhead<P> {
    const fn new(origin: P) -> Self {
        Self { origin }
    }
}

impl<P: BulkheadFixture> BulkheadFixture for VisorBulkhead<P> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        wall.emit_prism([-0.23, 0.244, 0.06], [0.23, 0.256, 0.12], MCRN_ORANGE, target);
        wall.emit_outward_glow(-0.16, 0.16, 0.25, 0.20, 0.36, VISOR_GLOW, 0.72, target);
        wall.emit_prism([-0.22, 0.115, 0.04], [0.22, 0.125, 0.46], GUNMETAL, target);
    }
}

/// Flush `0.125 m` MCRN armored exterior sensor visor bulkhead (`1` field).
pub struct ArmoredViewportMesh {
    heading: WedgeHeading,
}

impl ArmoredViewportMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let wall = BulkheadFrame::mounted(cell, floor_elev, self.heading, frame);
        VisorBulkhead::new(ArmorBulkhead::new()).emit(&wall, target);
    }
}

pub use super::landing_leg::{LandingLegMesh, LANDING_LEG_DROP};
