use glam::Vec3;
use crate::block::{BlockMedium, BlockMold, MoldArchetype, SurfaceCoat, WedgeHeading};
use super::super::super::vehicle_assembly::VehiclePart;
use super::CraftBlueprint;

/// Built-in walkable full-scale MCRN Martian Tactical Ascent Dart (Version B) orbital rocket blueprint (`0` fields).
pub struct McrnDartBlueprint;

impl McrnDartBlueprint {
    pub const TITLE: &'static str = "MCRN DART";

    /// Primary constructor initializing the MCRN Dart blueprint builder.
    pub const fn new() -> Self {
        Self
    }

    /// Constructs the painted, upright-walkable 23-layer (`12.38 m`) MCRN Martian Tactical Ascent Dart blueprint.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(380);
        self.push_propulsion_and_gear(&mut parts);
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

    fn push_corner_rcs_ring(&self, parts: &mut Vec<VehiclePart>, layer: i32, r: i32) {
        parts.push(self.part(-r, -r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::RocketNozzle));
        parts.push(self.part(r, -r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::RocketNozzle));
        parts.push(self.part(r, r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::RocketNozzle));
        parts.push(self.part(-r, r, layer, MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::RocketNozzle));
    }

    fn push_steep_corners(&self, parts: &mut Vec<VehiclePart>, layer: i32, r: i32, coat: SurfaceCoat) {
        parts.push(self.painted(-r, -r, layer, MoldArchetype::SteepCornerWedge, WedgeHeading::North, coat));
        parts.push(self.painted(r, -r, layer, MoldArchetype::SteepCornerWedge, WedgeHeading::West, coat));
        parts.push(self.painted(r, r, layer, MoldArchetype::SteepCornerWedge, WedgeHeading::South, coat));
        parts.push(self.painted(-r, r, layer, MoldArchetype::SteepCornerWedge, WedgeHeading::East, coat));
    }

