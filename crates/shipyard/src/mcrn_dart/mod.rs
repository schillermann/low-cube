mod sections;

use glam::Vec3;
use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{CraftBlueprint, VehiclePart};
use crate::hull_cell::HullCell;
use self::sections::{DriveStage, PinchedWaist, PropulsionSkirt, StealthNose, TacticalCockpit};

/// Focused 1-method contract for composable spacecraft hull section stages.
pub(super) trait HullSection {
    fn assemble(&self, parts: &mut Vec<VehiclePart>);
}

/// Immutable single-layer octagonal hull ring stencil (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct HullRing {
    layer: i32,
    radius: i32,
}

impl HullRing {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(layer: i32, radius: i32) -> Self {
        Self { layer, radius }
    }

    pub(super) fn part(
        ox: i32,
        oy: i32,
        layer: i32,
        arch: MoldArchetype,
        heading: WedgeHeading,
        medium: BlockMedium,
    ) -> VehiclePart {
        HullCell::new(ox, oy, layer).part(arch, heading, medium)
    }

    pub(super) fn coated_part(
        ox: i32,
        oy: i32,
        layer: i32,
        arch: MoldArchetype,
        heading: WedgeHeading,
        medium: BlockMedium,
        coat: SurfaceCoat,
    ) -> VehiclePart {
        HullCell::new(ox, oy, layer).coated(arch, heading, medium, coat)
    }

    pub(super) fn painted(
        ox: i32,
        oy: i32,
        layer: i32,
        arch: MoldArchetype,
        heading: WedgeHeading,
        coat: SurfaceCoat,
    ) -> VehiclePart {
        HullCell::new(ox, oy, layer).titanium(arch, heading, coat)
    }

    pub(super) fn push_chamfers(self, parts: &mut Vec<VehiclePart>, coat: SurfaceCoat) {
        let (l, r) = (self.layer, self.radius);
        parts.push(Self::painted(-r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::North, coat));
        parts.push(Self::painted(r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::West, coat));
        parts.push(Self::painted(r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::South, coat));
        parts.push(Self::painted(-r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::East, coat));
    }

    pub(super) fn push_corner_rcs(self, parts: &mut Vec<VehiclePart>) {
        let (l, r) = (self.layer, self.radius);
        parts.push(Self::part(-r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(Self::part(r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::RocketNozzle));
        parts.push(Self::part(r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::RocketNozzle));
        parts.push(Self::part(-r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::RocketNozzle));
    }

    pub(super) fn push_steep_corners(self, parts: &mut Vec<VehiclePart>, coat: SurfaceCoat) {
        let (l, r) = (self.layer, self.radius);
        parts.push(Self::painted(-r, -r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::North, coat));
        parts.push(Self::painted(r, -r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::West, coat));
        parts.push(Self::painted(r, r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::South, coat));
        parts.push(Self::painted(-r, r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::East, coat));
    }

    pub(super) fn push_wedges(
        self,
        parts: &mut Vec<VehiclePart>,
        arch: MoldArchetype,
        flank_coat: SurfaceCoat,
        front_coat: SurfaceCoat,
    ) {
        let (l, r, span) = (self.layer, self.radius, self.radius - 1);
        for oy in -span..=span {
            parts.push(Self::painted(-r, oy, l, arch, WedgeHeading::East, flank_coat));
            parts.push(Self::painted(r, oy, l, arch, WedgeHeading::West, flank_coat));
        }
        for ox in -span..=span {
            parts.push(Self::painted(ox, r, l, arch, WedgeHeading::South, front_coat));
            parts.push(Self::painted(ox, -r, l, arch, WedgeHeading::North, flank_coat));
        }
    }

    pub(super) fn push_hollow_r1(self, parts: &mut Vec<VehiclePart>, front_center: SurfaceCoat) {
        let (l, ch) = (self.layer, SurfaceCoat::Charcoal);
        parts.push(Self::painted(0, 1, l, MoldArchetype::HullPlate, WedgeHeading::North, front_center));
        parts.push(Self::painted(0, -1, l, MoldArchetype::HullPlate, WedgeHeading::South, ch));
        parts.push(Self::painted(-1, 0, l, MoldArchetype::HullPlate, WedgeHeading::West, ch));
        parts.push(Self::painted(1, 0, l, MoldArchetype::HullPlate, WedgeHeading::East, ch));
        Self::new(l, 1).push_chamfers(parts, ch);
    }
}

/// Composite `HullSection` assembling an ordered slice of structural stages (`1` field).
struct HullStages<'a> {
    sections: &'a [&'a dyn HullSection],
}

