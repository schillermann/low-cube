use glam::Vec3;
use crate::block::{BlockMedium, BlockMold, MoldArchetype, SurfaceCoat, WedgeHeading};
use super::super::super::vehicle_assembly::VehiclePart;
use super::CraftBlueprint;

/// Built-in walkable MCRN Martian Tactical Ascent Dart (Version B) orbital rocket blueprint (`0` fields).
pub struct McrnDartBlueprint;

impl McrnDartBlueprint {
    pub const TITLE: &'static str = "MCRN DART";

    /// Primary constructor initializing the MCRN Dart blueprint builder.
    pub const fn new() -> Self {
        Self
    }

    /// Constructs the painted, upright-walkable Version B MCRN Martian Tactical Ascent Dart blueprint.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(240);
        self.push_propulsion_base(&mut parts);
        self.push_lower_booster(&mut parts);
        self.push_waist_and_deck(&mut parts);
        self.push_walkable_cockpit(&mut parts);
        self.push_stealth_nose(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }

    fn part(
        &self,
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

    fn painted(
        &self,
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
            BlockMedium::TitaniumHull.code(),
        ]);
        VehiclePart::new((ox, oy), (layer as f32) * 0.5, atom)
    }

    fn push_chamfer_ring(&self, parts: &mut Vec<VehiclePart>, layer: i32, r: i32, coat: SurfaceCoat) {
        parts.push(self.painted(-r, -r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::North, coat));
        parts.push(self.painted(r, -r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::West, coat));
        parts.push(self.painted(r, r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::South, coat));
        parts.push(self.painted(-r, r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::East, coat));
    }

    fn push_propulsion_base(&self, parts: &mut Vec<VehiclePart>) {
        let ch = SurfaceCoat::Charcoal;
        let sl = SurfaceCoat::AlloySlate;
        // Layer 0: twin ascent bells, central keel spine, and 4 splayed MCRN landing struts
        parts.push(self.painted(0, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.part(-1, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(self.part(1, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(self.painted(0, -1, 0, MoldArchetype::InvertedWedge, WedgeHeading::North, ch));
        parts.push(self.painted(0, 1, 0, MoldArchetype::InvertedWedge, WedgeHeading::South, ch));
        parts.push(self.part(-2, -1, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(self.part(2, -1, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::LandingLeg));
        parts.push(self.part(-2, 1, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(self.part(2, 1, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::LandingLeg));
    }

    fn push_lower_booster(&self, parts: &mut Vec<VehiclePart>) {
        let ch = SurfaceCoat::Charcoal;
        let sl = SurfaceCoat::AlloySlate;
        let or = SurfaceCoat::SafetyOrange;
        // Layer 1: MCRN orange lower skirt collar & swept lower delta fin roots
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.painted(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        for (ox, oy, coat) in [
            (-2, -1, ch), (-2, 0, or), (-2, 1, ch),
            (2, -1, ch), (2, 0, or), (2, 1, ch),
            (-1, 2, ch), (0, 2, or), (1, 2, ch),
            (-1, -2, ch), (1, -2, ch),
        ] {
            parts.push(self.painted(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, coat));
        }
        self.push_chamfer_ring(parts, 1, 2, ch);
        parts.push(self.painted(-3, 0, 1, MoldArchetype::InvertedWedge, WedgeHeading::East, ch));
        parts.push(self.painted(3, 0, 1, MoldArchetype::InvertedWedge, WedgeHeading::West, ch));
        parts.push(self.painted(-4, 0, 1, MoldArchetype::InvertedWedge, WedgeHeading::East, or));
        parts.push(self.painted(4, 0, 1, MoldArchetype::InvertedWedge, WedgeHeading::West, or));

        // Layer 2: carbon-silicate thermal booster core & swept delta fin mid-chord with orange tips
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.part(ox, oy, 2, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        for (ox, oy, coat) in [
            (-2, -1, ch), (-2, 0, ch), (-2, 1, ch),
            (2, -1, ch), (2, 0, ch), (2, 1, ch),
            (-1, 2, ch), (0, 2, sl), (1, 2, ch),
            (-1, -2, ch), (0, -2, sl), (1, -2, ch),
        ] {
            parts.push(self.painted(ox, oy, 2, MoldArchetype::FullCube, WedgeHeading::North, coat));
        }
        self.push_chamfer_ring(parts, 2, 2, ch);
        parts.push(self.painted(-3, 0, 2, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.painted(3, 0, 2, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.painted(-4, 0, 2, MoldArchetype::RampWedge, WedgeHeading::East, or));
        parts.push(self.painted(4, 0, 2, MoldArchetype::RampWedge, WedgeHeading::West, or));

        // Layer 3: upper delta fin sweep & exterior boarding ladder beneath aft hatch
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.part(ox, oy, 3, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        for (ox, oy, coat) in [
            (-2, -1, ch), (-2, 0, ch), (-2, 1, ch),
            (2, -1, ch), (2, 0, ch), (2, 1, ch),
            (-1, 2, ch), (0, 2, or), (1, 2, ch),
            (-1, -2, ch), (0, -2, sl), (1, -2, ch),
        ] {
            parts.push(self.painted(ox, oy, 3, MoldArchetype::FullCube, WedgeHeading::North, coat));
        }
        self.push_chamfer_ring(parts, 3, 2, ch);
        parts.push(self.painted(-3, 0, 3, MoldArchetype::RampWedge, WedgeHeading::East, ch));
        parts.push(self.painted(3, 0, 3, MoldArchetype::RampWedge, WedgeHeading::West, ch));
        // Static 1-block exterior boarding ladder segments stacked from Layer 1 up to hatch sill (Layer 5)
        for layer in 1..=5 {
            parts.push(self.part(0, -3, layer, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::BoardingLadder));
        }
    }

    fn push_waist_and_deck(&self, parts: &mut Vec<VehiclePart>) {
        let ch = SurfaceCoat::Charcoal;
        let sl = SurfaceCoat::AlloySlate;
        let or = SurfaceCoat::SafetyOrange;
        // Layer 4: orange tactical shoulder stripe & lateral/forward attitude RCS pods
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.painted(ox, oy, 4, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        for (ox, oy, coat) in [
            (-2, -1, ch), (-2, 0, or), (-2, 1, ch),
            (2, -1, ch), (2, 0, or), (2, 1, ch),
            (-1, 2, or), (0, 2, sl), (1, 2, or),
            (-1, -2, or), (0, -2, sl), (1, -2, or),
        ] {
            parts.push(self.painted(ox, oy, 4, MoldArchetype::FullCube, WedgeHeading::North, coat));
        }
        self.push_chamfer_ring(parts, 4, 2, ch);
        parts.push(self.part(-3, 0, 4, MoldArchetype::HalfSlab, WedgeHeading::East, BlockMedium::RocketNozzle));
        parts.push(self.part(3, 0, 4, MoldArchetype::HalfSlab, WedgeHeading::West, BlockMedium::RocketNozzle));
        parts.push(self.part(0, 3, 4, MoldArchetype::HalfSlab, WedgeHeading::South, BlockMedium::RocketNozzle));

        // Layer 5: solid 3x3 walkable cabin floor deck (AlloySlate) + dark armored outer rim
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.painted(ox, oy, 5, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        for (ox, oy) in [
            (-2, -1), (-2, 0), (-2, 1), (2, -1), (2, 0), (2, 1),
            (-1, 2), (0, 2), (1, 2), (-1, -2), (0, -2), (1, -2),
        ] {
            parts.push(self.painted(ox, oy, 5, MoldArchetype::FullCube, WedgeHeading::North, ch));
        }
        self.push_chamfer_ring(parts, 5, 2, ch);
    }

    fn push_walkable_cockpit(&self, parts: &mut Vec<VehiclePart>) {
        let ch = SurfaceCoat::Charcoal;
        let sl = SurfaceCoat::AlloySlate;
        let or = SurfaceCoat::SafetyOrange;
        // Layers 6..=10 (2.50 m standing headroom): central pilot seat & forward console with full walkway around seat
        parts.push(self.part(0, 0, 6, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CabinSeat));
        parts.push(self.part(0, 1, 6, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::FlightConsole));
        // Upright 1.50 m × 2.45 m Expanse plug-pocket hatch sitting flush between (-2, -2) and (2, -2)
        parts.push(self.part(0, -2, 6, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CockpitHatch));
        parts.push(self.part(2, -3, 7, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::SignalButton));

        for layer in 6..=10 {
            let corner_coat = if layer == 10 { or } else { ch };
            self.push_chamfer_ring(parts, layer, 2, corner_coat);
            for oy in -1..=1 {
                parts.push(self.painted(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, ch));
                parts.push(self.painted(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, ch));
            }
            // Rear bay (-1..=1, -2) stays completely open across layers 6..=10 so the 1.50 m × 2.45 m hatch never merges with side blocks
            let front_coat = if layer == 10 { or } else { ch };
            parts.push(self.painted(-1, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front_coat));
            parts.push(self.painted(1, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front_coat));
            if layer == 7 || layer == 8 || layer == 9 {
                parts.push(self.part(0, 2, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
            } else {
                let center_coat = if layer == 10 { or } else { sl };
                parts.push(self.painted(0, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, center_coat));
            }
        }
        // Swept upper canard winglets with MCRN orange wingtips (Layers 7–8)
        parts.push(self.painted(-3, 0, 7, MoldArchetype::InvertedWedge, WedgeHeading::East, or));
        parts.push(self.painted(3, 0, 7, MoldArchetype::InvertedWedge, WedgeHeading::West, or));
        parts.push(self.painted(-3, 0, 8, MoldArchetype::RampWedge, WedgeHeading::East, ch));
        parts.push(self.painted(3, 0, 8, MoldArchetype::RampWedge, WedgeHeading::West, ch));
    }

    fn push_stealth_nose(&self, parts: &mut Vec<VehiclePart>) {
        let ch = SurfaceCoat::Charcoal;
        let sl = SurfaceCoat::AlloySlate;
        // Layer 11: solid 3x3 cabin roof + beveled stealth shoulder + aft RCS pod above hatch lintel
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.painted(ox, oy, 11, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        for oy in -1..=1 {
            parts.push(self.painted(-2, oy, 11, MoldArchetype::RampWedge, WedgeHeading::East, ch));
            parts.push(self.painted(2, oy, 11, MoldArchetype::RampWedge, WedgeHeading::West, ch));
        }
        for ox in -1..=1 {
            parts.push(self.painted(ox, 2, 11, MoldArchetype::RampWedge, WedgeHeading::South, ch));
        }
        parts.push(self.painted(-1, -2, 11, MoldArchetype::RampWedge, WedgeHeading::North, ch));
        parts.push(self.painted(1, -2, 11, MoldArchetype::RampWedge, WedgeHeading::North, ch));
        parts.push(self.part(0, -2, 11, MoldArchetype::HalfSlab, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(self.painted(-2, -2, 11, MoldArchetype::ConvexRidge, WedgeHeading::North, ch));
        parts.push(self.painted(2, -2, 11, MoldArchetype::ConvexRidge, WedgeHeading::West, ch));
        parts.push(self.painted(2, 2, 11, MoldArchetype::ConvexRidge, WedgeHeading::South, ch));
        parts.push(self.painted(-2, 2, 11, MoldArchetype::ConvexRidge, WedgeHeading::East, ch));

        // Layer 12: mid nose fairing with recessed forward optical sensor eye
        parts.push(self.painted(0, 0, 12, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.part(0, 1, 12, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketCamera));
        parts.push(self.painted(0, -1, 12, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.painted(-1, 0, 12, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.painted(1, 0, 12, MoldArchetype::FullCube, WedgeHeading::North, ch));
        self.push_chamfer_ring(parts, 12, 1, ch);

        // Layer 13: tapered upper stealth nose cone
        parts.push(self.painted(0, 0, 13, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.painted(0, 1, 13, MoldArchetype::GentleUpperWedge, WedgeHeading::South, ch));
        parts.push(self.painted(0, -1, 13, MoldArchetype::GentleUpperWedge, WedgeHeading::North, ch));
        parts.push(self.painted(-1, 0, 13, MoldArchetype::GentleUpperWedge, WedgeHeading::East, ch));
        parts.push(self.painted(1, 0, 13, MoldArchetype::GentleUpperWedge, WedgeHeading::West, ch));
        parts.push(self.painted(-1, -1, 13, MoldArchetype::ConvexRidge, WedgeHeading::North, ch));
        parts.push(self.painted(1, -1, 13, MoldArchetype::ConvexRidge, WedgeHeading::West, ch));
        parts.push(self.painted(1, 1, 13, MoldArchetype::ConvexRidge, WedgeHeading::South, ch));
        parts.push(self.painted(-1, 1, 13, MoldArchetype::ConvexRidge, WedgeHeading::East, ch));

        // Layer 14: blunt stealth tactical dart apex cap
        parts.push(self.painted(0, 0, 14, MoldArchetype::HalfSlab, WedgeHeading::North, sl));
    }
}
