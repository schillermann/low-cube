use glam::Vec3;
use crate::block::{BlockMedium, BlockMold, MoldArchetype, SurfaceCoat, WedgeHeading};
use super::super::super::vehicle_assembly::VehiclePart;
use super::CraftBlueprint;

/// Built-in walkable 14.4 m (5×5 cockpit) MCRN Martian Tactical Ascent Dart (Version B) blueprint (`0` fields).
pub struct McrnDartBlueprint;

impl McrnDartBlueprint {
    pub const TITLE: &'static str = "MCRN DART";

    /// Primary constructor initializing the MCRN Dart blueprint builder.
    pub const fn new() -> Self {
        Self
    }

    /// Constructs the painted, 5×5-cockpit 27-layer (`14.38 m`) MCRN Martian Tactical Ascent Dart blueprint.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(500);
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

    fn push_wedge_ring(
        &self,
        parts: &mut Vec<VehiclePart>,
        layer: i32,
        r: i32,
        arch: MoldArchetype,
        flank_coat: SurfaceCoat,
        front_coat: SurfaceCoat,
    ) {
        let span = r - 1;
        for oy in -span..=span {
            parts.push(self.painted(-r, oy, layer, arch, WedgeHeading::East, flank_coat));
            parts.push(self.painted(r, oy, layer, arch, WedgeHeading::West, flank_coat));
        }
        for ox in -span..=span {
            parts.push(self.painted(ox, r, layer, arch, WedgeHeading::South, front_coat));
            parts.push(self.painted(ox, -r, layer, arch, WedgeHeading::North, flank_coat));
        }
    }

