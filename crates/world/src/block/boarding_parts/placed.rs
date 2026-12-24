use glam::Vec3;
use crate::brick_arena::RawAtom;
use super::super::cell::GridCell;
use super::{HatchAperture, HatchPose};

/// Single-source-of-truth placed bulkhead hatch binding anchor cell, aperture geometry, and actuation pose (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlacedHatch {
    anchor: (i32, i32),
    aperture: HatchAperture,
    pose: HatchPose,
}

impl PlacedHatch {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(anchor: (i32, i32), aperture: HatchAperture, pose: HatchPose) -> Self {
        Self { anchor, aperture, pose }
    }

    /// Secondary constructor resolving a `PlacedHatch` from a voxel atom at `(anchor, floor_elev)`.
    pub(crate) fn from_atom(anchor: (i32, i32), floor_elev: f32, atom: RawAtom) -> Option<Self> {
        if !atom.medium().boarding_access() {
            return None;
        }
        let aperture = HatchAperture::around(GridCell::new(anchor.0, anchor.1), floor_elev, atom.heading());
        let pose = HatchPose::from_code(atom.stamp()[0]);
        Some(Self::new(anchor, aperture, pose))
    }

    pub(crate) fn ray_layer_top(self, u: f32, v: f32, elev: f32) -> Option<f32> {
        self.aperture.ray_layer_top(u, v, elev, self.pose.passable())
    }

    pub(crate) fn covers_cell(self, cell: (i32, i32), elev: f32) -> bool {
        self.aperture.covers_cell(self.anchor, cell, elev)
    }

    pub(crate) fn solid_at(self, cell: (i32, i32), u: f32, v: f32, elev: f32) -> bool {
        self.aperture.solid_at(self.anchor, cell, u, v, elev, self.pose.passable())
    }

    pub(crate) fn in_approach_corridor(self, u: f32, v: f32, elev: f32) -> bool {
        self.aperture.in_approach_corridor(u, v, elev, self.pose.unsealed())
    }

    pub(crate) fn panel_cell(self, cell: (i32, i32), elev: f32) -> bool {
        self.aperture.panel_cell(self.anchor, cell, elev)
    }

    /// Visits exact ship-local solid AABBs (`min, max`) for the sealed door or the 3 open-doorway frame bars.
    pub(crate) fn visit_solid_boxes(self, visit: &mut impl FnMut(Vec3, Vec3)) {
        self.aperture.visit_solid_boxes(self.anchor, self.pose.passable(), visit);
    }
}
