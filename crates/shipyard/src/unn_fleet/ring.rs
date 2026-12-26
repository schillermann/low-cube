use voxel_prism::{BlockMedium, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{BlockMold, VehiclePart};

/// Focused 1-method contract for composable UNN Earth-built spacecraft hull section stages.
pub(super) trait UnnSection {
    fn assemble(&self, parts: &mut Vec<VehiclePart>);
}

/// Composite `UnnSection` assembling an ordered slice of structural stages (`1` field).
pub(super) struct UnnStages<'a> {
    sections: &'a [&'a dyn UnnSection],
}

impl<'a> UnnStages<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(sections: &'a [&'a dyn UnnSection]) -> Self {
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
pub(super) struct UnnHullRing {
    layer: i32,
    radius: i32,
}

impl UnnHullRing {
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
        let atom = BlockMold::atom_from_stamp([arch.code(), heading.code(), medium.code()]);
        VehiclePart::new((ox, oy), (layer as f32) * 0.5, atom)
    }

    pub(super) fn coated(
        ox: i32,
        oy: i32,
        layer: i32,
        arch: MoldArchetype,
        heading: WedgeHeading,
        coat: SurfaceCoat,
    ) -> VehiclePart {
        let atom = BlockMold::atom_from_stamp([
            arch.code(),
            coat.pack_heading(heading),
            BlockMedium::AlloyHull.code(),
        ]);
        VehiclePart::new((ox, oy), (layer as f32) * 0.5, atom)
    }

    pub(super) fn push_chemical_skirt(parts: &mut Vec<VehiclePart>, ladder_top_layer: i32) {
        parts.push(Self::part(0, 0, 0, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(Self::part(-2, -2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::LandingLeg));
        parts.push(Self::part(2, -2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(Self::part(2, 2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::LandingLeg));
        parts.push(Self::part(-2, 2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::LandingLeg));
        parts.push(Self::part(0, 3, 0, MoldArchetype::PyramidApex, WedgeHeading::North, BlockMedium::RocketCamera));
        for layer in 0..=ladder_top_layer {
            parts.push(Self::part(0, -3, layer, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::BoardingLadder));
        }
    }

    pub(super) fn push_walls(self, parts: &mut Vec<VehiclePart>, arch: MoldArchetype, coat: SurfaceCoat) {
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

    pub(super) fn push_chamfers(self, parts: &mut Vec<VehiclePart>, coat: SurfaceCoat) {
        let (l, r) = (self.layer, self.radius);
        parts.push(Self::coated(-r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::North, coat));
        parts.push(Self::coated(r, -r, l, MoldArchetype::VerticalChamfer, WedgeHeading::West, coat));
        parts.push(Self::coated(r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::South, coat));
        parts.push(Self::coated(-r, r, l, MoldArchetype::VerticalChamfer, WedgeHeading::East, coat));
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
        parts.push(Self::coated(-r, -r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::North, coat));
        parts.push(Self::coated(r, -r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::West, coat));
        parts.push(Self::coated(r, r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::South, coat));
        parts.push(Self::coated(-r, r, l, MoldArchetype::SteepCornerWedge, WedgeHeading::East, coat));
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
            parts.push(Self::coated(-r, oy, l, arch, WedgeHeading::East, flank_coat));
            parts.push(Self::coated(r, oy, l, arch, WedgeHeading::West, flank_coat));
        }
        for ox in -span..=span {
            parts.push(Self::coated(ox, r, l, arch, WedgeHeading::South, front_coat));
            parts.push(Self::coated(ox, -r, l, arch, WedgeHeading::North, flank_coat));
        }
    }

    pub(super) fn push_hollow_r1(self, parts: &mut Vec<VehiclePart>, body_coat: SurfaceCoat, front_center: SurfaceCoat) {
        let l = self.layer;
        parts.push(Self::coated(0, 1, l, MoldArchetype::HullPlate, WedgeHeading::North, front_center));
        parts.push(Self::coated(0, -1, l, MoldArchetype::HullPlate, WedgeHeading::South, body_coat));
        parts.push(Self::coated(-1, 0, l, MoldArchetype::HullPlate, WedgeHeading::West, body_coat));
        parts.push(Self::coated(1, 0, l, MoldArchetype::HullPlate, WedgeHeading::East, body_coat));
        Self::new(l, 1).push_chamfers(parts, body_coat);
    }

    pub(super) fn push_cockpit_interior(parts: &mut Vec<VehiclePart>, floor_layer: i32) {
        parts.push(Self::part(0, 0, floor_layer, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::CrashCouch));
        parts.push(Self::part(
            0, -2, floor_layer, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::CockpitHatch,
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
