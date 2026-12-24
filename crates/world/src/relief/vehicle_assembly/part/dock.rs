use crate::block::{GridCell, WedgeHeading};
use super::super::super::craft_cluster::CraftCluster;
use super::super::super::natural_strata::NaturalStrata;
use super::super::super::shaft_excavation::ShaftExcavation;
use super::VehiclePart;

impl VehiclePart {
    pub(crate) fn park_into(
        mut self,
        seat: (i32, i32),
        basis: (i32, i32, i32, i32),
        lift: f32,
        craft: &mut CraftCluster,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
    ) {
        let ((rxx, rxy, ryx, ryy), (ox, oy)) = (basis, self.offset);
        let (hx, hy) = match self.atom.heading() {
            WedgeHeading::East => (1, 0),
            WedgeHeading::North => (0, 1),
            WedgeHeading::West => (-1, 0),
            WedgeHeading::South => (0, -1),
        };
        let target = match (hx * rxx + hy * ryx, hx * rxy + hy * ryy) {
            (1, 0) => WedgeHeading::East,
            (0, 1) => WedgeHeading::North,
            (-1, 0) => WedgeHeading::West,
            _ => WedgeHeading::South,
        };
        for _ in 0..4 {
            if self.atom.heading() == target {
                break;
            }
            self.atom = self.atom.rotated_quarter();
        }
        let (bu, bv) = (seat.0 + ox * rxx + oy * ryx, seat.1 + ox * rxy + oy * ryy);
        let ground_top = (shafts.elevation_at(strata, bu, bv) as f32) * GridCell::SPAN;
        craft.insert(bu, bv, ground_top + lift + self.floor_offset, self.atom);
    }

    pub(in crate::relief) fn open_hatch_approach(&self, planar: (f32, f32), elev: f32, lift: f32) -> bool {
        crate::block::PlacedHatch::from_atom(self.offset, self.floor_offset + lift, self.atom)
            .is_some_and(|hatch| hatch.in_approach_corridor(planar.0, planar.1, elev))
    }
}
