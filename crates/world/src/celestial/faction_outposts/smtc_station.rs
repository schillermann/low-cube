use glam::{Quat, Vec3};
use crate::block::{BlockMedium, BlockMold, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::grid_body::GridBody;
use crate::relief::{CraftBlueprint, CraftIdentity, CraftPose, VehiclePart};
use crate::{DisplayTone, SignInscription};

/// Deterministic 64-bit entity identity (`"SMTC_TR1"`) for the SMTC Mars-Jupiter transit station.
pub const SMTC_STATION_CODE: u64 = 0x534D_5443_5F54_5231;

const WHITE: SurfaceCoat = SurfaceCoat::CeramicWhite;
const BLUE: SurfaceCoat = SurfaceCoat::HullBlue;
const SLATE: SurfaceCoat = SurfaceCoat::AlloySlate;
const CHARCOAL: SurfaceCoat = SurfaceCoat::Charcoal;
const AMBER: SurfaceCoat = SurfaceCoat::HazardYellow;

/// Commercial deep-space transit & mineral-depot station anchored between Mars and Jupiter (`0` fields).
#[derive(Clone, Copy, Debug, Default)]
pub struct SmtcTransitStationBlueprint;

impl SmtcTransitStationBlueprint {
    /// Primary constructor returning the stateless commercial station blueprint.
    pub const fn new() -> Self { Self }

    pub const fn identity() -> CraftIdentity {
        CraftIdentity::new(SMTC_STATION_CODE)
    }

    fn part(
        ox: i32,
        oy: i32,
        layer: i32,
        arch: MoldArchetype,
        heading: WedgeHeading,
        medium: BlockMedium,
        coat: SurfaceCoat,
    ) -> VehiclePart {
        let atom = BlockMold::atom_from_stamp([arch.code(), coat.pack_heading(heading), medium.code()]);
        VehiclePart::new((ox, oy), (layer as f32) * 0.5, atom)
    }

    pub fn craft(self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(640);
        let mut signs = Vec::with_capacity(4);
        self.emit_concourse(&mut parts);
        self.emit_eva_airlock(&mut parts, &mut signs);
        self.emit_depot_and_radiators(&mut parts, &mut signs);
        CraftBlueprint::new(Self::identity(), parts).with_signs(signs)
    }

    /// Anchors the commercial transit station at `origin` in the Mars-Jupiter deep-space frame.
    pub fn anchored_at(self, origin: Vec3) -> GridBody {
        let pose = CraftPose::parked(origin, Quat::IDENTITY, Vec3::Z);
        GridBody::orbital_anchor(self.craft(), pose)
    }

    fn emit_concourse(&self, parts: &mut Vec<VehiclePart>) {
        // Pressurized commercial transit concourse (x = -10..=10, z = -3..=3, layers -1..=5)
        for x in -10_i32..=10 {
            let stripe = x.rem_euclid(5) == 0;
            let trim = if stripe { AMBER } else { WHITE };
            for z in -2..=2 {
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::TitaniumHull, SLATE));
                parts.push(Self::part(x, z, 5, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::AlloyHull, trim));
            }
            for &sz in &[-3, 3] {
                let h = if sz < 0 { WedgeHeading::South } else { WedgeHeading::North };
                parts.push(Self::part(x, sz, -1, MoldArchetype::FullCube, h, BlockMedium::TitaniumHull, BLUE));
                parts.push(Self::part(x, sz, 5, MoldArchetype::FullCube, h, BlockMedium::AlloyHull, BLUE));
                for layer in 0..=4 {
                    let (med, coat) = if (1..=3).contains(&layer) && x.rem_euclid(3) != 0 {
                        (BlockMedium::ArmoredViewport, SurfaceCoat::Bare)
                    } else {
                        (BlockMedium::AlloyHull, if layer == 0 || layer == 4 { trim } else { SLATE })
                    };
                    parts.push(Self::part(x, sz, layer, MoldArchetype::HullPlate, h, med, coat));
                }
            }
            if x.rem_euclid(5) == 0 {
                parts.push(Self::part(x, 0, 4, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::CabinLight, SurfaceCoat::Bare));
            }
        }
        // Aft bulkhead at x = 11
        for z in -3..=3 {
            for layer in -1..=5 {
                parts.push(Self::part(11, z, layer, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::AlloyHull, BLUE));
            }
        }
    }

    fn emit_eva_airlock(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        // Bow bulkhead at x = -11 with central airlock door
        for z in -3..=3 {
            for layer in -1..=5 {
                if z == 0 && (0..=3).contains(&layer) {
                    continue;
                }
                parts.push(Self::part(-11, z, layer, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::AlloyHull, WHITE));
            }
        }
        parts.push(Self::part(-11, 0, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::West, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        for x in -13..=-12 {
            for z in -1..=1 {
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
                parts.push(Self::part(x, z, 4, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
            }
            for &sz in &[-2, 2] {
                let h = if sz < 0 { WedgeHeading::South } else { WedgeHeading::North };
                parts.push(Self::part(x, sz, 0, MoldArchetype::FullCube, h, BlockMedium::AirlockChamber, SurfaceCoat::Bare));
                for layer in 1..=3 {
                    parts.push(Self::part(x, sz, layer, MoldArchetype::HullPlate, h, BlockMedium::AlloyHull, AMBER));
                }
            }
        }
        parts.push(Self::part(-12, 0, 3, MoldArchetype::HullPlate, WedgeHeading::West, BlockMedium::CabinLight, SurfaceCoat::Bare));
        for z in -1..=1 {
            parts.push(Self::part(-14, z, -1, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
            parts.push(Self::part(-14, z, 4, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
        }
        for &sz in &[-1, 1] {
            for layer in 0..=3 {
                parts.push(Self::part(-14, sz, layer, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
            }
            parts.push(Self::part(-15, sz, 1, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::BoardingLadder, SurfaceCoat::Bare));
        }
        parts.push(Self::part(-14, 0, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::West, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        parts.push(Self::part(-14, 0, 5, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::LaserBeacon, SurfaceCoat::Bare));
        parts.push(Self::part(-12, -1, 2, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((-12, -1, 2), SignInscription::sanitized("SMTC AIRLOCK\nJOVIAN TRANSIT", DisplayTone::Amber)));
    }

    fn emit_depot_and_radiators(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        // Interior corporate trade/smelting/assembly consoles
        parts.push(Self::part(-5, -2, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::PhosphorConsole, SurfaceCoat::Bare));
        parts.push(Self::part(-4, -2, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CargoPod, AMBER));
        parts.push(Self::part(-3, -2, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CabinCabinet, WHITE));
        parts.push(Self::part(5, -2, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::ArcFurnace, SurfaceCoat::Bare));
        parts.push(Self::part(5, 2, 0, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::AssemblyBench, SurfaceCoat::Bare));
        parts.push(Self::part(10, 0, 2, MoldArchetype::HullPlate, WedgeHeading::West, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((10, 0, 2), SignInscription::sanitized("SMTC TRANSIT-01\nMARS-JUPITER", DisplayTone::Cyan)));
        // Aft propellant farm spine (x = 12..=18)
        for x in 12..=18 {
            parts.push(Self::part(x, 0, 2, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::TitaniumHull, SLATE));
            if x % 2 == 0 {
                for &(tz, ty) in &[(-2, 0), (2, 0), (-2, 4), (2, 4)] {
                    parts.push(Self::part(x, tz, ty, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::PropellantTank, AMBER));
                }
            }
        }
    }
}
