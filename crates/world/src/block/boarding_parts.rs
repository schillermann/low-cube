use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::airlock_panel::{JambFixture, JambMount, JambPanels};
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
const FRAME_JAMB: f32 = 0.25;
const LEAF_SLIDE_SPAN: f32 = 1.04;

/// Encapsulated `1.50 m × 2.45 m` bulkhead doorway geometry framing a `1.00 m` (2-block) clear passage (`4` fields).
pub struct HatchAperture {
    u_span: (f32, f32),
    v_span: (f32, f32),
    y_span: (f32, f32),
    heading: WedgeHeading,
}

impl HatchAperture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(u_span: (f32, f32), v_span: (f32, f32), y_span: (f32, f32), heading: WedgeHeading) -> Self {
        Self { u_span, v_span, y_span, heading }
    }

    /// Secondary constructor framing a `1.50 m × 2.45 m` bulkhead aperture centered on `cell`.
    pub fn around(cell: GridCell, floor_elev: f32, heading: WedgeHeading) -> Self {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let (uc, vc) = cell.center();
        let (u_span, v_span) = match heading {
            WedgeHeading::East => ((u1 - 0.12, u1), (vc - HATCH_HALF_WIDTH, vc + HATCH_HALF_WIDTH)),
            WedgeHeading::West => ((u0, u0 + 0.12), (vc - HATCH_HALF_WIDTH, vc + HATCH_HALF_WIDTH)),
            WedgeHeading::North => ((uc - HATCH_HALF_WIDTH, uc + HATCH_HALF_WIDTH), (v1 - 0.12, v1)),
            WedgeHeading::South => ((uc - HATCH_HALF_WIDTH, uc + HATCH_HALF_WIDTH), (v0, v0 + 0.12)),
        };
        Self::new(u_span, v_span, (floor_elev, floor_elev + HATCH_SPAN_HEIGHT), heading)
    }

    /// Tell-Don't-Ask fixture mounting onto both exterior and interior faces of the widened latch & pocket jambs.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn mount_jamb_fixtures(
        &self,
        exterior_latch: &dyn JambFixture,
        interior_latch: &dyn JambFixture,
        exterior_pocket: &dyn JambFixture,
        interior_pocket: &dyn JambFixture,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let floor = self.y_span.0;
        let (latch_ext, latch_int) = self.jamb_mounts(true);
        exterior_latch.emit_fixture(latch_ext, floor, frame, target);
        interior_latch.emit_fixture(latch_int, floor, frame, target);
        let (pocket_ext, pocket_int) = self.jamb_mounts(false);
        exterior_pocket.emit_fixture(pocket_ext, floor, frame, target);
        interior_pocket.emit_fixture(pocket_int, floor, frame, target);
    }

    fn jamb_mounts(&self, latch: bool) -> (JambMount, JambMount) {
        let ((fu0, fu1), (fv0, fv1)) = (self.u_span, self.v_span);
        let half = FRAME_JAMB * 0.5;
        match self.heading {
            WedgeHeading::North => {
                let lat = if latch { fu0 + half } else { fu1 - half };
                (JambMount::new(true, lat, fv1, 1.0), JambMount::new(true, lat, fv0, -1.0))
            }
            WedgeHeading::South => {
                let lat = if latch { fu1 - half } else { fu0 + half };
                (JambMount::new(true, lat, fv0, -1.0), JambMount::new(true, lat, fv1, 1.0))
            }
            WedgeHeading::East => {
                let lat = if latch { fv0 + half } else { fv1 - half };
                (JambMount::new(false, lat, fu1, 1.0), JambMount::new(false, lat, fu0, -1.0))
            }
            WedgeHeading::West => {
                let lat = if latch { fv1 - half } else { fv0 + half };
                (JambMount::new(false, lat, fu0, -1.0), JambMount::new(false, lat, fu1, 1.0))
            }
        }
    }

    /// Resolves the discrete layer top when a sight ray at `(u, v, elev)` hits the jamb panels or closed door leaf.
    pub(crate) fn ray_layer_top(&self, u: f32, v: f32, elev: f32, open: bool) -> Option<f32> {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        if elev < bot - 0.02 || elev > top + 0.02 {
            return None;
        }
        let (lat, lat0, lat1, depth, d0, d1) = if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            (u, fu0, fu1, v, fv0, fv1)
        } else {
            (v, fv0, fv1, u, fu0, fu1)
        };
        if depth < d0 - 0.06 || depth > d1 + 0.06 || lat < lat0 - 0.02 || lat > lat1 + 0.02 {
            return None;
        }
        if open && lat > lat0 + FRAME_JAMB + 0.02 && lat < lat1 - FRAME_JAMB - 0.02 && elev < top - FRAME_WALL - 0.02 {
            return None;
        }
        let layer_idx = ((elev - bot - 0.02).max(0.0) / GridCell::SPAN).floor();
        Some(bot + (layer_idx + 1.0) * GridCell::SPAN)
    }

    /// Returns whether discrete `(cell, elev)` belongs to this airlock's `1.50 m × 2.45 m` frame footprint.
    pub(crate) fn covers_cell(&self, anchor: (i32, i32), cell: (i32, i32), elev: f32) -> bool {
        let (bot, top) = self.y_span;
        if elev < bot - 0.05 || elev > top + 0.05 {
            return false;
        }
        if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            cell.1 == anchor.1 && (cell.0 - anchor.0).abs() <= 1
        } else {
            cell.0 == anchor.0 && (cell.1 - anchor.1).abs() <= 1
        }
    }

    fn emit_frame(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        BlockMedium::emit_box(fu0, fu1, fv0, fv1, bot, bot + FRAME_WALL, frame, CHARCOAL, MCRN_ORANGE, true, target);
        BlockMedium::emit_box(fu0, fu1, fv0, fv1, top - FRAME_WALL, top, frame, CHARCOAL, MCRN_ORANGE, true, target);
        if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            BlockMedium::emit_box(fu0, fu0 + FRAME_JAMB, fv0, fv1, bot + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
            BlockMedium::emit_box(fu1 - FRAME_JAMB, fu1, fv0, fv1, bot + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
        } else {
            BlockMedium::emit_box(fu0, fu1, fv0, fv0 + FRAME_JAMB, bot + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
            BlockMedium::emit_box(fu0, fu1, fv1 - FRAME_JAMB, fv1, bot + FRAME_WALL, top - FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
        }
    }

    fn emit_leaf(&self, inward: f32, slide: f32, stripe: Vec3, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        let (y0, y1) = (bot + FRAME_WALL, top - FRAME_WALL);
        let (du0, du1, dv0, dv1) = match self.heading {
            WedgeHeading::East => (fu1 - 0.06 - inward, fu1 + 0.025 - inward, fv0 + FRAME_JAMB + slide, fv1 - FRAME_JAMB + slide),
            WedgeHeading::West => (fu0 - 0.025 + inward, fu0 + 0.06 + inward, fv0 + FRAME_JAMB - slide, fv1 - FRAME_JAMB - slide),
            WedgeHeading::North => (fu0 + FRAME_JAMB + slide, fu1 - FRAME_JAMB + slide, fv1 - 0.06 - inward, fv1 + 0.025 - inward),
            WedgeHeading::South => (fu0 + FRAME_JAMB - slide, fu1 - FRAME_JAMB - slide, fv0 - 0.025 + inward, fv0 + 0.06 + inward),
        };
        BlockMedium::emit_box(du0, du1, dv0, dv1, y0, y1, frame, GUNMETAL, CHARCOAL, true, target);
        let mid_y = (y0 + y1) * 0.5;
        BlockMedium::emit_box(du0, du1, dv0, dv1, mid_y - 0.04, mid_y + 0.04, frame, stripe, stripe, false, target);
    }

    fn emit_seal_led(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (_, top)) = (self.u_span, self.v_span, self.y_span);
        let y1 = top - FRAME_WALL;
        let (near, far) = (FRAME_JAMB + 0.06, FRAME_JAMB + 0.16);
        let (lu0, lu1, lv0, lv1, led_n) = match self.heading {
            WedgeHeading::East => (fu1 + 0.028, fu1 + 0.028, fv1 - far, fv1 - near, frame.tangent()),
            WedgeHeading::West => (fu0 - 0.028, fu0 - 0.028, fv0 + near, fv0 + far, -frame.tangent()),
            WedgeHeading::North => (fu0 + near, fu0 + far, fv1 + 0.028, fv1 + 0.028, frame.bitangent()),
            WedgeHeading::South => (fu1 - far, fu1 - near, fv0 - 0.028, fv0 - 0.028, -frame.bitangent()),
        };
        let (p0, p1, p2, p3) = (
            frame.point_at(lu0, lv0, y1 - 0.14),
            frame.point_at(lu1, lv1, y1 - 0.14),
            frame.point_at(lu1, lv1, y1 - 0.06),
            frame.point_at(lu0, lv0, y1 - 0.06),
        );
        target.push_quad(Quad::glowing(p0, p1, p2, p3, led_n, HATCH_EMERALD, 0.90));
    }
}

/// Polymorphic upright walk-through (`1.00 m` 2-block opening in `1.50 m × 2.45 m` frame) pressure hatch contract.
pub trait HatchAssembly {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

struct HatchFrame;

impl HatchAssembly for HatchFrame {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        aperture.emit_frame(frame, target);
    }
}

struct SealedHatchLeaf<H> {
    inner: H,
}

impl<H: HatchAssembly> SealedHatchLeaf<H> {
    const fn new(inner: H) -> Self { Self { inner } }
}

impl<H: HatchAssembly> HatchAssembly for SealedHatchLeaf<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        aperture.emit_leaf(0.0, 0.0, MCRN_ORANGE, frame, target);
        aperture.emit_seal_led(frame, target);
    }
}

