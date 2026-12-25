use glam::Vec3;
use crate::block::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::relief::vehicle_assembly::VehiclePart;
use super::super::CraftBlueprint;
use super::ring::{UnnHullRing, UnnSection, UnnStages};

/// `UnnSection` mounting Variant D's 5-bell chemical cluster, diagonal landing struts, belly optic, and ladder (`0` fields).
struct VanguardSkirt;

impl VanguardSkirt {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for VanguardSkirt {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        UnnHullRing::push_chemical_skirt(parts, 7);
    }
}

/// `UnnSection` building Variant D's compact armored UNN aft bay with matte charcoal skirt, cobalt band, and strut pods (`0` fields).
struct VanguardHull;

impl VanguardHull {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for VanguardHull {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, bl, sl, ch) = (
            SurfaceCoat::CeramicWhite,
            SurfaceCoat::HullBlue,
            SurfaceCoat::AlloySlate,
            SurfaceCoat::Charcoal,
        );
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
                parts.push(UnnHullRing::coated(ox, oy, 7, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        for layer in 1..=7 {
            let hull_coat = match layer {
                1 | 2 => ch,
                4 | 5 => bl,
                _ => wh,
            };
            let corner_coat = if layer <= 2 { ch } else if layer == 4 || layer == 5 { bl } else { sl };
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, hull_coat));
                parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, hull_coat));
            }
            for ox in -1..=1 {
                parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, hull_coat));
                parts.push(UnnHullRing::coated(ox, -2, layer, MoldArchetype::HullPlate, WedgeHeading::South, hull_coat));
            }
            let ring = UnnHullRing::new(layer, 2);
            if layer == 5 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, corner_coat);
            }
        }
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(UnnHullRing::coated(sign * 3, 0, 1, MoldArchetype::FinPlate, dir, sl));
            parts.push(UnnHullRing::coated(sign * 3, 0, 2, MoldArchetype::FinPlate, dir, sl));
            parts.push(UnnHullRing::coated(sign * 3, 0, 3, MoldArchetype::FinWedge, dir, wh));
            parts.push(UnnHullRing::coated(sign * 3, 0, 6, MoldArchetype::InvertedFinWedge, dir, sl));
            parts.push(UnnHullRing::coated(sign * 3, 0, 7, MoldArchetype::FinPlate, dir, wh));
            parts.push(UnnHullRing::coated(sign * 3, 0, 8, MoldArchetype::FinWedge, dir, sl));
        }
    }
}

/// `UnnSection` building Variant D's `3×3` UNN bridge deck with double cobalt stripe and armored slit visor (`0` fields).
struct VanguardBridge;

impl VanguardBridge {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for VanguardBridge {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, bl, sl) = (SurfaceCoat::CeramicWhite, SurfaceCoat::HullBlue, SurfaceCoat::AlloySlate);
        UnnHullRing::push_cockpit_interior(parts, 8);
        for layer in 8..=12 {
            let ring = UnnHullRing::new(layer, 2);
            let band = layer == 10 || layer == 11;
            let wall = if band { bl } else { wh };
            if layer == 12 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, if band { bl } else { sl });
            }
            for oy in -1..=1 {
                if layer != 9 {
                    parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, wall));
                }
                if !(layer == 11 && oy != 0) {
                    parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, wall));
                }
            }
            for ox in -1..=1 {
                if ox == 0 && (8..=11).contains(&layer) {
                    continue;
                }
                if ox == 0 && layer == 12 {
                    parts.push(UnnHullRing::part(0, 2, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
                } else {
                    parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, wall));
                }
            }
        }
    }
}

/// `UnnSection` capping Variant D with a ceramic-white shoulder and dark charcoal armored heatshield nose (`0` fields).
struct VanguardNose;

impl VanguardNose {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for VanguardNose {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, sl, ch) = (SurfaceCoat::CeramicWhite, SurfaceCoat::AlloySlate, SurfaceCoat::Charcoal);
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 13, MoldArchetype::FullCube, WedgeHeading::North, wh));
            }
        }
        let lower_cap = UnnHullRing::new(13, 2);
        lower_cap.push_wedges(parts, MoldArchetype::SteepLowerWedge, wh, wh);
        lower_cap.push_steep_corners(parts, sl);

        UnnHullRing::new(14, 2).push_wedges(parts, MoldArchetype::SteepUpperWedge, wh, wh);
        UnnHullRing::new(14, 1).push_hollow_r1(parts, wh, wh);

        for (layer, arch) in [(15, MoldArchetype::SteepLowerWedge), (16, MoldArchetype::SteepUpperWedge)] {
            parts.push(UnnHullRing::coated(0, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, ch));
            parts.push(UnnHullRing::coated(0, 1, layer, arch, WedgeHeading::South, ch));
            parts.push(UnnHullRing::coated(0, -1, layer, arch, WedgeHeading::North, ch));
            parts.push(UnnHullRing::coated(-1, 0, layer, arch, WedgeHeading::East, ch));
            parts.push(UnnHullRing::coated(1, 0, layer, arch, WedgeHeading::West, ch));
            if layer == 15 {
                UnnHullRing::new(layer, 1).push_steep_corners(parts, ch);
            }
        }
        parts.push(UnnHullRing::part(0, 0, 17, MoldArchetype::SteppedStair, WedgeHeading::North, BlockMedium::RocketCamera));
    }
}

/// Built-in Earth-native ~9.5 m UNN Vanguard chemical lander (Variant D, zero `TitaniumHull`) (`0` fields).
pub struct UnnVanguardBlueprint;

impl UnnVanguardBlueprint {
    pub const TITLE: &'static str = "UNN VANGUARD";

    /// Primary constructor initializing the UNN Vanguard Earth lander blueprint.
    pub const fn new() -> Self {
        Self
    }

    /// Composes the ceramic-white, UN-blue, and charcoal-capped 18-layer UNN Vanguard lander via ordered `UnnSection` stages.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(280);
        let skirt = VanguardSkirt::new();
        let hull = VanguardHull::new();
        let bridge = VanguardBridge::new();
        let nose = VanguardNose::new();
        let stages: [&dyn UnnSection; 4] = [&skirt, &hull, &bridge, &nose];
        UnnStages::new(&stages).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}
