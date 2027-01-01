use glam::Vec3;
use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{CraftBlueprint, VehiclePart};
use super::ring::{ChemicalSkirt, UnnHullRing, UnnSection, UnnStages};

/// `UnnSection` building the compact UNN starter lower drive bay, charcoal thermal skirt, and armored bulkhead deck (`0` fields).
struct StarterDriveBay;

impl StarterDriveBay {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for StarterDriveBay {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (sl, ch) = (SurfaceCoat::AlloySlate, SurfaceCoat::Charcoal);
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::part(ox, oy, 1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CarbonSilicate));
            }
        }
        let lower = UnnHullRing::new(1, 2);
        lower.push_walls(parts, MoldArchetype::HullPlate, ch);
        lower.push_chamfers(parts, ch);

        let rcs_ring = UnnHullRing::new(2, 2);
        rcs_ring.push_walls(parts, MoldArchetype::HullPlate, sl);
        rcs_ring.push_corner_rcs(parts);

        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 3, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        let deck_ring = UnnHullRing::new(3, 2);
        deck_ring.push_walls(parts, MoldArchetype::FullCube, sl);
        deck_ring.push_chamfers(parts, ch);
    }
}

/// `UnnSection` building the ceramic-white `3×3` UNN starter crew cabin with cobalt identification band and slate collar (`0` fields).
struct StarterCabin;

impl StarterCabin {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for StarterCabin {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, bl, sl) = (SurfaceCoat::CeramicWhite, SurfaceCoat::HullBlue, SurfaceCoat::AlloySlate);
        UnnHullRing::push_cockpit_interior(parts, 4, BlockMedium::UnnHatch);
        for layer in 4..=8 {
            let ring = UnnHullRing::new(layer, 2);
            let band = layer == 6;
            let wall = if band { bl } else if layer == 8 { sl } else { wh };
            if layer == 8 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, if band { bl } else { sl });
            }
            for oy in -1..=1 {
                let side = if layer == 5 && oy == 0 { bl } else { wall };
                if layer != 5 {
                    parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, side));
                }
                if !(layer == 7 && oy != 0) {
                    parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, side));
                }
            }
            for ox in -1..=1 {
                if ox == 0 && (4..=7).contains(&layer) {
                    continue;
                }
                if ox == 0 && layer == 8 {
                    parts.push(UnnHullRing::part(0, 2, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
                } else {
                    parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, wall));
                }
            }
        }
    }
}

/// `UnnSection` capping the UNN starter with a blunt stepped armored charcoal nose bulkhead and optical nose camera (`0` fields).
struct StarterArmoredNose;

impl StarterArmoredNose {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for StarterArmoredNose {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, bl, sl, ch) = (
            SurfaceCoat::CeramicWhite,
            SurfaceCoat::HullBlue,
            SurfaceCoat::AlloySlate,
            SurfaceCoat::Charcoal,
        );
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 9, MoldArchetype::FullCube, WedgeHeading::North, wh));
            }
        }
        let shoulder = UnnHullRing::new(9, 2);
        shoulder.push_wedges(parts, MoldArchetype::RampWedge, wh, wh);
        shoulder.push_steep_corners(parts, sl);

        parts.push(UnnHullRing::coated(0, 0, 10, MoldArchetype::FullCube, WedgeHeading::North, ch));
        UnnHullRing::new(10, 1).push_hollow_r1(parts, ch, bl);

        let cap = UnnHullRing::new(11, 1);
        cap.push_wedges(parts, MoldArchetype::RampWedge, ch, ch);
        cap.push_steep_corners(parts, sl);
        parts.push(UnnHullRing::coated_part(0, 0, 11, MoldArchetype::SteppedStair, WedgeHeading::North, BlockMedium::RocketCamera, ch));
    }
}

/// Built-in compact ~6.0 m UNN Expanse-style `AlloyHull` Earth starter rocket blueprint (`0` fields).
pub struct EarthCapsuleBlueprint;

impl EarthCapsuleBlueprint {
    pub const TITLE: &'static str = "EARTH STARTER";

    /// Primary constructor initializing the compact UNN Earth starter rocket blueprint.
    pub const fn new() -> Self {
        Self
    }

    /// Composes the 12-layer ceramic-white, UN-blue, slate, and charcoal-armored UNN starter rocket via ordered `UnnSection` stages.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(200);
        let skirt = ChemicalSkirt::new(3, SurfaceCoat::Charcoal);
        let bay = StarterDriveBay::new();
        let cabin = StarterCabin::new();
        let nose = StarterArmoredNose::new();
        let stages: [&dyn UnnSection; 4] = [&skirt, &bay, &cabin, &nose];
        UnnStages::new(&stages).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}
