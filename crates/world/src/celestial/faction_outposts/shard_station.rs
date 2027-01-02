use glam::{Quat, Vec3};
use crate::block::{BlockMedium, BlockMold, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::grid_body::GridBody;
use crate::relief::{CraftBlueprint, CraftIdentity, CraftPose, VehiclePart};
use crate::{DisplayTone, SignInscription};

/// Deterministic 64-bit entity identity (`"SHRD_ST1"`) for the SHARD asteroid station on Ceres.
pub const SHARD_STATION_CODE: u64 = 0x5348_5244_5F53_5431;

const CHARCOAL: SurfaceCoat = SurfaceCoat::Charcoal;
const SLATE: SurfaceCoat = SurfaceCoat::AlloySlate;
const AMBER: SurfaceCoat = SurfaceCoat::SafetyOrange;

/// Rugged rock-bolted SHARD asteroid station anchored on Ceres (`0` fields).
#[derive(Clone, Copy, Debug, Default)]
pub struct ShardAsteroidStationBlueprint;

impl ShardAsteroidStationBlueprint {
    /// Primary constructor returning the stateless asteroid station blueprint.
    pub const fn new() -> Self { Self }

    pub const fn identity() -> CraftIdentity {
        CraftIdentity::new(SHARD_STATION_CODE)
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
        let mut parts = Vec::with_capacity(512);
        let mut signs = Vec::with_capacity(4);
        self.emit_habitation_module(&mut parts);
        self.emit_airlock_and_pad(&mut parts, &mut signs);
        self.emit_workshop_interior(&mut parts, &mut signs);
        CraftBlueprint::new(Self::identity(), parts).with_signs(signs)
    }

    /// Anchors the asteroid station onto Ceres's `+Y` surface at `surface_origin`.
    pub fn anchored_at(self, surface_origin: Vec3) -> GridBody {
        let pose = CraftPose::parked(surface_origin, Quat::IDENTITY, Vec3::Z);
        GridBody::orbital_anchor(self.craft(), pose)
    }

    fn emit_habitation_module(&self, parts: &mut Vec<VehiclePart>) {
        // Armored rectangular asteroid habitat hull (x = -6..=6, z = -4..=4, layers -1..=4)
        for x in -6_i32..=6 {
            for z in -4_i32..=4 {
                let edge = x.abs() == 6 || z.abs() == 4;
                let floor_coat = if edge { AMBER } else { CHARCOAL };
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::TitaniumHull, floor_coat));
                parts.push(Self::part(x, z, 4, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::AlloyHull, if x % 3 == 0 { AMBER } else { SLATE }));
            }
            for &sz in &[-4, 4] {
                let h = if sz < 0 { WedgeHeading::South } else { WedgeHeading::North };
                for layer in 0..=3 {
                    if sz == 4 && x.abs() <= 1 && layer <= 2 {
                        continue;
                    }
                    let (med, coat) = if (1..=2).contains(&layer) && x.abs() <= 4 && x % 2 != 0 {
                        (BlockMedium::ArmoredViewport, SurfaceCoat::Bare)
                    } else {
                        (BlockMedium::TitaniumHull, if layer == 0 { AMBER } else { CHARCOAL })
                    };
                    parts.push(Self::part(x, sz, layer, MoldArchetype::FullCube, h, med, coat));
                }
            }
        }
        for &sx in &[-6, 6] {
            let h = if sx < 0 { WedgeHeading::West } else { WedgeHeading::East };
            for z in -3..=3 {
                for layer in 0..=3 {
                    parts.push(Self::part(sx, z, layer, MoldArchetype::FullCube, h, BlockMedium::TitaniumHull, SLATE));
                }
            }
        }
        for &lx in &[-3, 0, 3] {
            parts.push(Self::part(lx, 0, 3, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::CabinLight, SurfaceCoat::Bare));
        }
    }

    fn emit_airlock_and_pad(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        // South EVA airlock opening onto a rock-bolted asteroid landing pad
        for z in 5..=7 {
            for x in -2..=2 {
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, CHARCOAL));
                parts.push(Self::part(x, z, 3, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, AMBER));
            }
            for &sx in &[-2, 2] {
                let h = if sx < 0 { WedgeHeading::West } else { WedgeHeading::East };
                let med = if z == 6 { BlockMedium::AirlockChamber } else { BlockMedium::TitaniumHull };
                parts.push(Self::part(sx, z, 0, MoldArchetype::FullCube, h, med, CHARCOAL));
                for layer in 1..=2 {
                    parts.push(Self::part(sx, z, layer, MoldArchetype::FullCube, h, BlockMedium::TitaniumHull, SLATE));
                }
            }
        }
        parts.push(Self::part(0, 5, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::BelterHatch, SurfaceCoat::Bare));
        parts.push(Self::part(0, 7, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::BelterHatch, SurfaceCoat::Bare));
        parts.push(Self::part(0, 6, 2, MoldArchetype::HullPlate, WedgeHeading::South, BlockMedium::CabinLight, SurfaceCoat::Bare));
        parts.push(Self::part(0, 7, 4, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::LaserBeacon, SurfaceCoat::Bare));
        // External asteroid pad apron
        for x in -4_i32..=4 {
            for z in 8_i32..=11 {
                let coat = if x.abs() == 4 || z == 11 { AMBER } else { SLATE };
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::AlloyHull, coat));
            }
        }
        parts.push(Self::part(-1, 6, 1, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((-1, 6, 1), SignInscription::sanitized("SHARD AIRLOCK\nCERES VACUUM", DisplayTone::Amber)));
    }

    fn emit_workshop_interior(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        parts.push(Self::part(0, -3, 0, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::PhosphorConsole, SurfaceCoat::Bare));
        parts.push(Self::part(-2, -3, 0, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CargoPod, AMBER));
        parts.push(Self::part(2, -3, 0, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CabinCabinet, CHARCOAL));
        parts.push(Self::part(-4, -1, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::ArcFurnace, SurfaceCoat::Bare));
        parts.push(Self::part(4, -1, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::AssemblyBench, SurfaceCoat::Bare));
        parts.push(Self::part(-4, 2, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::PropellantTank, AMBER));
        parts.push(Self::part(4, 2, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::PropellantTank, SLATE));
        parts.push(Self::part(0, -3, 2, MoldArchetype::HullPlate, WedgeHeading::South, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((0, -3, 2), SignInscription::sanitized("SHARD ROCK-01\nCERES STATION", DisplayTone::Amber)));
    }
}