    fn push_propulsion_and_gear(&self, parts: &mut Vec<VehiclePart>) {
        // Layer 0: single hull-width Epstein main drive bell + 4 diagonal 45° splayed landing struts (r = 3)
        parts.push(self.part(0, 0, 0, MoldArchetype::HalfSlab, WedgeHeading::North, BlockMedium::FusionTorch));
        parts.push(self.part(-3, -3, 0, MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::LandingLeg));
        parts.push(self.part(3, -3, 0, MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(self.part(3, 3, 0, MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::LandingLeg));
        parts.push(self.part(-3, 3, 0, MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::LandingLeg));
        // Downward-facing belly landing optic for vertical Expanse touchdowns
        parts.push(self.part(0, 2, 1, MoldArchetype::HalfSlab, WedgeHeading::North, BlockMedium::RocketCamera));
        // Exterior boarding ladder climbs cleanly from Layer 0 up to the 5×5 airlock sill (Layer 9)
        for layer in 0..=8 {
            parts.push(self.part(0, -4, layer, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::BoardingLadder));
        }
    }

    fn push_lower_booster(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        // Layer 1: carbon-silicate thermal engine bulkhead core
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(self.part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        // Layers 1..=5: proportional 3.50 m (r = 3) hollow octagonal armored lower booster
        for layer in 1..=5 {
            let trim = if layer == 1 || layer == 5 { or } else { ch };
            let spine = if layer == 1 { or } else { sl };
            for oy in -2..=2 {
                let side_coat = if oy == 0 { trim } else { ch };
                parts.push(self.painted(-3, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, side_coat));
                parts.push(self.painted(3, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, side_coat));
            }
            for ox in -2..=2 {
                let front_coat = if ox == 0 { spine } else { ch };
                let rear_coat = if ox == 0 { sl } else { ch };
                parts.push(self.painted(ox, 3, layer, MoldArchetype::HullPlate, WedgeHeading::North, front_coat));
                parts.push(self.painted(ox, -3, layer, MoldArchetype::HullPlate, WedgeHeading::South, rear_coat));
            }
            if layer == 1 {
                self.push_corner_rcs_ring(parts, layer, 3);
            } else {
                self.push_chamfer_ring(parts, layer, 3, ch);
            }
        }
        // Front dorsal vertical keel fin spine with MCRN orange accent (Layers 1..=5, oy = 4)
        parts.push(self.painted(0, 4, 1, MoldArchetype::InvertedFinWedge, WedgeHeading::South, ch));
        parts.push(self.painted(0, 4, 2, MoldArchetype::FinPlate, WedgeHeading::South, ch));
        parts.push(self.painted(0, 4, 3, MoldArchetype::FinPlate, WedgeHeading::South, or));
        parts.push(self.painted(0, 4, 4, MoldArchetype::FinPlate, WedgeHeading::South, ch));
        parts.push(self.painted(0, 4, 5, MoldArchetype::FinWedge, WedgeHeading::South, ch));

        // Thin (0.11 m) swept lower delta fins with MCRN orange wingtips (Layers 1..=4, span ox = ±4..±6)
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(self.painted(sign * 4, 0, 1, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 5, 0, 1, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 6, 0, 1, MoldArchetype::InvertedFinWedge, dir, or));
            parts.push(self.painted(sign * 4, 0, 2, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 5, 0, 2, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 6, 0, 2, MoldArchetype::FinWedge, dir, or));
            parts.push(self.painted(sign * 4, 0, 3, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 5, 0, 3, MoldArchetype::FinWedge, dir, ch));
            parts.push(self.painted(sign * 4, 0, 4, MoldArchetype::FinWedge, dir, ch));
        }
    }

    fn push_hollow_r2_ring(&self, parts: &mut Vec<VehiclePart>, layer: i32, front_center: SurfaceCoat, camera: bool) {
        let (ch, sl) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate);
        for ox in -1..=1 {
            if camera && ox == 0 {
                parts.push(self.part(0, 2, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::RocketCamera));
            } else {
                let coat = if ox == 0 { front_center } else { sl };
                parts.push(self.painted(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, coat));
            }
            parts.push(self.painted(ox, -2, layer, MoldArchetype::HullPlate, WedgeHeading::South, ch));
        }
        for oy in -1..=1 {
            parts.push(self.painted(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, ch));
            parts.push(self.painted(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, ch));
        }
        self.push_chamfer_ring(parts, layer, 2, ch);
    }

    fn push_waist_and_deck(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        // Layers 6..=7: sleek hollow r=2 hourglass waist with armored central spine
        self.push_hollow_r2_ring(parts, 6, or, false);
        self.push_hollow_r2_ring(parts, 7, sl, false);
        // Layer 8: flared underside transition + spacious 5×5 (2.50 m × 2.50 m) walkable AlloySlate cabin deck
        for ox in -2..=2 {
            for oy in -2..=2 {
                parts.push(self.painted(ox, oy, 8, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        self.push_wedge_ring(parts, 8, 3, MoldArchetype::InvertedWedge, ch, ch);
        self.push_chamfer_ring(parts, 8, 3, ch);
    }

    fn push_walkable_cockpit(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, or) = (SurfaceCoat::Charcoal, SurfaceCoat::SafetyOrange);
        // Layers 9..=13 (2.50 m headroom, 2.50 m × 2.50 m open floor): gimbaled MCRN crash couch & Expanse airlock
        parts.push(self.part(0, 0, 9, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CrashCouch));
        parts.push(self.part(0, -3, 9, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CockpitHatch));

        for layer in 9..=13 {
            if layer == 13 {
                self.push_corner_rcs_ring(parts, layer, 3);
            } else {
                self.push_chamfer_ring(parts, layer, 3, ch);
            }
            // Side walls ox = ±3, oy in -2..=2 with recessed CabinLight strips on upper Layer 12
            for oy in -2..=2 {
                if layer == 12 && (oy == -1 || oy == 1) {
                    parts.push(self.part(-3, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, BlockMedium::CabinLight));
                    parts.push(self.part(3, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::CabinLight));
                } else {
                    let flank = if layer == 13 && oy == 0 { or } else { ch };
                    parts.push(self.painted(-3, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, flank));
                    parts.push(self.painted(3, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, flank));
                }
            }
            // Rear flanking bulkheads ox = ±2, oy = -3 (keeping -1..=1, -3 completely open for the airlock)
            let rear_coat = if layer == 13 { or } else { ch };
            parts.push(self.painted(-2, -3, layer, MoldArchetype::HullPlate, WedgeHeading::South, rear_coat));
            parts.push(self.painted(2, -3, layer, MoldArchetype::HullPlate, WedgeHeading::South, rear_coat));

            // Front wall oy = +3: horizontal 5-wide MCRN bridge console band at seated eye-level (Layer 10)
            let front_coat = if layer == 13 { or } else { ch };
            if layer == 10 {
                for ox in [-2, -1, 1, 2] {
                    parts.push(self.part(ox, 3, layer, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::CabinPanel));
                }
                parts.push(self.part(0, 3, layer, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::FlightConsole));
            } else {
                for ox in [-2, -1, 1, 2] {
                    parts.push(self.painted(ox, 3, layer, MoldArchetype::HullPlate, WedgeHeading::North, front_coat));
                }
                if layer == 11 || layer == 12 {
                    parts.push(self.part(0, 3, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
                } else {
                    parts.push(self.painted(0, 3, layer, MoldArchetype::HullPlate, WedgeHeading::North, front_coat));
                }
            }
        }
        // Thin (0.11 m) swept upper canard winglets with MCRN orange wingtips (Layers 10..=12, ox = ±4..±5)
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(self.painted(sign * 4, 0, 10, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 5, 0, 10, MoldArchetype::InvertedFinWedge, dir, or));
            parts.push(self.painted(sign * 4, 0, 11, MoldArchetype::FinPlate, dir, ch));
            parts.push(self.painted(sign * 5, 0, 11, MoldArchetype::FinWedge, dir, or));
            parts.push(self.painted(sign * 4, 0, 12, MoldArchetype::FinWedge, dir, ch));
        }
    }

    fn push_stealth_nose(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        // Layer 14: solid 5×5 cabin roof + steep 2:1 outer shoulder taper (r = 3)
        for ox in -2..=2 {
            for oy in -2..=2 {
                parts.push(self.painted(ox, oy, 14, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        self.push_wedge_ring(parts, 14, 3, MoldArchetype::SteepLowerWedge, ch, or);
        self.push_steep_corners(parts, 14, 3, ch);

        // Layer 15: steep 2:1 upper shoulder taper (r = 3) meeting hollow r = 2 nose core
        self.push_wedge_ring(parts, 15, 3, MoldArchetype::SteepUpperWedge, ch, ch);
        self.push_hollow_r2_ring(parts, 15, sl, false);

        // Layer 16: hollow r = 2 armored nose neck with recessed forward optical RocketCamera
        self.push_hollow_r2_ring(parts, 16, sl, true);

        // Layers 17..=18: steep 2:1 taper from r = 2 -> r = 1
        self.push_wedge_ring(parts, 17, 2, MoldArchetype::SteepLowerWedge, ch, sl);
        self.push_steep_corners(parts, 17, 2, ch);
        self.push_wedge_ring(parts, 18, 2, MoldArchetype::SteepUpperWedge, ch, sl);

        // Layers 19..=20: steep 2:1 faceted dart nose taper (r = 1 -> 0)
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
        // Layers 21..=22: sleek blunt tactical dart nose apex
        parts.push(self.painted(0, 0, 21, MoldArchetype::FullCube, WedgeHeading::North, sl));
        parts.push(self.painted(0, 0, 22, MoldArchetype::HalfSlab, WedgeHeading::North, sl));
    }
}