    fn push_propulsion_and_gear(&self, parts: &mut Vec<VehiclePart>) {
        // Layer 0: single hull-width (~2.16 m) Expanse Epstein main drive bell + 4 diagonal 45° splayed landing struts
        parts.push(self.part(0, 0, 0, MoldArchetype::HalfSlab, WedgeHeading::North, BlockMedium::FusionTorch));
        parts.push(self.part(-2, -2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::LandingLeg));
        parts.push(self.part(2, -2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(self.part(2, 2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::LandingLeg));
        parts.push(self.part(-2, 2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::LandingLeg));
        // Exterior boarding ladder climbs cleanly from Layer 0 up to the airlock sill (Layer 9)
        for layer in 0..=9 {
            parts.push(self.part(0, -3, layer, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::BoardingLadder));
        }
    }

    fn push_lower_booster(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        // Layers 1..=5: 2.50 m octagonal armored lower booster with carbon-silicate thermal bulkheads
        for layer in 1..=5 {
            if layer == 1 || layer == 5 {
                for ox in -1..=1 {
                    for oy in -1..=1 {
                        parts.push(self.part(ox, oy, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
                    }
                }
            }
            let trim = if layer == 1 || layer == 5 { or } else { ch };
            let spine = if layer == 1 { or } else { sl };
            for (ox, oy, coat) in [
                (-2, -1, ch), (-2, 0, trim), (-2, 1, ch),
                (2, -1, ch), (2, 0, trim), (2, 1, ch),
                (-1, 2, ch), (0, 2, spine), (1, 2, ch),
                (-1, -2, ch), (0, -2, sl), (1, -2, ch),
            ] {
                parts.push(self.painted(ox, oy, layer, MoldArchetype::FullCube, WedgeHeading::North, coat));
            }
            if layer == 2 {
                self.push_corner_rcs_ring(parts, layer, 2);
            } else {
                self.push_chamfer_ring(parts, layer, 2, ch);
            }
        }
        // Front dorsal vertical keel fin spine with MCRN orange accent (Layers 1..=5)
        parts.push(self.painted(0, 3, 1, MoldArchetype::InvertedFinWedge, WedgeHeading::South, ch));
        parts.push(self.painted(0, 3, 2, MoldArchetype::FinPlate, WedgeHeading::South, ch));
        parts.push(self.painted(0, 3, 3, MoldArchetype::FinPlate, WedgeHeading::South, or));
        parts.push(self.painted(0, 3, 4, MoldArchetype::FinPlate, WedgeHeading::South, ch));
        parts.push(self.painted(0, 3, 5, MoldArchetype::FinWedge, WedgeHeading::South, ch));

        // Thin (0.11 m) swept lower delta fins with MCRN orange wingtips (Layers 1..=4, span ox = ±3..±5)
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(self.painted(sign * 3, 0, 1, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 4, 0, 1, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 5, 0, 1, MoldArchetype::InvertedFinWedge, dir, or));
            parts.push(self.painted(sign * 3, 0, 2, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 4, 0, 2, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 5, 0, 2, MoldArchetype::FinWedge, dir, or));
            parts.push(self.painted(sign * 3, 0, 3, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 4, 0, 3, MoldArchetype::FinWedge, dir, ch));
            parts.push(self.painted(sign * 3, 0, 4, MoldArchetype::FinWedge, dir, ch));
        }
    }

    fn push_waist_and_deck(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        // Layer 6: continuous beveled booster shoulders
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.painted(ox, oy, 6, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        for oy in -1..=1 {
            parts.push(self.painted(-2, oy, 6, MoldArchetype::SteepLowerWedge, WedgeHeading::East, ch));
            parts.push(self.painted(2, oy, 6, MoldArchetype::SteepLowerWedge, WedgeHeading::West, ch));
        }
        parts.push(self.painted(0, 2, 6, MoldArchetype::SteepLowerWedge, WedgeHeading::South, sl));
        parts.push(self.painted(0, -2, 6, MoldArchetype::SteepLowerWedge, WedgeHeading::North, sl));

        // Layers 7..=8: narrowed hourglass waist with armored central spine
        for layer in 7..=8 {
            parts.push(self.painted(-1, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, ch));
            parts.push(self.painted(1, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, ch));
            parts.push(self.painted(0, 1, layer, MoldArchetype::FullCube, WedgeHeading::North, sl));
            parts.push(self.painted(0, -1, layer, MoldArchetype::FullCube, WedgeHeading::North, sl));
            self.push_chamfer_ring(parts, layer, 1, ch);
            parts.push(self.painted(0, 2, layer, MoldArchetype::HullPlate, WedgeHeading::South, if layer == 7 { or } else { sl }));
            parts.push(self.painted(0, -2, layer, MoldArchetype::HullPlate, WedgeHeading::North, sl));
        }

        // Layer 9: flared underside transition + solid 3x3 walkable AlloySlate cabin floor deck
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.painted(ox, oy, 9, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        for oy in -1..=1 {
            parts.push(self.painted(-2, oy, 9, MoldArchetype::InvertedWedge, WedgeHeading::East, ch));
            parts.push(self.painted(2, oy, 9, MoldArchetype::InvertedWedge, WedgeHeading::West, ch));
        }
        for ox in -1..=1 {
            parts.push(self.painted(ox, 2, 9, MoldArchetype::InvertedWedge, WedgeHeading::South, ch));
            parts.push(self.painted(ox, -2, 9, MoldArchetype::InvertedWedge, WedgeHeading::North, ch));
        }
        self.push_chamfer_ring(parts, 9, 2, ch);
    }

    fn push_walkable_cockpit(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        // Layers 10..=14 (2.50 m upright standing headroom): pilot seat, console, and Expanse plug-pocket airlock
        parts.push(self.part(0, 0, 10, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CabinSeat));
        parts.push(self.part(0, 1, 10, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::FlightConsole));
        parts.push(self.part(0, -2, 10, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CockpitHatch));

        for layer in 10..=14 {
            if layer == 14 {
                self.push_corner_rcs_ring(parts, layer, 2);
            } else {
                self.push_chamfer_ring(parts, layer, 2, ch);
            }
            for oy in -1..=1 {
                let flank = if layer == 14 && oy == 0 { or } else { ch };
                parts.push(self.painted(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, flank));
                parts.push(self.painted(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, flank));
            }
            // Rear bay (-1..=1, -2) stays completely open across layers 10..=14 for the 1.50 m × 2.45 m airlock
            let front_coat = if layer == 14 { or } else { ch };
            parts.push(self.painted(-1, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front_coat));
            parts.push(self.painted(1, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front_coat));
            if layer == 11 || layer == 12 || layer == 13 {
                parts.push(self.part(0, 2, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
            } else {
                parts.push(self.painted(0, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, if layer == 14 { or } else { sl }));
            }
        }
        // Thin (0.11 m) swept upper canard winglets with MCRN orange wingtips (Layers 11..=13)
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(self.painted(sign * 3, 0, 11, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 4, 0, 11, MoldArchetype::InvertedFinWedge, dir, or));
            parts.push(self.painted(sign * 3, 0, 12, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 4, 0, 12, MoldArchetype::FinWedge, dir, or));
            parts.push(self.painted(sign * 3, 0, 13, MoldArchetype::FinWedge, dir, ch));
        }
    }

    fn push_stealth_nose(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        // Layer 15: solid 3x3 cabin roof + continuous steep 2:1 lower shoulder taper
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.painted(ox, oy, 15, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        for oy in -1..=1 {
            let band = if oy == 1 { or } else { ch };
            parts.push(self.painted(-2, oy, 15, MoldArchetype::SteepLowerWedge, WedgeHeading::East, band));
            parts.push(self.painted(2, oy, 15, MoldArchetype::SteepLowerWedge, WedgeHeading::West, band));
        }
        for ox in -1..=1 {
            parts.push(self.painted(ox, 2, 15, MoldArchetype::SteepLowerWedge, WedgeHeading::South, or));
            parts.push(self.painted(ox, -2, 15, MoldArchetype::SteepLowerWedge, WedgeHeading::North, ch));
        }
        self.push_steep_corners(parts, 15, 2, ch);

        // Layer 16: steep 2:1 upper shoulder taper continuing cleanly into the 3x3 nose core
        for (ox, oy, coat) in [(-1, 0, ch), (1, 0, ch), (0, 1, sl), (0, -1, sl)] {
            parts.push(self.painted(ox, oy, 16, MoldArchetype::FullCube, WedgeHeading::North, coat));
        }
        self.push_chamfer_ring(parts, 16, 1, ch);
        for oy in -1..=1 {
            parts.push(self.painted(-2, oy, 16, MoldArchetype::SteepUpperWedge, WedgeHeading::East, ch));
            parts.push(self.painted(2, oy, 16, MoldArchetype::SteepUpperWedge, WedgeHeading::West, ch));
        }
        for ox in -1..=1 {
            parts.push(self.painted(ox, 2, 16, MoldArchetype::SteepUpperWedge, WedgeHeading::South, ch));
            parts.push(self.painted(ox, -2, 16, MoldArchetype::SteepUpperWedge, WedgeHeading::North, ch));
        }

        // Layer 17: recessed forward optical sensor eye flanked by MCRN nose cowling
        parts.push(self.painted(0, 0, 17, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.part(0, 1, 17, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketCamera));
        parts.push(self.painted(0, -1, 17, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.painted(-1, 0, 17, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.painted(1, 0, 17, MoldArchetype::FullCube, WedgeHeading::North, ch));
        self.push_chamfer_ring(parts, 17, 1, ch);

        // Layer 18: upper armored nose fairing above optical sensor eye
        parts.push(self.painted(0, 0, 18, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.painted(0, 1, 18, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.painted(0, -1, 18, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.painted(-1, 0, 18, MoldArchetype::FullCube, WedgeHeading::North, ch));
        parts.push(self.painted(1, 0, 18, MoldArchetype::FullCube, WedgeHeading::North, ch));
        self.push_chamfer_ring(parts, 18, 1, ch);

        // Layers 19..=20: smooth monotonic steep 2:1 faceted dart nose taper
        for (layer, arch) in [
            (19, MoldArchetype::SteepLowerWedge),
            (20, MoldArchetype::SteepUpperWedge),
        ] {
            parts.push(self.painted(0, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, sl));
            parts.push(self.painted(0, 1, layer, arch, WedgeHeading::South, sl));
            parts.push(self.painted(0, -1, layer, arch, WedgeHeading::North, ch));
            parts.push(self.painted(-1, 0, layer, arch, WedgeHeading::East, ch));
            parts.push(self.painted(1, 0, layer, arch, WedgeHeading::West, ch));
            if layer == 19 {
                self.push_steep_corners(parts, layer, 1, ch);
            }
        }
        // Layers 21..=22: sleek blunt tactical dart nose apex (11.50 m hull + 0.88 m gear = 12.38 m)
        parts.push(self.painted(0, 0, 21, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.painted(0, 0, 22, MoldArchetype::HalfSlab, WedgeHeading::North, sl));
    }
}
