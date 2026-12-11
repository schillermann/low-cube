use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::cell::GridCell;
use super::super::timber_grain::BlockMedium;
use super::super::wedge::WedgeHeading;
use super::{CHARCOAL, GUNMETAL, MCRN_ORANGE, RAIL_STEEL};

/// Static 1-block (`0.50 m` tall) exterior MCRN boarding ladder segment (`1` field).
pub struct BoardingLadderMesh {
    heading: WedgeHeading,
}

impl BoardingLadderMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1), top) = (cell.u_bounds(), cell.v_bounds(), floor_elev + GridCell::SPAN);
        let (uc, vc) = cell.center();
        let (ru_a, rv_a, ru_b, rv_b, bu0, bu1, bv0, bv1) = match self.heading {
            WedgeHeading::East => (u0 + 0.11, vc - 0.16, u0 + 0.11, vc + 0.16, u0, u0 + 0.11, vc - 0.17, vc + 0.17),
            WedgeHeading::West => (u1 - 0.11, vc - 0.16, u1 - 0.11, vc + 0.16, u1 - 0.11, u1, vc - 0.17, vc + 0.17),
            WedgeHeading::North => (uc - 0.16, v0 + 0.11, uc + 0.16, v0 + 0.11, uc - 0.17, uc + 0.17, v0, v0 + 0.11),
            WedgeHeading::South => (uc - 0.16, v1 - 0.11, uc + 0.16, v1 - 0.11, uc - 0.17, uc + 0.17, v1 - 0.11, v1),
        };
        for y in [floor_elev + 0.08, top - 0.11] {
            BlockMedium::emit_box(bu0, bu1, bv0, bv1, y, y + 0.03, frame, CHARCOAL, GUNMETAL, true, target);
        }
        for (ru, rv) in [(ru_a, rv_a), (ru_b, rv_b)] {
            BlockMedium::emit_box(ru - 0.022, ru + 0.022, rv - 0.022, rv + 0.022, floor_elev, top, frame, RAIL_STEEL, RAIL_STEEL, true, target);
        }
        for y in [floor_elev + 0.11, floor_elev + 0.36] {
            BlockMedium::emit_box(
                ru_a.min(ru_b) - 0.018, ru_a.max(ru_b) + 0.018,
                rv_a.min(rv_b) - 0.018, rv_a.max(rv_b) + 0.018,
                y, y + 0.032, frame, MCRN_ORANGE, MCRN_ORANGE, true, target,
            );
        }
    }
}
