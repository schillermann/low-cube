use glam::Vec3;
use crate::block::{BlockMedium, BlockMold, MoldArchetype, WedgeHeading};
use super::super::super::vehicle_assembly::VehiclePart;
use super::CraftBlueprint;

/// Built-in MCRN Martian Tactical Ascent Dart (Version B) one-man orbital rocket blueprint (`0` fields).
pub struct McrnDartBlueprint;

impl McrnDartBlueprint {
    pub const TITLE: &'static str = "MCRN DART";

    /// Primary constructor initializing the MCRN Dart blueprint builder.
    pub const fn new() -> Self {
        Self
    }

    /// Constructs the immutable, spacefaring Version B MCRN Martian Tactical Ascent Dart blueprint.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(84);
        self.push_propulsion_base(&mut parts);
        self.push_lower_fuselage(&mut parts);
        self.push_mid_fuselage(&mut parts);
        self.push_cockpit_deck(&mut parts);
        self.push_nose_fairing(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }

    fn part(&self, ox: i32, oy: i32, layer: i32, arch: MoldArchetype, heading: WedgeHeading, medium: BlockMedium) -> VehiclePart {
        let atom = BlockMold::atom_from_stamp([arch.code(), heading.code(), medium.code()]);
        VehiclePart::new((ox, oy), (layer as f32) * 0.5, atom)
    }

    fn push_chamfer_corners(&self, parts: &mut Vec<VehiclePart>, layer: i32, medium: BlockMedium) {
        parts.push(self.part(-1, -1, layer, MoldArchetype::VerticalChamfer, WedgeHeading::North, medium));
        parts.push(self.part(1, -1, layer, MoldArchetype::VerticalChamfer, WedgeHeading::West, medium));
        parts.push(self.part(1, 1, layer, MoldArchetype::VerticalChamfer, WedgeHeading::South, medium));
        parts.push(self.part(-1, 1, layer, MoldArchetype::VerticalChamfer, WedgeHeading::East, medium));
    }