struct PlugPocketLeaf<H> {
    inner: H,
    progress: f32,
}

impl<H: HatchAssembly> PlugPocketLeaf<H> {
    const fn new(inner: H, progress: f32) -> Self { Self { inner, progress } }

    /// Expanse 2-phase plug-pocket kinematics: Phase 1 (0..0.35) retracts inward; Phase 2 (0.35..1.0) slides sideways.
    fn offsets(&self) -> (f32, f32) {
        let p = self.progress.clamp(0.0, 1.0);
        let retract_t = Self::ease((p / 0.35).clamp(0.0, 1.0));
        let slide_t = Self::ease(((p - 0.35) / 0.65).clamp(0.0, 1.0));
        (retract_t * 0.14, slide_t * LEAF_SLIDE_SPAN)
    }

    fn ease(t: f32) -> f32 {
        t * t * (3.0 - 2.0 * t)
    }
}

impl<H: HatchAssembly> HatchAssembly for PlugPocketLeaf<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        let (inward, slide) = self.offsets();
        let stripe = if self.progress > 0.02 { LADDER_AMBER } else { MCRN_ORANGE };
        aperture.emit_leaf(inward, slide, stripe, frame, target);
    }
}

/// Upright walk-through (`1.00 m` 2-block opening in `1.50 m × 2.45 m` frame) Expanse-style pressure hatch (`2` fields).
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
        let aperture = HatchAperture::around(cell, floor_elev, self.heading);
        let framed = JambPanels::new(HatchFrame, self.progress);
        if self.progress <= 0.001 {
            SealedHatchLeaf::new(framed).emit_hatch(&aperture, frame, target);
        } else {
            PlugPocketLeaf::new(framed, self.progress).emit_hatch(&aperture, frame, target);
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
