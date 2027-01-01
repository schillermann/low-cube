use glam::Vec3;
use voxel_prism::{BlockMedium, MoldArchetype, SurfaceCoat, WedgeHeading};
use world::{CraftBlueprint, VehiclePart};
use super::ring::{ChemicalSkirt, UnnHullRing, UnnSection, UnnStages};

/// `UnnSection` building the ultra-compact UNN orbital pod's direct heatshielded cabin floor deck (`0` fields).
struct OrbitalPodFloor;

impl OrbitalPodFloor {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for OrbitalPodFloor {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let ch = SurfaceCoat::Charcoal;
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::part(
                    ox,
                    oy,
                    1,
                    MoldArchetype::FullCube,
                    WedgeHeading::North,
                    BlockMedium::CarbonSilicate,
                ));
            }
        }
        let deck_ring = UnnHullRing::new(1, 2);
        deck_ring.push_walls(parts, MoldArchetype::FullCube, ch);
        deck_ring.push_chamfers(parts, ch);
    }
}

/// `UnnSection` building the 5-layer UNN orbital shuttle cabin with dual RCS rings and UN cobalt collar (`0` fields).
struct OrbitalPodCabin;

impl OrbitalPodCabin {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for OrbitalPodCabin {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, bl, sl) = (SurfaceCoat::CeramicWhite, SurfaceCoat::HullBlue, SurfaceCoat::AlloySlate);
        UnnHullRing::push_cockpit_interior(parts, 2, BlockMedium::UnnHatch);
        for layer in 2..=6 {
            let ring = UnnHullRing::new(layer, 2);
            let collar = layer == 5;
            let base = if layer == 2 { sl } else if collar { bl } else { wh };
            if layer == 2 || layer == 6 {
                ring.push_corner_rcs(parts);
            } else {
                ring.push_chamfers(parts, if collar { bl } else { sl });
            }
            for oy in -1..=1 {
                let side = if layer == 4 && oy == 0 { bl } else { base };
                if layer != 3 {
                    parts.push(UnnHullRing::coated(2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::East, side));
                }
                if !(layer == 5 && oy != 0) {
                    parts.push(UnnHullRing::coated(-2, oy, layer, MoldArchetype::HullPlate, WedgeHeading::West, side));
                }
            }
            for ox in -1..=1 {
                if ox == 0 && (2..=5).contains(&layer) {
                    continue;
                }
                if ox == 0 && layer == 6 {
                    parts.push(UnnHullRing::part(
                        0,
                        2,
                        layer,
                        MoldArchetype::FullCube,
                        WedgeHeading::North,
                        BlockMedium::ArmoredViewport,
                    ));
                } else {
                    parts.push(UnnHullRing::coated(ox, 2, layer, MoldArchetype::HullPlate, WedgeHeading::North, base));
                }
            }
        }
    }
}

/// `UnnSection` capping the orbital pod with a blunt tapered station-docking collar and optical nose camera (`0` fields).
struct OrbitalPodDockCap;

impl OrbitalPodDockCap {
    const fn new() -> Self {
        Self
    }
}

impl UnnSection for OrbitalPodDockCap {
    fn assemble(&self, parts: &mut Vec<VehiclePart>) {
        let (wh, sl, ch) = (SurfaceCoat::CeramicWhite, SurfaceCoat::AlloySlate, SurfaceCoat::Charcoal);
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(UnnHullRing::coated(ox, oy, 7, MoldArchetype::FullCube, WedgeHeading::North, wh));
            }
        }
        let shoulder = UnnHullRing::new(7, 2);
        shoulder.push_wedges(parts, MoldArchetype::RampWedge, wh, wh);
        shoulder.push_steep_corners(parts, sl);

        let collar = UnnHullRing::new(8, 1);
        collar.push_wedges(parts, MoldArchetype::RampWedge, ch, ch);
        collar.push_steep_corners(parts, sl);
        parts.push(UnnHullRing::coated_part(
            0,
            0,
            8,
            MoldArchetype::SteppedStair,
            WedgeHeading::North,
            BlockMedium::RocketCamera,
            ch,
        ));
    }
}

/// Built-in ultra-compact ~4.5 m UNN Orbital Pod station-docking shuttle (zero `TitaniumHull`) (`0` fields).
pub struct UnnOrbitalPodBlueprint;

impl UnnOrbitalPodBlueprint {
    pub const TITLE: &'static str = "UNN ORBITAL POD";

    /// Primary constructor initializing the compact UNN Orbital Pod blueprint.
    pub const fn new() -> Self {
        Self
    }

    /// Composes the 9-layer ceramic-white, UN-blue, and charcoal-collared UNN Orbital Pod via ordered `UnnSection` stages.
    pub fn craft(&self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(140);
        let skirt = ChemicalSkirt::new(1, SurfaceCoat::Charcoal);
        let floor = OrbitalPodFloor::new();
        let cabin = OrbitalPodCabin::new();
        let cap = OrbitalPodDockCap::new();
        let stages: [&dyn UnnSection; 4] = [&skirt, &floor, &cabin, &cap];
        UnnStages::new(&stages).assemble(&mut parts);
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }
}