    fn push_propulsion_base(&self, parts: &mut Vec<VehiclePart>) {
        let m = BlockMedium::TitaniumHull;
        parts.push(self.part(0, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, m));
        parts.push(self.part(-1, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(self.part(1, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(self.part(0, -1, 0, MoldArchetype::InvertedWedge, WedgeHeading::North, m));
        parts.push(self.part(0, 1, 0, MoldArchetype::InvertedWedge, WedgeHeading::South, m));
        parts.push(self.part(-1, -1, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(self.part(1, -1, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::LandingLeg));
        parts.push(self.part(-1, 1, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(self.part(1, 1, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::LandingLeg));
    }

    fn push_lower_fuselage(&self, parts: &mut Vec<VehiclePart>) {
        let m = BlockMedium::TitaniumHull;
        let c = BlockMedium::CarbonSilicate;
        // Layer 1: engine shroud & swept lateral stealth fin undersides (rear South face kept clear for boarding ladder)
        for (ox, oy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            parts.push(self.part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, m));
        }
        self.push_chamfer_corners(parts, 1, m);
        parts.push(self.part(-2, 0, 1, MoldArchetype::InvertedWedge, WedgeHeading::East, m));
        parts.push(self.part(2, 0, 1, MoldArchetype::InvertedWedge, WedgeHeading::West, m));
        parts.push(self.part(0, 2, 1, MoldArchetype::InvertedWedge, WedgeHeading::South, c));

        // Layer 2: carbon-silicate booster core & swept lower fin tops
        for (ox, oy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            parts.push(self.part(ox, oy, 2, MoldArchetype::FullCube, WedgeHeading::North, c));
        }
        self.push_chamfer_corners(parts, 2, m);
        parts.push(self.part(-2, 0, 2, MoldArchetype::RampWedge, WedgeHeading::East, m));
        parts.push(self.part(2, 0, 2, MoldArchetype::RampWedge, WedgeHeading::West, m));
        parts.push(self.part(0, 2, 2, MoldArchetype::RampWedge, WedgeHeading::South, m));
    }

    fn push_mid_fuselage(&self, parts: &mut Vec<VehiclePart>) {
        let m = BlockMedium::TitaniumHull;
        parts.push(self.part(0, 0, 3, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::TitaniumHull));
        for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            parts.push(self.part(ox, oy, 3, MoldArchetype::FullCube, WedgeHeading::North, m));
        }
        self.push_chamfer_corners(parts, 3, m);
        // Lateral + forward RCS pods (HalfSlab = Attitude thruster mode) & rear telescoping BoardingLadder (HalfSlab = deployed)
        parts.push(self.part(-2, 0, 3, MoldArchetype::HalfSlab, WedgeHeading::East, BlockMedium::RocketNozzle));
        parts.push(self.part(2, 0, 3, MoldArchetype::HalfSlab, WedgeHeading::West, BlockMedium::RocketNozzle));
        parts.push(self.part(0, 2, 3, MoldArchetype::HalfSlab, WedgeHeading::South, BlockMedium::RocketNozzle));
        parts.push(self.part(0, -2, 3, MoldArchetype::HalfSlab, WedgeHeading::South, BlockMedium::BoardingLadder));
    }

    fn push_cockpit_deck(&self, parts: &mut Vec<VehiclePart>) {
        let m = BlockMedium::TitaniumHull;
        // Layer 4: pilot seat at origin (0, 0), flight console forward, 1.5m CockpitHatch aft, thin side plates, upper winglets
        parts.push(self.part(0, 0, 4, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CabinSeat));
        parts.push(self.part(0, 1, 4, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::FlightConsole));
        parts.push(self.part(0, -1, 4, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CockpitHatch));
        parts.push(self.part(-1, 0, 4, MoldArchetype::HullPlate, WedgeHeading::West, m));
        parts.push(self.part(1, 0, 4, MoldArchetype::HullPlate, WedgeHeading::East, m));
        self.push_chamfer_corners(parts, 4, m);
        parts.push(self.part(-2, 0, 4, MoldArchetype::InvertedWedge, WedgeHeading::East, m));
        parts.push(self.part(2, 0, 4, MoldArchetype::InvertedWedge, WedgeHeading::West, m));

        // Layer 5: open pilot headroom at (0, 0), MCRN armored visor forward, rear open for 1.5m CockpitHatch, upper winglets
        parts.push(self.part(0, 1, 5, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
        parts.push(self.part(-1, 0, 5, MoldArchetype::HullPlate, WedgeHeading::West, m));
        parts.push(self.part(1, 0, 5, MoldArchetype::HullPlate, WedgeHeading::East, m));
        self.push_chamfer_corners(parts, 5, m);
        parts.push(self.part(-2, 0, 5, MoldArchetype::RampWedge, WedgeHeading::East, m));
        parts.push(self.part(2, 0, 5, MoldArchetype::RampWedge, WedgeHeading::West, m));
    }

    fn push_nose_fairing(&self, parts: &mut Vec<VehiclePart>) {
        let m = BlockMedium::TitaniumHull;
        let c = BlockMedium::CarbonSilicate;
        // Layer 6: faceted stealth cockpit roof, nose shoulder & aft RCS pod above the 1.5m hatch lintel
        parts.push(self.part(0, 0, 6, MoldArchetype::FullCube, WedgeHeading::North, m));
        parts.push(self.part(0, 1, 6, MoldArchetype::RampWedge, WedgeHeading::South, c));
        parts.push(self.part(0, -1, 6, MoldArchetype::HalfSlab, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(self.part(-1, 0, 6, MoldArchetype::RampWedge, WedgeHeading::East, m));
        parts.push(self.part(1, 0, 6, MoldArchetype::RampWedge, WedgeHeading::West, m));
        parts.push(self.part(-1, -1, 6, MoldArchetype::ConvexRidge, WedgeHeading::North, m));
        parts.push(self.part(1, -1, 6, MoldArchetype::ConvexRidge, WedgeHeading::West, m));
        parts.push(self.part(1, 1, 6, MoldArchetype::ConvexRidge, WedgeHeading::South, m));
        parts.push(self.part(-1, 1, 6, MoldArchetype::ConvexRidge, WedgeHeading::East, m));

        // Layer 7: tapered upper stealth nose
        parts.push(self.part(0, 0, 7, MoldArchetype::FullCube, WedgeHeading::North, m));
        parts.push(self.part(0, 1, 7, MoldArchetype::GentleUpperWedge, WedgeHeading::South, m));
        parts.push(self.part(0, -1, 7, MoldArchetype::GentleUpperWedge, WedgeHeading::North, m));
        parts.push(self.part(-1, 0, 7, MoldArchetype::GentleUpperWedge, WedgeHeading::East, m));
        parts.push(self.part(1, 0, 7, MoldArchetype::GentleUpperWedge, WedgeHeading::West, m));

        // Layer 8: nose-cone sensor camera seated flush on Layer 7 (zero air gap)
        parts.push(self.part(0, 0, 8, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketCamera));
    }
}
