use glam::Vec3;
use crate::block::{GridCell, WedgeHeading};
use super::super::super::craft_cluster::CraftCluster;
use super::super::super::natural_strata::NaturalStrata;
use super::super::super::shaft_excavation::ShaftExcavation;
use super::VehiclePart;

/// Focused collaborator resolving a `VehiclePart`'s parked orientation, hatch corridor, and solid collision boxes (`1` field).
pub(crate) struct PartFootprint<'a> {
    part: &'a VehiclePart,
}

impl<'a> PartFootprint<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(part: &'a VehiclePart) -> Self {
        Self { part }
    }

    pub(crate) fn park_into(
        self,
        seat: (i32, i32),
        basis: (i32, i32, i32, i32),
        lift: f32,
        craft: &mut CraftCluster,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
    ) {
        let mut atom = self.part.atom;
        let ((rxx, rxy, ryx, ryy), (ox, oy)) = (basis, self.part.offset);
        let (hx, hy) = match atom.heading() {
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
            if atom.heading() == target {
                break;
            }
            atom = atom.rotated_quarter();
        }
        let (bu, bv) = (seat.0 + ox * rxx + oy * ryx, seat.1 + ox * rxy + oy * ryy);
        let ground_top = (shafts.elevation_at(strata, bu, bv) as f32) * GridCell::SPAN;
        craft.insert(bu, bv, ground_top + lift + self.part.floor_offset, atom);
    }

    pub(in crate::relief) fn open_hatch_approach(self, planar: (f32, f32), elev: f32, lift: f32) -> bool {
        crate::block::PlacedHatch::from_atom(self.part.offset, self.part.floor_offset + lift, self.part.atom)
            .is_some_and(|hatch| hatch.in_approach_corridor(planar.0, planar.1, elev))
    }

    /// Visits exact ship-local solid AABBs (`min, max`) representing this part for continuous capsule collision.
    pub(in crate::relief) fn visit_solid_boxes(self, lift: f32, visit: &mut impl FnMut(Vec3, Vec3)) {
        if let Some(hatch) = crate::block::PlacedHatch::from_atom(
            self.part.offset,
            self.part.floor_offset + lift,
            self.part.atom,
        ) {
            hatch.visit_solid_boxes(visit);
            return;
        }
        if self.part.atom.passable_doorway() {
            return;
        }
        let (du, dv, dh) = crate::ModuleSpec::from_medium_turn(
            self.part.atom.medium(),
            crate::CardinalTurn::from_code(self.part.atom.heading().code()),
        )
        .map_or((1u8, 1u8, 1u8), |spec| spec.span().dimensions());
        let span = GridCell::SPAN;
        let half = span * 0.5;
        let min = Vec3::new(
            (self.part.offset.0 as f32) * span - half,
            self.part.floor_offset + lift,
            (self.part.offset.1 as f32) * span - half,
        );
        let max = min + Vec3::new(f32::from(du) * span, f32::from(dh) * span, f32::from(dv) * span);
        visit(min, max);
    }
}
