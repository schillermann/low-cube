use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.18, 0.20, 0.23);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
const VISOR_GLOW: Vec3 = Vec3::new(0.95, 0.56, 0.18);

/// Sculpted MCRN armored tactical visor / recessed nose sensor slit block (`1` field).
pub struct ArmoredViewportMesh {
    heading: WedgeHeading,
}

impl ArmoredViewportMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1), top) = (cell.u_bounds(), cell.v_bounds(), floor_elev + GridCell::SPAN);
        BlockMedium::emit_box(u0, u1, v0, v1, floor_elev, top, frame, CHARCOAL, GUNMETAL, true, target);
        BlockMedium::emit_box(
            u0 + 0.02, u1 - 0.02, v0 + 0.02, v1 - 0.02,
            floor_elev + 0.06, floor_elev + 0.12, frame, MCRN_ORANGE, MCRN_ORANGE, false, target,
        );
        let (p0, p1, p2, p3, n) = match self.heading {
            WedgeHeading::East => (
                frame.point_at(u1 + 0.006, v0 + 0.09, floor_elev + 0.20),
                frame.point_at(u1 + 0.006, v1 - 0.09, floor_elev + 0.20),
                frame.point_at(u1 + 0.006, v1 - 0.09, floor_elev + 0.36),
                frame.point_at(u1 + 0.006, v0 + 0.09, floor_elev + 0.36),
                frame.tangent(),
            ),
            WedgeHeading::West => (
                frame.point_at(u0 - 0.006, v1 - 0.09, floor_elev + 0.20),
                frame.point_at(u0 - 0.006, v0 + 0.09, floor_elev + 0.20),
                frame.point_at(u0 - 0.006, v0 + 0.09, floor_elev + 0.36),
                frame.point_at(u0 - 0.006, v1 - 0.09, floor_elev + 0.36),
                -frame.tangent(),
            ),
            WedgeHeading::North => (
                frame.point_at(u1 - 0.09, v1 + 0.006, floor_elev + 0.20),
                frame.point_at(u0 + 0.09, v1 + 0.006, floor_elev + 0.20),
                frame.point_at(u0 + 0.09, v1 + 0.006, floor_elev + 0.36),
                frame.point_at(u1 - 0.09, v1 + 0.006, floor_elev + 0.36),
                frame.bitangent(),
            ),
            WedgeHeading::South => (
                frame.point_at(u0 + 0.09, v0 - 0.006, floor_elev + 0.20),
                frame.point_at(u1 - 0.09, v0 - 0.006, floor_elev + 0.20),
                frame.point_at(u1 - 0.09, v0 - 0.006, floor_elev + 0.36),
                frame.point_at(u0 + 0.09, v0 - 0.006, floor_elev + 0.36),
                -frame.bitangent(),
            ),
        };
        target.push_quad(Quad::glowing(p0, p1, p2, p3, n, VISOR_GLOW, 0.72));
    }
}

pub use super::landing_leg::{LandingLegMesh, LANDING_LEG_DROP};