impl<'a> HullStages<'a> {
    const fn new(sections: &'a [&'a dyn HullSection]) -> Self {
        Self { sections }
    }
}

impl HullSection for HullStages<'_> {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        for section in self.sections {
            section.assemble(parts);
        }
    }
}

/// Built-in slender 11.6 m (3×3 cockpit, sideways CrashCouch) MCRN Martian Tactical Ascent Dart (Version B) blueprint (`0` fields).
pub struct McrnDartBlueprint;

impl McrnDartBlueprint {
    pub const TITLE: &'static str = "MCRN DART";

    /// Primary constructor initializing the MCRN Dart blueprint.
    pub const fn new() -> Self {
        Self
    }

    /// Composes the matte-black, 3×3-cockpit 22-layer (`11.63 m` standing) MCRN Dart via ordered `HullSection` stages.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(360);
        let skirt = PropulsionSkirt::new();
        let drive = DriveStage::new();
        let waist = PinchedWaist::new();
        let cockpit = TacticalCockpit::new();
        let nose = StealthNose::new();
        let stages: [&dyn HullSection; 5] = [&skirt, &drive, &waist, &cockpit, &nose];
        HullStages::new(&stages).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}

#[cfg(test)]
mod tests {
    use voxel_prism::BlockMedium;
    use super::sections::{DriveStage, PinchedWaist, PropulsionSkirt, StealthNose, TacticalCockpit};
    use super::{HullSection, HullStages, McrnDartBlueprint};

    #[test]
    fn mcrn_dart_conceals_four_thermal_fins_inside_drive_belly() {
        let mut parts = Vec::new();
        let skirt = PropulsionSkirt::new();
        let drive = DriveStage::new();
        let waist = PinchedWaist::new();
        let cockpit = TacticalCockpit::new();
        let nose = StealthNose::new();
        let stages: [&dyn HullSection; 5] = [&skirt, &drive, &waist, &cockpit, &nose];
        HullStages::new(&stages).assemble(&mut parts);
        let fins: Vec<_> = parts
            .iter()
            .filter(|part| part.block_medium() == BlockMedium::ThermalFin)
            .collect();
        assert_eq!(fins.len(), 4);
        for fin in fins {
            let (ox, oy, elev_q, _) = fin.canonical_key();
            assert!(ox.abs() <= 1 && oy.abs() <= 1 && elev_q == 24, "ThermalFin must sit inside drive belly, got ({ox}, {oy}, {elev_q})");
        }
        assert_eq!(McrnDartBlueprint::new().craft().part_count(), parts.len());
    }

    #[test]
    fn mcrn_dart_coats_both_cameras_charcoal() {
        use voxel_prism::SurfaceCoat;

        let bp = McrnDartBlueprint::new().craft();
        let cameras: Vec<_> = bp
            .parts()
            .iter()
            .filter(|part| part.block_medium() == BlockMedium::RocketCamera)
            .collect();
        assert_eq!(cameras.len(), 2, "MCRN Dart must mount belly and nose cameras");
        for cam in cameras {
            let (ox, oy, elev_q, stamp) = cam.canonical_key();
            assert!(
                (ox, oy, elev_q) == (0, 3, 0) || (ox, oy, elev_q) == (0, 0, 160),
                "Unexpected MCRN Dart camera coordinate ({ox}, {oy}, {elev_q})"
            );
            assert_eq!(
                SurfaceCoat::from_packed(stamp[1]),
                SurfaceCoat::Charcoal,
                "MCRN Dart camera at ({ox}, {oy}, {elev_q}) must be Charcoal coated"
            );
        }
    }
}
