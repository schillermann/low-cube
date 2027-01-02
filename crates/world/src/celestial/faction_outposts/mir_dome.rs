use glam::{Quat, Vec3};
use crate::block::{BlockMedium, BlockMold, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::grid_body::GridBody;
use crate::relief::{CraftBlueprint, CraftIdentity, CraftPose, VehiclePart};
use crate::{DisplayTone, SignInscription};

/// Deterministic 64-bit entity identity (`"MIR_DOM1"`) for the Martian habitat dome.
pub const MIR_DOME_CODE: u64 = 0x4D49_525F_444F_4D31;

const RUST: SurfaceCoat = SurfaceCoat::MarsCrimson;
const SLATE: SurfaceCoat = SurfaceCoat::AlloySlate;
const WHITE: SurfaceCoat = SurfaceCoat::CeramicWhite;
const CHARCOAL: SurfaceCoat = SurfaceCoat::Charcoal;

/// Pressurized Martian habitat dome providing shelter, airlock, smelting, assembly, and cargo storage (`0` fields).
#[derive(Clone, Copy, Debug, Default)]
pub struct MirHabitatDomeBlueprint;

impl MirHabitatDomeBlueprint {
    /// Primary constructor returning the stateless dome blueprint.
    pub const fn new() -> Self { Self }

    pub const fn identity() -> CraftIdentity {
        CraftIdentity::new(MIR_DOME_CODE)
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
        self.emit_floor_and_dome(&mut parts);
        self.emit_airlock(&mut parts, &mut signs);
        self.emit_interior_stations(&mut parts, &mut signs);
        CraftBlueprint::new(Self::identity(), parts).with_signs(signs)
    }

    /// Anchors the habitat dome on Mars's `+Y` surface at `surface_origin`.
    pub fn anchored_at(self, surface_origin: Vec3) -> GridBody {
        let pose = CraftPose::parked(surface_origin, Quat::IDENTITY, Vec3::Z);
        GridBody::orbital_anchor(self.craft(), pose)
    }

    fn emit_floor_and_dome(&self, parts: &mut Vec<VehiclePart>) {
        // Pressurized circular foundation deck (radius 6 cells = 3.0 m)
        for x in -6..=6 {
            for z in -6..=6 {
                let r2 = x * x + z * z;
                if r2 > 38 {
                    continue;
                }
                let rim = r2 >= 26;
                let coat = if rim { RUST } else { SLATE };
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::TitaniumHull, coat));
            }
        }
        // Stepped geodesic dome shell (layers 0..=6) with armored viewports & crimson ribs
        for layer in 0..=6 {
            let (outer_r2, inner_r2) = match layer {
                0..=2 => (38, 25),
                3..=4 => (29, 17),
                5 => (18, 9),
                _ => (10, -1),
            };
            for x in -6_i32..=6 {
                for z in -6_i32..=6 {
                    let r2 = x * x + z * z;
                    if r2 > outer_r2 || r2 <= inner_r2 {
                        continue;
                    }
                    // South airlock doorway opening at x in -1..=1, z == 6, layers 0..=3
                    if z >= 5 && x.abs() <= 1 && layer <= 3 {
                        continue;
                    }
                    let rib = x == 0 || z == 0 || layer == 0;
                    let (med, coat) = if rib {
                        (BlockMedium::AlloyHull, if layer == 0 { RUST } else { WHITE })
                    } else {
                        (BlockMedium::ArmoredViewport, SurfaceCoat::Bare)
                    };
                    parts.push(Self::part(x, z, layer, MoldArchetype::FullCube, WedgeHeading::North, med, coat));
                }
            }
        }
        // Overhead dome illumination
        for &(lx, lz) in &[(-2, 0), (2, 0), (0, -2)] {
            parts.push(Self::part(lx, lz, 5, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::CabinLight, SurfaceCoat::Bare));
        }
    }

    fn emit_airlock(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        // South EVA airlock vestibule (z = 7..=9, inner hatch at doorway z = 6)
        for z in 7..=9 {
            for x in -2..=2 {
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, CHARCOAL));
                parts.push(Self::part(x, z, 4, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, RUST));
            }
            for &sx in &[-2, 2] {
                let h = if sx < 0 { WedgeHeading::West } else { WedgeHeading::East };
                let med = if z == 7 { BlockMedium::AirlockChamber } else { BlockMedium::AlloyHull };
                parts.push(Self::part(sx, z, 0, MoldArchetype::FullCube, h, med, RUST));
                for layer in 1..=3 {
                    parts.push(Self::part(sx, z, layer, MoldArchetype::FullCube, h, BlockMedium::AlloyHull, CHARCOAL));
                }
            }
        }
        parts.push(Self::part(0, 6, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        parts.push(Self::part(0, 9, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        parts.push(Self::part(0, 7, 3, MoldArchetype::HullPlate, WedgeHeading::South, BlockMedium::CabinLight, SurfaceCoat::Bare));
        parts.push(Self::part(0, 9, 5, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::LaserBeacon, SurfaceCoat::Bare));
        parts.push(Self::part(-1, 7, 2, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((-1, 7, 2), SignInscription::sanitized("MIR AIRLOCK 01\nMARS SURFACE", DisplayTone::Amber)));
    }

    fn emit_interior_stations(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        // Everything a Martian settler needs inside the dome: console, cargo pods, fabrication & smelting, propellant
        parts.push(Self::part(0, -4, 0, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::PhosphorConsole, SurfaceCoat::Bare));
        parts.push(Self::part(-2, -4, 0, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CargoPod, RUST));
        parts.push(Self::part(2, -4, 0, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::CabinCabinet, WHITE));
        parts.push(Self::part(-4, -1, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::ArcFurnace, SurfaceCoat::Bare));
        parts.push(Self::part(4, -1, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::AssemblyBench, SurfaceCoat::Bare));
        parts.push(Self::part(-4, 2, 0, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::PropellantTank, WHITE));
        parts.push(Self::part(4, 2, 0, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::PropellantTank, RUST));
        parts.push(Self::part(0, -5, 2, MoldArchetype::HullPlate, WedgeHeading::South, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((0, -5, 2), SignInscription::sanitized("MIR DOM-01\nMARS HABITAT", DisplayTone::Amber)));
    }
}
