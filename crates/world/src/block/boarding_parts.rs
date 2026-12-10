use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.20, 0.22, 0.26);
const RAIL_STEEL: Vec3 = Vec3::new(0.64, 0.69, 0.75);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
const HATCH_EMERALD: Vec3 = Vec3::new(0.20, 0.94, 0.58);
const LADDER_AMBER: Vec3 = Vec3::new(0.96, 0.62, 0.16);
const LADDER_DEPLOY_DEPTH: f32 = 2.0;
const HATCH_SPAN_HEIGHT: f32 = 1.50;
const HATCH_HALF_WIDTH: f32 = 0.44;
const FRAME_WALL: f32 = 0.08;

/// Polymorphic human-sized (`0.88 m × 1.50 m`) pressure hatch geometry contract composed via decorators.
pub trait HatchAssembly {
    fn emit_hatch(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

struct HatchFrame {
    heading: WedgeHeading,
}

impl HatchFrame {
    const fn new(heading: WedgeHeading) -> Self { Self { heading } }

    fn span_box(&self, cell: GridCell) -> (f32, f32, f32, f32) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let (uc, vc) = cell.center();
        match self.heading {
            WedgeHeading::East => (u1 - 0.12, u1, vc - HATCH_HALF_WIDTH, vc + HATCH_HALF_WIDTH),
            WedgeHeading::West => (u0, u0 + 0.12, vc - HATCH_HALF_WIDTH, vc + HATCH_HALF_WIDTH),
            WedgeHeading::North => (uc - HATCH_HALF_WIDTH, uc + HATCH_HALF_WIDTH, v1 - 0.12, v1),
            WedgeHeading::South => (uc - HATCH_HALF_WIDTH, uc + HATCH_HALF_WIDTH, v0, v0 + 0.12),
        }
    }
}

impl HatchAssembly for HatchFrame {
    fn emit_hatch(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (fu0, fu1, fv0, fv1) = self.span_box(cell);
        let top = floor_elev + HATCH_SPAN_HEIGHT;
        // Sill and lintel beams
        BlockMedium::emit_box(fu0, fu1, fv0, fv1, floor_elev, floor_elev + FRAME_WALL, frame, CHARCOAL, MCRN_ORANGE, true, target);
        BlockMedium::emit_box(fu0, fu1, fv0, fv1, top - FRAME_WALL, top, frame, CHARCOAL, MCRN_ORANGE, true, target);
        // Left & right armored jamb posts
        if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            BlockMedium::emit_box(fu0, fu0 + FRAME_WALL, fv0, fv1, floor_elev + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
            BlockMedium::emit_box(fu1 - FRAME_WALL, fu1, fv0, fv1, floor_elev + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
        } else {
            BlockMedium::emit_box(fu0, fu1, fv0, fv0 + FRAME_WALL, floor_elev + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
            BlockMedium::emit_box(fu0, fu1, fv1 - FRAME_WALL, fv1, floor_elev + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
        }
    }
}

struct SealedHatchLeaf<H> {
    inner: H,
    heading: WedgeHeading,
}

impl<H: HatchAssembly> SealedHatchLeaf<H> {
    const fn new(inner: H, heading: WedgeHeading) -> Self { Self { inner, heading } }
}

impl<H: HatchAssembly> HatchAssembly for SealedHatchLeaf<H> {
    fn emit_hatch(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(cell, floor_elev, frame, target);
        let (fu0, fu1, fv0, fv1) = HatchFrame::new(self.heading).span_box(cell);
        let (y0, y1) = (floor_elev + FRAME_WALL, floor_elev + HATCH_SPAN_HEIGHT - FRAME_WALL);
        let (du0, du1, dv0, dv1, lu0, lu1, lv0, lv1, led_n) = match self.heading {
            WedgeHeading::East => (fu1 - 0.06, fu1 + 0.025, fv0 + FRAME_WALL, fv1 - FRAME_WALL, fu1 + 0.028, fu1 + 0.028, fv1 - 0.22, fv1 - 0.12, frame.tangent()),
            WedgeHeading::West => (fu0 - 0.025, fu0 + 0.06, fv0 + FRAME_WALL, fv1 - FRAME_WALL, fu0 - 0.028, fu0 - 0.028, fv0 + 0.12, fv0 + 0.22, -frame.tangent()),
            WedgeHeading::North => (fu0 + FRAME_WALL, fu1 - FRAME_WALL, fv1 - 0.06, fv1 + 0.025, fu0 + 0.12, fu0 + 0.22, fv1 + 0.028, fv1 + 0.028, frame.bitangent()),
            WedgeHeading::South => (fu0 + FRAME_WALL, fu1 - FRAME_WALL, fv0 - 0.025, fv0 + 0.06, fu1 - 0.22, fu1 - 0.12, fv0 - 0.028, fv0 - 0.028, -frame.bitangent()),
        };
        BlockMedium::emit_box(du0, du1, dv0, dv1, y0, y1, frame, GUNMETAL, CHARCOAL, true, target);
        let mid_y = (y0 + y1) * 0.5;
        BlockMedium::emit_box(du0, du1, dv0, dv1, mid_y - 0.04, mid_y + 0.04, frame, MCRN_ORANGE, MCRN_ORANGE, false, target);
        let (p0, p1, p2, p3) = (
            frame.point_at(lu0, lv0, y1 - 0.14), frame.point_at(lu1, lv1, y1 - 0.14),
            frame.point_at(lu1, lv1, y1 - 0.06), frame.point_at(lu0, lv0, y1 - 0.06),
        );
        target.push_quad(Quad::glowing(p0, p1, p2, p3, led_n, HATCH_EMERALD, 0.90));
    }
}

struct SwungHatchLeaf<H> {
    inner: H,
    heading: WedgeHeading,
}

impl<H: HatchAssembly> SwungHatchLeaf<H> {
    const fn new(inner: H, heading: WedgeHeading) -> Self { Self { inner, heading } }
}

impl<H: HatchAssembly> HatchAssembly for SwungHatchLeaf<H> {
    fn emit_hatch(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(cell, floor_elev, frame, target);
        let (fu0, fu1, fv0, fv1) = HatchFrame::new(self.heading).span_box(cell);
        let (y0, y1) = (floor_elev + FRAME_WALL, floor_elev + HATCH_SPAN_HEIGHT - FRAME_WALL);
        let leaf_len = (HATCH_HALF_WIDTH - FRAME_WALL) * 2.0;
        let (su0, su1, sv0, sv1) = match self.heading {
            WedgeHeading::East => (fu1, fu1 + leaf_len, fv0 + FRAME_WALL, fv0 + FRAME_WALL + 0.07),
            WedgeHeading::West => (fu0 - leaf_len, fu0, fv1 - FRAME_WALL - 0.07, fv1 - FRAME_WALL),
            WedgeHeading::North => (fu0 + FRAME_WALL, fu0 + FRAME_WALL + 0.07, fv1, fv1 + leaf_len),
            WedgeHeading::South => (fu1 - FRAME_WALL - 0.07, fu1 - FRAME_WALL, fv0 - leaf_len, fv0),
        };
        BlockMedium::emit_box(su0, su1, sv0, sv1, y0, y1, frame, GUNMETAL, CHARCOAL, true, target);
        BlockMedium::emit_box(su0, su1, sv0, sv1, y1 - 0.08, y1, frame, LADDER_AMBER, LADDER_AMBER, false, target);
    }
}

/// Human-sized (`0.88 m × 1.50 m`) MCRN cockpit pressure hatch composing `HatchFrame` with sealed or swung leaf (`2` fields).
pub struct CockpitHatchMesh {
    heading: WedgeHeading,
    opened: bool,
}

impl CockpitHatchMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading, opened: bool) -> Self {
        Self { heading, opened }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let hatch_frame = HatchFrame::new(self.heading);
        if self.opened {
            SwungHatchLeaf::new(hatch_frame, self.heading).emit_hatch(cell, floor_elev, frame, target);
        } else {
            SealedHatchLeaf::new(hatch_frame, self.heading).emit_hatch(cell, floor_elev, frame, target);
        }
    }
}

/// Polymorphic telescoping boarding-ladder geometry contract composed via decorators.
pub trait LadderAssembly {
    fn emit_ladder(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

struct LadderCassette {
    heading: WedgeHeading,
    led_color: Vec3,
}

impl LadderCassette {
    const fn new(heading: WedgeHeading, led_color: Vec3) -> Self { Self { heading, led_color } }
}

impl LadderAssembly for LadderCassette {
    fn emit_ladder(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1), top) = (cell.u_bounds(), cell.v_bounds(), floor_elev + GridCell::SPAN);
        let (cu0, cu1, cv0, cv1) = match self.heading {
            WedgeHeading::East => (u0, u0 + 0.12, v0 + 0.04, v1 - 0.04),
            WedgeHeading::West => (u1 - 0.12, u1, v0 + 0.04, v1 - 0.04),
            WedgeHeading::North => (u0 + 0.04, u1 - 0.04, v0, v0 + 0.12),
            WedgeHeading::South => (u0 + 0.04, u1 - 0.04, v1 - 0.12, v1),
        };
        BlockMedium::emit_box(cu0, cu1, cv0, cv1, floor_elev + 0.04, top - 0.02, frame, CHARCOAL, GUNMETAL, true, target);
        BlockMedium::emit_box(
            (cu0 + cu1) * 0.5 - 0.03, (cu0 + cu1) * 0.5 + 0.03,
            (cv0 + cv1) * 0.5 - 0.03, (cv0 + cv1) * 0.5 + 0.03,
            top - 0.02, top + 0.01, frame, self.led_color, self.led_color, false, target,
        );
    }
}

struct ExtendedRungs<L> {
    inner: L,
    heading: WedgeHeading,
}

impl<L: LadderAssembly> ExtendedRungs<L> {
    const fn new(inner: L, heading: WedgeHeading) -> Self { Self { inner, heading } }
}

impl<L: LadderAssembly> LadderAssembly for ExtendedRungs<L> {
    fn emit_ladder(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_ladder(cell, floor_elev, frame, target);
        let ((u0, u1), (v0, v1), top) = (cell.u_bounds(), cell.v_bounds(), floor_elev + GridCell::SPAN);
        let bottom = floor_elev - LADDER_DEPLOY_DEPTH;
        let (uc, vc) = cell.center();
        let (ru_a, rv_a, ru_b, rv_b) = match self.heading {
            WedgeHeading::East => (u0 + 0.14, vc - 0.16, u0 + 0.14, vc + 0.16),
            WedgeHeading::West => (u1 - 0.14, vc - 0.16, u1 - 0.14, vc + 0.16),
            WedgeHeading::North => (uc - 0.16, v0 + 0.14, uc + 0.16, v0 + 0.14),
            WedgeHeading::South => (uc - 0.16, v1 - 0.14, uc + 0.16, v1 - 0.14),
        };
        for (ru, rv) in [(ru_a, rv_a), (ru_b, rv_b)] {
            BlockMedium::emit_box(ru - 0.022, ru + 0.022, rv - 0.022, rv + 0.022, bottom, top - 0.04, frame, RAIL_STEEL, RAIL_STEEL, true, target);
        }
        for i in 0..8 {
            let y = bottom + 0.16 + (i as f32) * 0.28;
            BlockMedium::emit_box(
                ru_a.min(ru_b) - 0.018, ru_a.max(ru_b) + 0.018,
                rv_a.min(rv_b) - 0.018, rv_a.max(rv_b) + 0.018,
                y, y + 0.032, frame, MCRN_ORANGE, MCRN_ORANGE, true, target,
            );
        }
    }
}

/// Telescoping MCRN boarding ladder composing `LadderCassette` with `ExtendedRungs` decorator (`2` fields).
pub struct BoardingLadderMesh {
    heading: WedgeHeading,
    deployed: bool,
}

impl BoardingLadderMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading, deployed: bool) -> Self {
        Self { heading, deployed }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        if self.deployed {
            ExtendedRungs::new(LadderCassette::new(self.heading, HATCH_EMERALD), self.heading)
                .emit_ladder(cell, floor_elev, frame, target);
        } else {
            LadderCassette::new(self.heading, LADDER_AMBER).emit_ladder(cell, floor_elev, frame, target);
        }
    }
}
