use voxel_prism::{BlockMedium, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::VehiclePart;
use crate::hull_cell::HullCell;

/// Focused 1-method contract for composable UNN Earth-built spacecraft hull section stages.
pub(crate) trait UnnSection {
    fn assemble(&self, parts: &mut Vec<VehiclePart>);
}

/// Shared UNN chemical propulsion skirt mounting main bell, landing struts, faired belly optic, and ladder (`2` fields).
pub(crate) struct ChemicalSkirt {
    ladder_top_layer: i32,
    belly_coat: SurfaceCoat,
}

impl ChemicalSkirt {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(ladder_top_layer: i32, belly_coat: SurfaceCoat) -> Self {
        Self { ladder_top_layer, belly_coat }
    }
}

impl UnnSection for ChemicalSkirt {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        parts.push(HullCell::new(0, 0, 0).part(MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(HullCell::new(-2, -2, 0).part(MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::LandingLeg));
        parts.push(HullCell::new(2, -2, 0).part(MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(HullCell::new(2, 2, 0).part(MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::LandingLeg));
        parts.push(HullCell::new(-2, 2, 0).part(MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::LandingLeg));
        parts.push(HullCell::new(0, 3, 1).alloy(MoldArchetype::RampWedge, WedgeHeading::South, self.belly_coat));
        parts.push(HullCell::new(0, 3, 0).coated(
            MoldArchetype::PyramidApex,
            WedgeHeading::North,
            BlockMedium::RocketCamera,
            self.belly_coat,
        ));
        for layer in 0..=self.ladder_top_layer {
            parts.push(HullCell::new(0, -3, layer).part(
                MoldArchetype::FullCube,
                WedgeHeading::South,
                BlockMedium::BoardingLadder,
            ));
        }
    }
}

/// Composite `UnnSection` assembling an ordered slice of structural stages (`1` field).
pub(crate) struct UnnStages<'a> {
    sections: &'a [&'a dyn UnnSection],
}

impl<'a> UnnStages<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(sections: &'a [&'a dyn UnnSection]) -> Self {
        Self { sections }
    }
}

impl UnnSection for UnnStages<'_> {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        for section in self.sections {
            section.assemble(parts);
        }
    }
}

/// Immutable single-layer UNN octagonal hull ring stencil using Earth-native `AlloyHull` (`2` fields).
#[derive(Clone, Copy)]
pub(crate) struct UnnHullRing {
    layer: i32,
    radius: i32,
}

impl UnnHullRing {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(layer: i32, radius: i32) -> Self {
        Self { layer, radius }
    }

    pub(crate) fn part(
        ox: i32,
        oy: i32,
        layer: i32,
        arch: MoldArchetype,
        heading: WedgeHeading,
        medium: BlockMedium,
    ) -> VehiclePart {
        HullCell::new(ox, oy, layer).part(arch, heading, medium)
    }

