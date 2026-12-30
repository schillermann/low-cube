use voxel_prism::{BlockMedium, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::VehiclePart;
use super::{HullRing, HullSection};

/// `HullSection` stage mounting the hull-width Epstein drive bell, 4 diagonal landing legs, belly optic, and ladder (`0` fields).
pub(super) struct PropulsionSkirt;

impl PropulsionSkirt {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HullSection for PropulsionSkirt {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        parts.push(HullRing::part(0, 0, 0, MoldArchetype::HalfSlab, WedgeHeading::North, BlockMedium::FusionTorch));
        parts.push(HullRing::part(-2, -2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::North, BlockMedium::LandingLeg));
        parts.push(HullRing::part(2, -2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::West, BlockMedium::LandingLeg));
        parts.push(HullRing::part(2, 2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::South, BlockMedium::LandingLeg));
        parts.push(HullRing::part(-2, 2, 0, MoldArchetype::VerticalChamfer, WedgeHeading::East, BlockMedium::LandingLeg));
        parts.push(HullRing::coated_part(0, 3, 0, MoldArchetype::PyramidApex, WedgeHeading::North, BlockMedium::RocketCamera, SurfaceCoat::Charcoal));
        for layer in 0..=9 {
            parts.push(HullRing::part(0, -3, layer, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::BoardingLadder));
        }
    }
}

/// `HullSection` stage adding the thermal bulkhead, `r = 2` matte-black aft hull, Layer 5 corner RCS, keel, and delta fins (`0` fields).
pub(super) struct DriveStage;

impl DriveStage {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HullSection for DriveStage {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, or) = (SurfaceCoat::Charcoal, SurfaceCoat::SafetyOrange);
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(HullRing::part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        for &(ox, oy, heading) in &[
            (-1, 0, WedgeHeading::East),
            (1, 0, WedgeHeading::West),
            (0, -1, WedgeHeading::South),
            (0, 1, WedgeHeading::North),
        ] {
            parts.push(HullRing::part(ox, oy, 3, MoldArchetype::FullCube, heading, BlockMedium::ThermalFin));
        }
        for layer in 1..=5 {
            let band = layer == 1 || layer == 5;
            let flank = if band { or } else { ch };
            for oy in -1..=1 {
                parts.push(HullRing::painted(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, flank));
                parts.push(HullRing::painted(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, flank));
            }
            for ox in -1..=1 {
                let front = if layer == 1 { or } else if ox == 0 { ch } else { flank };
                let rear = if band { or } else { ch };
                parts.push(HullRing::painted(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front));
                parts.push(HullRing::painted(ox, -2, layer, MoldArchetype::HullPlate, WedgeHeading::South, rear));
            }
            let ring = HullRing::new(layer, 2);
            if layer == 5 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, ch);
            }
        }
        let shoulder = HullRing::new(6, 2);
        shoulder.push_wedges(parts, MoldArchetype::RampWedge, ch, ch);
        shoulder.push_steep_corners(parts, ch);
        HullRing::new(6, 1).push_hollow_r1(parts, ch);

        parts.push(HullRing::painted(0, 3, 1, MoldArchetype::FullCube, WedgeHeading::South, ch));
        parts.push(HullRing::painted(0, 3, 2, MoldArchetype::FullCube, WedgeHeading::South, ch));
        parts.push(HullRing::painted(0, 3, 3, MoldArchetype::FullCube, WedgeHeading::South, or));
        parts.push(HullRing::painted(0, 3, 4, MoldArchetype::FullCube, WedgeHeading::South, ch));
        parts.push(HullRing::painted(0, 3, 5, MoldArchetype::RampWedge, WedgeHeading::South, ch));

        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(HullRing::painted(sign * 3, 0, 1, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 4, 0, 1, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 5, 0, 1, MoldArchetype::InvertedFinWedge, dir, or));
            parts.push(HullRing::painted(sign * 3, 0, 2, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 4, 0, 2, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 5, 0, 2, MoldArchetype::FinWedge, dir, or));
            parts.push(HullRing::painted(sign * 3, 0, 3, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 4, 0, 3, MoldArchetype::FinWedge, dir, ch));
            parts.push(HullRing::painted(sign * 3, 0, 4, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 3, 0, 5, MoldArchetype::FinWedge, dir, ch));
        }
    }
}

/// `HullSection` stage adding the pinched `r = 1` hourglass waist and flared `3×3` cabin deck (`0` fields).
pub(super) struct PinchedWaist;

