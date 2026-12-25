use glam::Vec3;
use crate::block::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::relief::vehicle_assembly::VehiclePart;
use super::super::CraftBlueprint;
use super::ring::{UnnHullRing, UnnSection, UnnStages};

/// `UnnSection` mounting Variant A's 5-bell chemical cluster, diagonal landing struts, belly optic, and ladder (`0` fields).
struct AscentPodSkirt;

impl AscentPodSkirt {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for AscentPodSkirt {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        UnnHullRing::push_chemical_skirt(parts, 8);
    }
}

/// `UnnSection` building Variant A's lower UNN industrial drive stage and dark pinched interstage waist (`0` fields).
struct AscentPodStage;

impl AscentPodStage {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for AscentPodStage {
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
            }
        }
        for layer in 1..=5 {
            let base = if layer == 1 { ch } else if layer == 5 { sl } else { wh };
            for oy in -1..=1 {
                let side = if layer > 1 && oy == 0 { bl } else { base };
                parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, side));
                parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, side));
            }
            for ox in -1..=1 {
                let front = if layer > 1 && ox == 0 { bl } else { base };
                parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front));
                parts.push(UnnHullRing::coated(ox, -2, layer, MoldArchetype::HullPlate, WedgeHeading::South, base));
            }
            let ring = UnnHullRing::new(layer, 2);
            if layer == 5 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, if layer == 1 { ch } else { sl });
            }
        }
        for &(sign, dir) in &[(-1, WedgeHeading::East), (1, WedgeHeading::West)] {
            parts.push(UnnHullRing::coated(sign * 3, 0, 1, MoldArchetype::FinPlate, dir, wh));
            parts.push(UnnHullRing::coated(sign * 3, 0, 2, MoldArchetype::FinWedge, dir, sl));
        }
        let taper = UnnHullRing::new(6, 2);
        taper.push_wedges(parts, MoldArchetype::RampWedge, ch, ch);
        taper.push_steep_corners(parts, ch);
        UnnHullRing::new(6, 1).push_hollow_r1(parts, ch, ch);
        UnnHullRing::new(7, 1).push_hollow_r1(parts, ch, bl);

        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 8, MoldArchetype::FullCube, WedgeHeading::North, sl));
            }
        }
        let flare = UnnHullRing::new(8, 2);
        flare.push_wedges(parts, MoldArchetype::InvertedWedge, ch, ch);
        flare.push_chamfers(parts, ch);
    }
}

/// `UnnSection` building Variant A's ceramic-white `3×3` UNN crew pod with bold cobalt upper collar and vertical stripe (`0` fields).
struct AscentPodCabin;

impl AscentPodCabin {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for AscentPodCabin {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, bl, sl) = (SurfaceCoat::CeramicWhite, SurfaceCoat::HullBlue, SurfaceCoat::AlloySlate);
        UnnHullRing::push_cockpit_interior(parts, 9);
        for layer in 9..=13 {
            let ring = UnnHullRing::new(layer, 2);
            let collar = layer == 12;
            if layer == 13 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, if collar { bl } else { sl });
            }
            for oy in -1..=1 {
                let side = if collar || oy == 0 { bl } else { wh };
                if layer != 10 {
                    parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, side));
                }
                if !(layer == 12 && oy != 0) {
                    parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, side));
                }
            }
            for ox in -1..=1 {
                if ox == 0 && (9..=12).contains(&layer) {
                    continue;
                }
                if ox == 0 && layer == 13 {
                    parts.push(UnnHullRing::part(0, 2, layer, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArmoredViewport));
                } else {
                    let front = if collar { bl } else { wh };
                    parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, front));
                }
            }
        }
    }
}

/// `UnnSection` capping Variant A with its tall ceramic-white ogive nose cone and optical nose camera (`0` fields).
struct AscentPodNose;

impl AscentPodNose {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for AscentPodNose {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, bl, sl) = (SurfaceCoat::CeramicWhite, SurfaceCoat::HullBlue, SurfaceCoat::AlloySlate);
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 14, MoldArchetype::FullCube, WedgeHeading::North, wh));
            }
        }
        let lower_cap = UnnHullRing::new(14, 2);
        lower_cap.push_wedges(parts, MoldArchetype::SteepLowerWedge, wh, wh);
        lower_cap.push_steep_corners(parts, sl);

        UnnHullRing::new(15, 2).push_wedges(parts, MoldArchetype::SteepUpperWedge, wh, wh);
        UnnHullRing::new(15, 1).push_hollow_r1(parts, wh, bl);
        UnnHullRing::new(16, 1).push_hollow_r1(parts, wh, wh);

        for (layer, arch) in [(17, MoldArchetype::SteepLowerWedge), (18, MoldArchetype::SteepUpperWedge)] {
            parts.push(UnnHullRing::coated(0, 0, layer, MoldArchetype::FullCube, WedgeHeading::North, wh));
            parts.push(UnnHullRing::coated(0, 1, layer, arch, WedgeHeading::South, wh));
            parts.push(UnnHullRing::coated(0, -1, layer, arch, WedgeHeading::North, wh));
            parts.push(UnnHullRing::coated(-1, 0, layer, arch, WedgeHeading::East, wh));
            parts.push(UnnHullRing::coated(1, 0, layer, arch, WedgeHeading::West, wh));
            if layer == 17 {
                UnnHullRing::new(layer, 1).push_steep_corners(parts, sl);
            }
        }
        parts.push(UnnHullRing::part(0, 0, 19, MoldArchetype::SteppedStair, WedgeHeading::North, BlockMedium::RocketCamera));
    }
}

/// Built-in Earth-native ~10.8 m UNN Ascent Pod chemical rocket (Variant A, zero `TitaniumHull`) (`0` fields).
pub struct UnnAscentPodBlueprint;

impl UnnAscentPodBlueprint {
    pub const TITLE: &'static str = "UNN ASCENT POD";

    /// Primary constructor initializing the UNN Ascent Pod Earth blueprint.
    pub const fn new() -> Self {
        Self
    }

    /// Composes the ceramic-white, pinched-waist, cobalt-striped 20-layer UNN Ascent Pod via ordered `UnnSection` stages.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(320);
        let skirt = AscentPodSkirt::new();
        let stage = AscentPodStage::new();
        let cabin = AscentPodCabin::new();
        let nose = AscentPodNose::new();
        let stages: [&dyn UnnSection; 4] = [&skirt, &stage, &cabin, &nose];
        UnnStages::new(&stages).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}
