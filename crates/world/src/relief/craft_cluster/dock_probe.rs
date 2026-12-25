use crate::block::{GridCell, MoldArchetype};
use crate::brick_arena::{BrickCell, BrickStructure};

const BLOCK_STEP: f32 = GridCell::SPAN;

/// Spatial boom-clearance and flush hull-docking probe over a mounted craft structure (`1` field).
pub(super) struct DockProbe<'a> {
    grid: &'a BrickStructure,
}

impl<'a> DockProbe<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(grid: &'a BrickStructure) -> Self {
        Self { grid }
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
        self.contact_at(mast_u, mast_v, step, target_z).map(|(s, _)| s)
    }

    fn contact_at(&self, mast_u: i32, mast_v: i32, step: (i32, i32), target_z: f32) -> Option<(i32, bool)> {
        let datum = self.grid.datum();
        let mut nearest: Option<(i32, bool)> = None;
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            if (coord.floor_elev(datum) - target_z).abs() > 0.30 {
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
            let solid_wall = match cell {
                BrickCell::RawAtom(a) => !matches!(
                    MoldArchetype::from_code(a.stamp()[0]),
                    MoldArchetype::FinPlate
                        | MoldArchetype::FinWedge
                        | MoldArchetype::InvertedFinWedge
                        | MoldArchetype::RampWedge
                        | MoldArchetype::SteepLowerWedge
                        | MoldArchetype::SteepUpperWedge
                        | MoldArchetype::SteepCornerWedge
                        | MoldArchetype::InvertedWedge
                ),
                _ => true,
            };
            if nearest.is_none_or(|(best_s, _)| s < best_s) {
                nearest = Some((s, solid_wall));
            }
        });
        nearest
    }

    pub(super) fn docking_posture(
        &self,
        mast_u: i32,
        mast_v: i32,
        step: (i32, i32),
        preferred_z: f32,
        z_bounds: (f32, f32),
    ) -> Option<(f32, i32)> {
        let mut fallback: Option<(f32, i32)> = None;
        for delta in [0, -1, 1, -2, 2, -3, 3, -4, 4, -5, 5, -6, 6] {
            let z = preferred_z + (delta as f32) * BLOCK_STEP;
            if z < z_bounds.0 - 1e-4 || z > z_bounds.1 + 1e-4 {
                continue;
            }
            if let Some((s, solid)) = self.contact_at(mast_u, mast_v, step, z) {
                if solid {
                    return Some((z, s));
                }
                if fallback.is_none() {
                    fallback = Some((z, s));
                }
            }
        }
        fallback
    }
}
