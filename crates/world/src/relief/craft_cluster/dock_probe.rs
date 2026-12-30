use crate::block::{GridCell, WedgeHeading};
use crate::brick_arena::{BrickCell, BrickStructure};

const BLOCK_STEP: f32 = GridCell::SPAN;
const DOCK_LINTEL_OFFSET: f32 = 5.0 * BLOCK_STEP;

/// Spatial boom-clearance and door-lintel docking probe over a mounted craft structure (`1` field).
pub(super) struct DockProbe<'a> {
    grid: &'a BrickStructure,
}

impl<'a> DockProbe<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(grid: &'a BrickStructure) -> Self {
        Self { grid }
    }

    const fn heading_step(heading: WedgeHeading) -> (i32, i32) {
        match heading {
            WedgeHeading::East => (1, 0),
            WedgeHeading::West => (-1, 0),
            WedgeHeading::North => (0, 1),
            WedgeHeading::South => (0, -1),
        }
    }

    fn dockable(&self) -> bool {
        let mut found = false;
        self.grid.bricks().inner().visit_occupied_cells(|_, cell| {
            if let BrickCell::RawAtom(a) = cell {
                if a.medium().boarding_access() {
                    found = true;
                }
            }
        });
        found
    }

    pub(super) fn collar_facing(&self, needed_facing: (i32, i32)) -> Option<(i32, i32, f32)> {
        let datum = self.grid.datum();
        let mut found = None;
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            if let BrickCell::RawAtom(a) = cell {
                if a.medium().boarding_access() && Self::heading_step(a.heading()) == needed_facing {
                    let (cu, cv) = coord.planar();
                    let dock_z = coord.floor_elev(datum) + DOCK_LINTEL_OFFSET;
                    if found.is_none() {
                        found = Some((cu, cv, dock_z));
                    }
                }
            }
        });
        found
    }

    pub(super) fn min_craft_step(&self, mast_u: i32, mast_v: i32, step: (i32, i32)) -> Option<i32> {
        let mut min_s: Option<i32> = None;
        self.grid.bricks().inner().visit_occupied_cells(|coord, _| {
            let (cu, cv) = coord.planar();
            let s = (cu - mast_u) * step.0 + (cv - mast_v) * step.1;
            min_s = Some(min_s.map_or(s, |cur| cur.min(s)));
        });
        min_s
    }

    pub(super) fn contact_step_at(&self, mast_u: i32, mast_v: i32, step: (i32, i32), target_z: f32) -> Option<i32> {
        if self.dockable() {
            return self
                .docking_posture(mast_u, mast_v, step, (target_z - 0.30, target_z + 0.30))
                .map(|(_, s)| s);
        }
        self.raw_contact_step(mast_u, mast_v, step, target_z)
    }

    fn raw_contact_step(&self, mast_u: i32, mast_v: i32, step: (i32, i32), target_z: f32) -> Option<i32> {
        let datum = self.grid.datum();
        let mut nearest: Option<i32> = None;
        self.grid.bricks().inner().visit_occupied_cells(|coord, _| {
            if (coord.floor_elev(datum) - target_z).abs() > 0.30 {
                return;
            }
            let (cu, cv) = coord.planar();
            let (du, dv) = (cu - mast_u, cv - mast_v);
            if du * step.1 != dv * step.0 {
                return;
            }
            let s = du * step.0 + dv * step.1;
            if s >= 1 {
                nearest = Some(nearest.map_or(s, |best| best.min(s)));
            }
        });
        nearest
    }

    pub(super) fn docking_posture(
        &self,
        mast_u: i32,
        mast_v: i32,
        step: (i32, i32),
        z_bounds: (f32, f32),
    ) -> Option<(f32, i32)> {
        let datum = self.grid.datum();
        let needed_facing = (-step.0, -step.1);
        let mut best: Option<(f32, i32)> = None;
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            let BrickCell::RawAtom(a) = cell else { return };
            if !a.medium().boarding_access() || Self::heading_step(a.heading()) != needed_facing {
                return;
            }
            let (cu, cv) = coord.planar();
            let (du, dv) = (cu - mast_u, cv - mast_v);
            if du * step.1 != dv * step.0 {
                return;
            }
            let s = du * step.0 + dv * step.1;
            if s < 1 {
                return;
            }
            let dock_z = coord.floor_elev(datum) + DOCK_LINTEL_OFFSET;
            if dock_z < z_bounds.0 - 1e-4 || dock_z > z_bounds.1 + 1e-4 {
                return;
            }
            if best.is_none_or(|(_, best_s)| s < best_s) {
                best = Some((dock_z, s));
            }
        });
        best
    }
}