    pub(crate) fn coated_part(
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

    pub(crate) fn coated(
        ox: i32,
        oy: i32,
        layer: i32,
        arch: MoldArchetype,
        heading: WedgeHeading,
        coat: SurfaceCoat,
    ) -> VehiclePart {
        HullCell::new(ox, oy, layer).alloy(arch, heading, coat)
    }

    pub(crate) fn push_walls(self, parts: &mut Vec<VehiclePart>, arch: MoldArchetype, coat: SurfaceCoat) {
        let (l, r, span) = (self.layer, self.radius, self.radius - 1);
        for oy in -span..=span {
            parts.push(Self::coated(-r, oy, l, arch, WedgeHeading::West, coat));
            parts.push(Self::coated(r, oy, l, arch, WedgeHeading::East, coat));
        }
        for ox in -span..=span {
            parts.push(Self::coated(ox, r, l, arch, WedgeHeading::North, coat));
            parts.push(Self::coated(ox, -r, l, arch, WedgeHeading::South, coat));
        }
    }

    pub(crate) fn push_chamfers(self, parts: &mut Vec<VehiclePart>, coat: SurfaceCoat) {
        let (l, r) = (self.layer, self.radius);
        parts.push(Self::coated(-r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::North, coat));
        parts.push(Self::coated(r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::West, coat));
        parts.push(Self::coated(r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::South, coat));
        parts.push(Self::coated(-r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::East, coat));
    }

    pub(crate) fn push_corner_rcs(self, parts: &mut Vec<VehiclePart>) {
        let (l, r) = (self.layer, self.radius);
        parts.push(Self::part(-r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(Self::part(r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::RocketNozzle));
        parts.push(Self::part(r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::RocketNozzle));
        parts.push(Self::part(-r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::RocketNozzle));
    }

    pub(crate) fn push_steep_corners(self, parts: &mut Vec<VehiclePart>, coat: SurfaceCoat) {
        let (l, r) = (self.layer, self.radius);
        parts.push(Self::coated(-r, -r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::North, coat));
        parts.push(Self::coated(r, -r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::West, coat));
        parts.push(Self::coated(r, r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::South, coat));
        parts.push(Self::coated(-r, r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::East, coat));
    }

    pub(crate) fn push_wedges(
        self,
        parts: &mut Vec<VehiclePart>,
        arch: MoldArchetype,
        flank_coat: SurfaceCoat,
        front_coat: SurfaceCoat,
    ) {
        let (l, r, span) = (self.layer, self.radius, self.radius - 1);
        for oy in -span..=span {
            parts.push(Self::coated(-r, oy, l, arch, WedgeHeading::East, flank_coat));
            parts.push(Self::coated(r, oy, l, arch, WedgeHeading::West, flank_coat));
        }
        for ox in -span..=span {
            parts.push(Self::coated(ox, r, l, arch, WedgeHeading::South, front_coat));
            parts.push(Self::coated(ox, -r, l, arch, WedgeHeading::North, flank_coat));
        }
    }

    pub(crate) fn push_hollow_r1(self, parts: &mut Vec<VehiclePart>, body_coat: SurfaceCoat, front_center: SurfaceCoat) {
        let l = self.layer;
        parts.push(Self::coated(0, 1, l, MoldArchetype::HullPlate, WedgeHeading::North, front_center));
        parts.push(Self::coated(0, -1, l, MoldArchetype::HullPlate, WedgeHeading::South, body_coat));
        parts.push(Self::coated(-1, 0, l, MoldArchetype::HullPlate, WedgeHeading::West, body_coat));
        parts.push(Self::coated(1, 0, l, MoldArchetype::HullPlate, WedgeHeading::East, body_coat));
        Self::new(l, 1).push_chamfers(parts, body_coat);
    }

    pub(crate) fn push_cockpit_interior(parts: &mut Vec<VehiclePart>, floor_layer: i32, hatch: BlockMedium) {
        parts.push(Self::part(0, 0, floor_layer, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::CrashCouch));
        parts.push(Self::part(
            0, -2, floor_layer, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, hatch,
        ));
        for oy in -1..=1 {
            let med = if oy == 0 { BlockMedium::FlightConsole } else { BlockMedium::CabinPanel };
            parts.push(Self::part(2, oy, floor_layer + 1, MoldArchetype::HullPlate, WedgeHeading::East, med));
        }
        for oy in [-1, 1] {
            parts.push(Self::part(-2, oy, floor_layer + 3, MoldArchetype::HullPlate, WedgeHeading::West, BlockMedium::CabinLight));
        }
        parts.push(Self::part(0, 2, floor_layer, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::CabinCabinet));
        for layer in (floor_layer + 1)..=(floor_layer + 3) {
            parts.push(Self::part(0, 2, layer, MoldArchetype::FinPlate, WedgeHeading::North, BlockMedium::CabinCabinet));
        }
    }
}
