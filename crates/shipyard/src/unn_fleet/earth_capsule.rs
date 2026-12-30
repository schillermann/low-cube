use glam::Vec3;
use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{CraftBlueprint, VehiclePart};
use super::ring::{ChemicalSkirt, UnnHullRing, UnnSection, UnnStages};

/// `UnnSection` building the compact unpainted Earth prototype lower tank bay, belly heatshield, fins, and solid cabin floor (`0` fields).
struct PrototypeTankBay;

impl PrototypeTankBay {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for PrototypeTankBay {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let bare = SurfaceCoat::Bare;
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        for layer in 1..=2 {
            let ring = UnnHullRing::new(layer, 2);
            ring.push_walls(parts, MoldArchetype::HullPlate, bare);
            if layer == 2 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, bare);
            }
        }
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(UnnHullRing::coated(sign * 3, 0, 1, MoldArchetype::FinPlate, dir, bare));
            parts.push(UnnHullRing::coated(sign * 3, 0, 2, MoldArchetype::FinWedge, dir, bare));
        }
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 3, MoldArchetype::FullCube, WedgeHeading::North, bare));
            }
        }
        let deck_ring = UnnHullRing::new(3, 2);
        deck_ring.push_walls(parts, MoldArchetype::FullCube, bare);
        deck_ring.push_chamfers(parts, bare);
    }
}

/// `UnnSection` building the bare-alloy `3×3` Earth prototype crew capsule with CrashCouch, FlightConsole, locker, and viewport (`0` fields).
struct PrototypeCabin;

impl PrototypeCabin {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for PrototypeCabin {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let bare = SurfaceCoat::Bare;
        UnnHullRing::push_cockpit_interior(parts, 4, BlockMedium::CommercialHatch);
        for layer in 4..=9 {
            let ring = UnnHullRing::new(layer, 2);
            if layer == 9 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, bare);
            }
            for oy in -1..=1 {
                if layer != 5 {
                    parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, bare));
                }
                if !(layer == 7 && oy != 0) {
                    parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, bare));
                }
            }
            for ox in -1..=1 {
                if ox == 0 && (4..=7).contains(&layer) {
                    continue;
                }
                if ox == 0 && layer == 8 {
                    parts.push(UnnHullRing::part(0, 2, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
                } else {
                    parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, bare));
                }
            }
        }
    }
}

/// `UnnSection` capping the Earth prototype with a bare-alloy tapered nose cone and unpainted nose camera (`0` fields).
struct PrototypeNose;

impl PrototypeNose {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for PrototypeNose {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let bare = SurfaceCoat::Bare;
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 10, MoldArchetype::FullCube, WedgeHeading::North, bare));
            }
        }
        let lower_cap = UnnHullRing::new(10, 2);
        lower_cap.push_wedges(parts, MoldArchetype::SteepLowerWedge, bare, bare);
        lower_cap.push_steep_corners(parts, bare);

        UnnHullRing::new(11, 2).push_wedges(parts, MoldArchetype::SteepUpperWedge, bare, bare);
        UnnHullRing::new(11, 1).push_hollow_r1(parts, bare, bare);

        for (layer, arch) in [(12, MoldArchetype::SteepLowerWedge), (13, MoldArchetype::SteepUpperWedge)] {
            parts.push(UnnHullRing::coated(0, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, bare));
            parts.push(UnnHullRing::coated(0, 1, layer, arch, WedgeHeading::South, bare));
            parts.push(UnnHullRing::coated(0, -1, layer, arch, WedgeHeading::North, bare));
            parts.push(UnnHullRing::coated(-1, 0, layer, arch, WedgeHeading::East, bare));
            parts.push(UnnHullRing::coated(1, 0, layer, arch, WedgeHeading::West, bare));
            if layer == 12 {
                UnnHullRing::new(layer, 1).push_steep_corners(parts, bare);
            }
        }
        parts.push(UnnHullRing::coated_part(0, 0, 14, MoldArchetype::SteppedStair, WedgeHeading::North, BlockMedium::RocketCamera, bare));
    }
}

/// Built-in compact ~7.0 m unpainted Earth-native `AlloyHull` starter rocket blueprint ready to coat (`0` fields).
pub struct EarthCapsuleBlueprint;

impl EarthCapsuleBlueprint {
    pub const TITLE: &'static str = "EARTH STARTER";

    /// Primary constructor initializing the compact unpainted Earth starter rocket blueprint.
    pub const fn new() -> Self {
        Self
    }

    /// Composes the 14-layer unpainted bare-alloy Earth starter capsule via ordered `UnnSection` stages.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(210);
        let skirt = ChemicalSkirt::new(3, SurfaceCoat::Bare);
        let bay = PrototypeTankBay::new();
        let cabin = PrototypeCabin::new();
        let nose = PrototypeNose::new();
        let stages: [&dyn UnnSection; 4] = [&skirt, &bay, &cabin, &nose];
        UnnStages::new(&stages).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}