impl PinchedWaist {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HullSection for PinchedWaist {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, sl, or) = (SurfaceCoat::Charcoal, SurfaceCoat::AlloySlate, SurfaceCoat::SafetyOrange);
        HullRing::new(7, 1).push_hollow_r1(parts, or);
        HullRing::new(8, 1).push_hollow_r1(parts, ch);
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(HullRing::painted(ox, oy, 9, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        let flare = HullRing::new(9, 2);
        flare.push_wedges(parts, MoldArchetype::InvertedWedge, ch, ch);
        flare.push_chamfers(parts, ch);
    }
}

/// `HullSection` stage adding the `3×3` cockpit, sideways CrashCouch, East console wall, Layer 14 RCS, and canards (`0` fields).
pub(super) struct TacticalCockpit;

impl TacticalCockpit {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HullSection for TacticalCockpit {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, or) = (SurfaceCoat::Charcoal, SurfaceCoat::SafetyOrange);
        parts.push(HullRing::part(0, 0, 10, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::CrashCouch));
        parts.push(HullRing::part(
            0, -2, 10, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::CockpitHatch,
        ));

        for layer in 10..=15 {
            let ring = HullRing::new(layer, 2);
            if layer == 15 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, ch);
            }
            for oy in -1..=1 {
                if layer == 11 {
                    let med = if oy == 0 { BlockMedium::FlightConsole } else { BlockMedium::CabinPanel };
                    parts.push(HullRing::part(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, med));
                } else {
                    let coat = if layer == 15 { or } else { ch };
                    parts.push(HullRing::painted(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, coat));
                }
                if layer == 13 && oy != 0 {
                    parts.push(HullRing::part(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, BlockMedium::CabinLight));
                } else {
                    let coat = if layer == 15 { or } else { ch };
                    parts.push(HullRing::painted(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, coat));
                }
            }
            for ox in -1..=1 {
                if ox == 0 && layer == 10 {
                    parts.push(HullRing::part(0, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::CabinCabinet));
                } else if ox == 0 && (11..=13).contains(&layer) {
                    parts.push(HullRing::part(0, 2, layer, MoldArchetype::FinPlate, WedgeHeading::North, BlockMedium::CabinCabinet));
                } else {
                    let front = if layer == 15 || (ox != 0 && layer == 12) { or } else { ch };
                    parts.push(HullRing::painted(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front));
                }
            }
        }
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(HullRing::painted(sign * 3, 0, 11, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 4, 0, 11, MoldArchetype::InvertedFinWedge, dir, or));
            parts.push(HullRing::painted(sign * 3, 0, 12, MoldArchetype::FinPlate, dir, ch));
            parts.push(HullRing::painted(sign * 4, 0, 12, MoldArchetype::FinWedge, dir, or));
            parts.push(HullRing::painted(sign * 3, 0, 13, MoldArchetype::FinWedge, dir, ch));
        }
    }
}

/// `HullSection` stage capping the hull with the orange V-chevron shoulder, optical nose camera, and stealth apex (`0` fields).
pub(super) struct StealthNose;

impl StealthNose {
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HullSection for StealthNose {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (ch, or) = (SurfaceCoat::Charcoal, SurfaceCoat::SafetyOrange);
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(HullRing::painted(ox, oy, 16, MoldArchetype::FullCube, WedgeHeading::North, ch));
            }
        }
        let lower_cap = HullRing::new(16, 2);
        lower_cap.push_wedges(parts, MoldArchetype::SteepLowerWedge, ch, or);
        lower_cap.push_steep_corners(parts, ch);

        HullRing::new(17, 2).push_wedges(parts, MoldArchetype::SteepUpperWedge, ch, ch);
        HullRing::new(17, 1).push_hollow_r1(parts, ch);
        HullRing::new(18, 1).push_hollow_r1(parts, ch);

        for (layer, arch) in [
            (19, MoldArchetype::SteepLowerWedge),
            (20, MoldArchetype::SteepUpperWedge),
        ] {
            parts.push(HullRing::painted(0, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, ch));
            parts.push(HullRing::painted(0, 1, layer, arch, WedgeHeading::South, ch));
            parts.push(HullRing::painted(0, -1, layer, arch, WedgeHeading::North, ch));
            parts.push(HullRing::painted(-1, 0, layer, arch, WedgeHeading::East, ch));
            parts.push(HullRing::painted(1, 0, layer, arch, WedgeHeading::West, ch));
            if layer == 19 {
                HullRing::new(layer, 1).push_steep_corners(parts, ch);
            }
        }
        parts.push(HullRing::coated_part(0, 0, 21, MoldArchetype::SteppedStair, WedgeHeading::North, BlockMedium::RocketCamera, ch));
    }
}
