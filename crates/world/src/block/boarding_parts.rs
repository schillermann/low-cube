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
const HATCH_SPAN_HEIGHT: f32 = 2.45;
const HATCH_HALF_WIDTH: f32 = 0.75;
const FRAME_WALL: f32 = 0.08;

/// Polymorphic upright walk-through (`1.50 m × 2.45 m`) pressure hatch geometry contract composed via decorators.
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

struct PlugPocketLeaf<H> {
    inner: H,
    heading: WedgeHeading,
    progress: f32,
}

impl<H: HatchAssembly> PlugPocketLeaf<H> {
    const fn new(inner: H, heading: WedgeHeading, progress: f32) -> Self {
        Self { inner, heading, progress }
    }

    /// Expanse 2-phase plug-pocket kinematics: Phase 1 (0..0.35) retracts inward; Phase 2 (0.35..1.0) slides sideways.
    fn offsets(&self) -> (f32, f32) {
        let p = self.progress.clamp(0.0, 1.0);
        let retract_t = smoothstep((p / 0.35).clamp(0.0, 1.0));
        let slide_t = smoothstep(((p - 0.35) / 0.65).clamp(0.0, 1.0));
        (retract_t * 0.14, slide_t * 1.38)
    }
}

impl<H: HatchAssembly> HatchAssembly for PlugPocketLeaf<H> {
    fn emit_hatch(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(cell, floor_elev, frame, target);
        let (fu0, fu1, fv0, fv1) = HatchFrame::new(self.heading).span_box(cell);
        let (y0, y1) = (floor_elev + FRAME_WALL, floor_elev + HATCH_SPAN_HEIGHT - FRAME_WALL);
        let (inward, slide) = self.offsets();
        let (du0, du1, dv0, dv1) = match self.heading {
            WedgeHeading::East => (
                fu1 - 0.06 - inward, fu1 + 0.025 - inward,
                fv0 + FRAME_WALL + slide, fv1 - FRAME_WALL + slide,
            ),
            WedgeHeading::West => (
                fu0 - 0.025 + inward, fu0 + 0.06 + inward,
                fv0 + FRAME_WALL - slide, fv1 - FRAME_WALL - slide,
            ),
            WedgeHeading::North => (
                fu0 + FRAME_WALL + slide, fu1 - FRAME_WALL + slide,
                fv1 - 0.06 - inward, fv1 + 0.025 - inward,
            ),
            WedgeHeading::South => (
                fu0 + FRAME_WALL - slide, fu1 - FRAME_WALL - slide,
                fv0 - 0.025 + inward, fv0 + 0.06 + inward,
            ),
        };
        BlockMedium::emit_box(du0, du1, dv0, dv1, y0, y1, frame, GUNMETAL, CHARCOAL, true, target);
        let mid_y = (y0 + y1) * 0.5;
        let stripe = if self.progress > 0.02 { LADDER_AMBER } else { MCRN_ORANGE };
        BlockMedium::emit_box(du0, du1, dv0, dv1, mid_y - 0.04, mid_y + 0.04, frame, stripe, stripe, false, target);
    }
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Upright walk-through (`1.50 m × 2.45 m`) Expanse-style MCRN plug-pocket pressure hatch (`2` fields).
pub struct CockpitHatchMesh {
    heading: WedgeHeading,
    progress: f32,
}

impl CockpitHatchMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_progress(heading: WedgeHeading, progress: f32) -> Self {
        Self { heading, progress }
    }

    /// Maps a `MoldArchetype` code (`0` = sealed, `2..=8` = 2-phase Expanse plug-pocket stages, `1` = open) to `[0, 1]`.
    pub fn progress_from_code(code: u8) -> f32 {
        match code {
            0 => 0.0,
            1 | 8 => 1.0,
            2..=7 => (code - 1) as f32 / 7.0,
            _ => if code % 2 == 1 { 1.0 } else { 0.0 },
        }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let hatch_frame = HatchFrame::new(self.heading);
        if self.progress <= 0.001 {
            SealedHatchLeaf::new(hatch_frame, self.heading).emit_hatch(cell, floor_elev, frame, target);
        } else {
            PlugPocketLeaf::new(hatch_frame, self.heading, self.progress).emit_hatch(cell, floor_elev, frame, target);
        }
    }
}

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
        // Flush mounting brackets tying rails to the supporting hull block
        for y in [floor_elev + 0.08, top - 0.11] {
            BlockMedium::emit_box(bu0, bu1, bv0, bv1, y, y + 0.03, frame, CHARCOAL, GUNMETAL, true, target);
        }
        // Continuous 0.50 m vertical side rails connecting seamlessly when stacked per block
        for (ru, rv) in [(ru_a, rv_a), (ru_b, rv_b)] {
            BlockMedium::emit_box(ru - 0.022, ru + 0.022, rv - 0.022, rv + 0.022, floor_elev, top, frame, RAIL_STEEL, RAIL_STEEL, true, target);
        }
        // Two evenly spaced MCRN-orange non-slip rungs per 0.50 m block (0.25 m pitch)
        for y in [floor_elev + 0.11, floor_elev + 0.36] {
            BlockMedium::emit_box(
                ru_a.min(ru_b) - 0.018, ru_a.max(ru_b) + 0.018,
                rv_a.min(rv_b) - 0.018, rv_a.max(rv_b) + 0.018,
                y, y + 0.032, frame, MCRN_ORANGE, MCRN_ORANGE, true, target,
            );
        }
    }
}
