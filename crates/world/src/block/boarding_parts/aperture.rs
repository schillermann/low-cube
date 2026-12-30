use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::airlock_panel::{JambFixture, JambMount};
use super::super::cell::GridCell;
use super::super::wedge::WedgeHeading;
use super::aperture_mesh::ApertureSculpture;
use super::{
    FRAME_DEPTH, FRAME_JAMB, FRAME_RECESS, HATCH_FRAME_HEIGHT, HATCH_HALF_WIDTH, HATCH_SPAN_HEIGHT,
};

/// Encapsulated recessed `1.50 m × 2.95 m` bulkhead doorway + docking-header geometry framing a `1.00 m` clear passage (`4` fields).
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

    /// Secondary constructor framing a `1.50 m × 2.95 m` bulkhead aperture + 1-block docking header recessed inward from `cell`'s outer face.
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
        Self::new(u_span, v_span, (floor_elev, floor_elev + HATCH_FRAME_HEIGHT), heading)
    }

    const fn door_top(&self) -> f32 {
        self.y_span.0 + HATCH_SPAN_HEIGHT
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
        if open && lat > lat0 + FRAME_JAMB + 0.02 && lat < lat1 - FRAME_JAMB - 0.02 && elev < self.door_top() - 0.02 {
            return None;
        }
        let layer_idx = ((elev - bot - 0.02).max(0.0) / GridCell::SPAN).floor();
        Some(bot + (layer_idx + 1.0) * GridCell::SPAN)
    }

    /// Returns whether discrete `(cell, elev)` belongs to this airlock's `1.50 m × 2.95 m` frame + docking-header footprint.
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

    /// Evaluates continuous solidity across the `1.50 m × 2.95 m` frame while clearing the full `1.00 m × 2.29 m` open doorway.
    pub(crate) fn solid_at(&self, anchor: (i32, i32), cell: (i32, i32), u: f32, v: f32, elev: f32, open: bool) -> bool {
        if !self.covers_cell(anchor, cell, elev) {
            return false;
        }
        if !open {
            return true;
        }
        let bot = self.y_span.0;
        let door_top = self.door_top();
        let (lat, lat0, lat1) = if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            (u, self.u_span.0, self.u_span.1)
        } else {
            (v, self.v_span.0, self.v_span.1)
        };
        let clear = lat > lat0 + FRAME_JAMB + 1e-3
            && lat < lat1 - FRAME_JAMB - 1e-3
            && elev >= bot
            && elev < door_top;
        !clear
    }

    /// Visits exact ship-local solid AABBs (`min, max`) for a sealed leaf or the 3 open-doorway frame bars + docking lintel.
    pub(crate) fn visit_solid_boxes(
        &self,
        anchor: (i32, i32),
        passable: bool,
        visit: &mut impl FnMut(Vec3, Vec3),
    ) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        let door_top = self.door_top();
        let half = GridCell::SPAN * 0.5;
        let ns = matches!(self.heading, WedgeHeading::North | WedgeHeading::South);
        let (d0, d1) = if ns {
            let v0 = (anchor.1 as f32) * GridCell::SPAN - half;
            (v0, v0 + GridCell::SPAN)
        } else {
            let u0 = (anchor.0 as f32) * GridCell::SPAN - half;
            (u0, u0 + GridCell::SPAN)
        };
        let (l0, l1) = if ns { (fu0 - half, fu1 - half) } else { (fv0 - half, fv1 - half) };
        let mut emit = |a0: f32, a1: f32, y0: f32, y1: f32| {
            if ns {
                visit(Vec3::new(a0, y0, d0), Vec3::new(a1, y1, d1));
            } else {
                visit(Vec3::new(d0, y0, a0), Vec3::new(d1, y1, a1));
            }
        };
        if !passable {
            emit(l0, l1, bot, top);
        } else {
            emit(l0, l0 + FRAME_JAMB, bot, top);
            emit(l1 - FRAME_JAMB, l1, bot, top);
            emit(l0 + FRAME_JAMB, l1 - FRAME_JAMB, door_top, top);
        }
    }

    /// Returns whether `(u, v, elev)` lies inside the exterior approach zone of an opening or open airlock doorway.
    pub(crate) fn in_approach_corridor(&self, u: f32, v: f32, elev: f32, open: bool) -> bool {
        if !open {
            return false;
        }
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        if elev < bot - 1.0 || elev > top + 1.0 {
            return false;
        }
        match self.heading {
            WedgeHeading::South => u >= fu0 - 1.2 && u <= fu1 + 1.2 && v >= fv0 - 3.8 && v <= fv1 + 0.55,
            WedgeHeading::North => u >= fu0 - 1.2 && u <= fu1 + 1.2 && v >= fv0 - 0.55 && v <= fv1 + 3.8,
            WedgeHeading::West => v >= fv0 - 1.2 && v <= fv1 + 1.2 && u >= fu0 - 3.8 && u <= fu1 + 0.55,
            WedgeHeading::East => v >= fv0 - 1.2 && v <= fv1 + 1.2 && u >= fu0 - 0.55 && u <= fu1 + 3.8,
        }
    }

    /// Returns whether discrete `(cell, elev)` hits ONLY the interactive control-panel jamb beside the door.
    pub(crate) fn panel_cell(&self, anchor: (i32, i32), cell: (i32, i32), elev: f32) -> bool {
        let (bot, door_top) = (self.y_span.0, self.door_top());
        if elev < bot - 0.05 || elev > door_top + 0.05 {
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

    pub(super) const fn sculpture(&self) -> ApertureSculpture {
        ApertureSculpture::new(self.u_span, self.v_span, self.y_span, self.heading)
    }
}
