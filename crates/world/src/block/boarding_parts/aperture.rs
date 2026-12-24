use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::airlock_panel::{JambFixture, JambMount};
use super::super::cell::GridCell;
use super::super::timber_grain::BlockMedium;
use super::super::wedge::WedgeHeading;
use super::{
    CHARCOAL, FRAME_DEPTH, FRAME_JAMB, FRAME_RECESS, FRAME_WALL, GUNMETAL, HATCH_EMERALD,
    HATCH_HALF_WIDTH, HATCH_SPAN_HEIGHT, MCRN_ORANGE, RAIL_STEEL,
};

const COLLAR_LIP: f32 = 0.04;
const COLLAR_CHEEK: f32 = 0.006;
const LEAF_INSET: f32 = 0.01;
const LEAF_THICKNESS: f32 = 0.085;

/// Encapsulated recessed `1.50 m × 2.45 m` bulkhead doorway geometry framing a `1.00 m` clear passage (`4` fields).
#[derive(Clone, Copy, Debug)]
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

    /// Secondary constructor framing a `1.50 m × 2.45 m` bulkhead aperture recessed inward from `cell`'s outer face.
    pub fn around(cell: GridCell, floor_elev: f32, heading: WedgeHeading) -> Self {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let (uc, vc) = cell.center();
        let near = FRAME_RECESS;
        let far = FRAME_RECESS + FRAME_DEPTH;
        let (u_span, v_span) = match heading {
            WedgeHeading::East => ((u1 - far, u1 - near), (vc - HATCH_HALF_WIDTH, vc + HATCH_HALF_WIDTH)),
            WedgeHeading::West => ((u0 + near, u0 + far), (vc - HATCH_HALF_WIDTH, vc + HATCH_HALF_WIDTH)),
            WedgeHeading::North => ((uc - HATCH_HALF_WIDTH, uc + HATCH_HALF_WIDTH), (v1 - far, v1 - near)),
            WedgeHeading::South => ((uc - HATCH_HALF_WIDTH, uc + HATCH_HALF_WIDTH), (v0 + near, v0 + far)),
        };
        Self::new(u_span, v_span, (floor_elev, floor_elev + HATCH_SPAN_HEIGHT), heading)
    }

    /// Tell-Don't-Ask fixture mounting onto both exterior and interior faces of the widened latch & pocket jambs.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::block) fn mount_jamb_fixtures(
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

    /// Resolves the discrete layer top when a sight ray at `(u, v, elev)` hits the recessed bay, jambs, or closed leaf.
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
        if depth < d0 - FRAME_RECESS || depth > d1 + FRAME_RECESS || lat < lat0 - 0.02 || lat > lat1 + 0.02 {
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

    /// Evaluates continuous solidity across the `1.50 m × 2.45 m` frame while clearing the full `1.00 m` open doorway.
    pub(crate) fn solid_at(&self, anchor: (i32, i32), cell: (i32, i32), u: f32, v: f32, elev: f32, open: bool) -> bool {
        if !self.covers_cell(anchor, cell, elev) {
            return false;
        }
        if !open {
            return true;
        }
        let (bot, top) = self.y_span;
        let (lat, lat0, lat1) = if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            (u, self.u_span.0, self.u_span.1)
        } else {
            (v, self.v_span.0, self.v_span.1)
        };
        let clear = lat > lat0 + FRAME_JAMB
            && lat < lat1 - FRAME_JAMB
            && elev >= bot
            && elev < top - FRAME_WALL;
        !clear
    }

    /// Returns whether `(u, v, elev)` lies inside the exterior approach corridor of an open airlock doorway.
    pub(crate) fn in_approach_corridor(&self, u: f32, v: f32, elev: f32, open: bool) -> bool {
        if !open {
            return false;
        }
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        if elev < bot - 0.45 || elev > top + 0.45 {
            return false;
        }
        match self.heading {
            WedgeHeading::South => u >= fu0 - 0.5 && u <= fu1 + 0.5 && v >= fv0 - 2.6 && v <= fv1 + 0.45,
            WedgeHeading::North => u >= fu0 - 0.5 && u <= fu1 + 0.5 && v >= fv0 - 0.45 && v <= fv1 + 2.6,
            WedgeHeading::West => v >= fv0 - 0.5 && v <= fv1 + 0.5 && u >= fu0 - 2.6 && u <= fu1 + 0.45,
            WedgeHeading::East => v >= fv0 - 0.5 && v <= fv1 + 0.5 && u >= fu0 - 0.45 && u <= fu1 + 2.6,
        }
    }

    /// Returns whether discrete `(cell, elev)` hits ONLY the interactive control-panel jamb beside the door.
    pub(crate) fn panel_cell(&self, anchor: (i32, i32), cell: (i32, i32), elev: f32) -> bool {
        let (bot, top) = self.y_span;
        if elev < bot - 0.05 || elev > top + 0.05 {
            return false;
        }
        let expected = match self.heading {
            WedgeHeading::North => (anchor.0 - 1, anchor.1),
            WedgeHeading::South => (anchor.0 + 1, anchor.1),
            WedgeHeading::East => (anchor.0, anchor.1 - 1),
            WedgeHeading::West => (anchor.0, anchor.1 + 1),
        };
        cell == expected
    }

    pub(super) fn emit_frame(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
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

    pub(super) fn emit_recess_collar(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        let (ru0, ru1, rv0, rv1) = match self.heading {
            WedgeHeading::East => (fu1, fu1 + FRAME_RECESS, fv0, fv1),
            WedgeHeading::West => (fu0 - FRAME_RECESS, fu0, fv0, fv1),
            WedgeHeading::North => (fu0, fu1, fv1, fv1 + FRAME_RECESS),
            WedgeHeading::South => (fu0, fu1, fv0 - FRAME_RECESS, fv0),
        };
        BlockMedium::emit_box(ru0, ru1, rv0, rv1, bot, bot + COLLAR_LIP, frame, GUNMETAL, CHARCOAL, true, target);
        BlockMedium::emit_box(ru0, ru1, rv0, rv1, top - COLLAR_LIP, top, frame, GUNMETAL, CHARCOAL, true, target);
        if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            BlockMedium::emit_box(ru0, ru0 + COLLAR_CHEEK, rv0, rv1, bot + COLLAR_LIP, top - COLLAR_LIP, frame, GUNMETAL, CHARCOAL, true, target);
            BlockMedium::emit_box(ru1 - COLLAR_CHEEK, ru1, rv0, rv1, bot + COLLAR_LIP, top - COLLAR_LIP, frame, GUNMETAL, CHARCOAL, true, target);
        } else {
            BlockMedium::emit_box(ru0, ru1, rv0, rv0 + COLLAR_CHEEK, bot + COLLAR_LIP, top - COLLAR_LIP, frame, GUNMETAL, CHARCOAL, true, target);
            BlockMedium::emit_box(ru0, ru1, rv1 - COLLAR_CHEEK, rv1, bot + COLLAR_LIP, top - COLLAR_LIP, frame, GUNMETAL, CHARCOAL, true, target);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_recessed_panel(
        &self, inward: f32, slide: f32, drop: f32, stripe: Vec3, frame: &SurfaceFrame, target: &mut dyn MeshTarget,
    ) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        let (y_floor, y_top) = (bot + FRAME_WALL, top - FRAME_WALL);
        let visible_top = y_top - drop;
        if visible_top <= y_floor + 0.004 {
            return;
        }
        let outer = LEAF_INSET + inward;
        let inner = outer + LEAF_THICKNESS;
        let (du0, du1, dv0, dv1) = match self.heading {
            WedgeHeading::East => (fu1 - inner, fu1 - outer, fv0 + FRAME_JAMB + slide, fv1 - FRAME_JAMB + slide),
            WedgeHeading::West => (fu0 + outer, fu0 + inner, fv0 + FRAME_JAMB - slide, fv1 - FRAME_JAMB - slide),
            WedgeHeading::North => (fu0 + FRAME_JAMB + slide, fu1 - FRAME_JAMB + slide, fv1 - inner, fv1 - outer),
            WedgeHeading::South => (fu0 + FRAME_JAMB - slide, fu1 - FRAME_JAMB - slide, fv0 + outer, fv0 + inner),
        };
        BlockMedium::emit_box(du0, du1, dv0, dv1, y_floor, visible_top, frame, GUNMETAL, CHARCOAL, true, target);
        let mid_y = (y_floor + y_top) * 0.5 - drop;
        let (sy0, sy1) = ((mid_y - 0.04).max(y_floor), (mid_y + 0.04).min(visible_top));
        if sy1 > sy0 + 0.002 {
            BlockMedium::emit_box(du0, du1, dv0, dv1, sy0, sy1, frame, stripe, stripe, false, target);
        }
    }

    pub(super) fn emit_seal_led(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (_, top)) = (self.u_span, self.v_span, self.y_span);
        let y1 = top - FRAME_WALL;
        let (near, far) = (FRAME_JAMB + 0.06, FRAME_JAMB + 0.16);
        let led_inset = LEAF_INSET - 0.002;
        let (lu0, lu1, lv0, lv1, led_n) = match self.heading {
            WedgeHeading::East => (fu1 - led_inset, fu1 - led_inset, fv1 - far, fv1 - near, frame.tangent()),
            WedgeHeading::West => (fu0 + led_inset, fu0 + led_inset, fv0 + near, fv0 + far, -frame.tangent()),
            WedgeHeading::North => (fu0 + near, fu0 + far, fv1 - led_inset, fv1 - led_inset, frame.bitangent()),
            WedgeHeading::South => (fu1 - far, fu1 - near, fv0 + led_inset, fv0 + led_inset, -frame.bitangent()),
        };
        let (p0, p1, p2, p3) = (
            frame.point_at(lu0, lv0, y1 - 0.14),
            frame.point_at(lu1, lv1, y1 - 0.14),
            frame.point_at(lu1, lv1, y1 - 0.06),
            frame.point_at(lu0, lv0, y1 - 0.06),
        );
        target.push_quad(Quad::glowing(p0, p1, p2, p3, led_n, HATCH_EMERALD, 0.90));
    }

    pub(super) fn emit_floor_pocket_slot(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        let (outer, inner) = (LEAF_INSET + 0.12, LEAF_INSET + 0.14 + LEAF_THICKNESS + 0.02);
        let (su0, su1, sv0, sv1) = match self.heading {
            WedgeHeading::East => (fu1 - inner, fu1 - outer, fv0 + FRAME_JAMB - 0.02, fv1 - FRAME_JAMB + 0.02),
            WedgeHeading::West => (fu0 + outer, fu0 + inner, fv0 + FRAME_JAMB - 0.02, fv1 - FRAME_JAMB + 0.02),
            WedgeHeading::North => (fu0 + FRAME_JAMB - 0.02, fu1 - FRAME_JAMB + 0.02, fv1 - inner, fv1 - outer),
            WedgeHeading::South => (fu0 + FRAME_JAMB - 0.02, fu1 - FRAME_JAMB + 0.02, fv0 + outer, fv0 + inner),
        };
        BlockMedium::emit_box(su0, su1, sv0, sv1, bot, bot + FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
        let (y0, y1) = (bot + FRAME_WALL, top - FRAME_WALL);
        let rail = 0.018;
        if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            BlockMedium::emit_box(su0, su0 + rail, sv0, sv1, y0, y1, frame, RAIL_STEEL, GUNMETAL, false, target);
            BlockMedium::emit_box(su1 - rail, su1, sv0, sv1, y0, y1, frame, RAIL_STEEL, GUNMETAL, false, target);
        } else {
            BlockMedium::emit_box(su0, su1, sv0, sv0 + rail, y0, y1, frame, RAIL_STEEL, GUNMETAL, false, target);
            BlockMedium::emit_box(su0, su1, sv1 - rail, sv1, y0, y1, frame, RAIL_STEEL, GUNMETAL, false, target);
        }
    }
}
