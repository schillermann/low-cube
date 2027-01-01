use crate::block::{BlockMedium, BlockMold, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::relief::VehiclePart;
use crate::{DisplayTone, SignInscription};

const WHITE: SurfaceCoat = SurfaceCoat::CeramicWhite;
const BLUE: SurfaceCoat = SurfaceCoat::HullBlue;
const SLATE: SurfaceCoat = SurfaceCoat::AlloySlate;
const CHARCOAL: SurfaceCoat = SurfaceCoat::Charcoal;

/// Grid X-cell centers of the 5 port/starboard gate pairs (`10.0 m` center-to-center spacing).
pub(super) const GATE_X_CELLS: [i32; 5] = [-40, -20, 0, 20, 40];

/// Pressurized central concourse spine running from `x = -46` to `x = 46` (`0` fields).
pub(super) struct StationSpine;

impl StationSpine {
    pub(super) const fn new() -> Self { Self }

    pub(super) fn part(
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

    pub(super) fn emit(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        self.emit_corridor_shell(parts);
        self.emit_bow_eva_airlock(parts, signs);
        self.emit_concourse_interior(parts, signs);
    }

    fn emit_corridor_shell(&self, parts: &mut Vec<VehiclePart>) {
        for x in -46..=46 {
            let gate_opening = GATE_X_CELLS.iter().any(|&gx| (x - gx).abs() <= 1);
            let stripe = x.rem_euclid(10) == 0;
            let hull_coat = if stripe { BLUE } else { WHITE };
            for z in -2..=2 {
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::AlloyHull, SLATE));
                let roof_coat = if z.abs() == 2 { BLUE } else { hull_coat };
                parts.push(Self::part(x, z, 5, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::AlloyHull, roof_coat));
            }
            for &side_z in &[-3, 3] {
                let heading = if side_z < 0 { WedgeHeading::South } else { WedgeHeading::North };
                parts.push(Self::part(x, side_z, -1, MoldArchetype::FullCube, heading, BlockMedium::AlloyHull, hull_coat));
                parts.push(Self::part(x, side_z, 5, MoldArchetype::FullCube, heading, BlockMedium::AlloyHull, BLUE));
                if gate_opening {
                    parts.push(Self::part(x, side_z, 4, MoldArchetype::HullPlate, heading, BlockMedium::AlloyHull, BLUE));
                    continue;
                }
                for layer in 0..=4 {
                    let (med, coat) = if (1..=3).contains(&layer) && x.rem_euclid(4) != 0 {
                        (BlockMedium::ArmoredViewport, SurfaceCoat::Bare)
                    } else if layer == 0 || layer == 4 {
                        (BlockMedium::AlloyHull, hull_coat)
                    } else {
                        (BlockMedium::AlloyHull, SLATE)
                    };
                    parts.push(Self::part(x, side_z, layer, MoldArchetype::HullPlate, heading, med, coat));
                }
            }
            if x.rem_euclid(10) == 0 {
                parts.push(Self::part(x, 0, 4, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::CabinLight, SurfaceCoat::Bare));
            }
        }
    }

    fn emit_bow_eva_airlock(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        for z in -3i32..=3i32 {
            for layer in -1..=5 {
                if z == 0 && (0..=3).contains(&layer) {
                    continue;
                }
                let coat = if layer == 2 || layer == 3 { BLUE } else { WHITE };
                let med = if z.abs() == 2 && (1..=3).contains(&layer) {
                    BlockMedium::ArmoredViewport
                } else {
                    BlockMedium::AlloyHull
                };
                parts.push(Self::part(-47, z, layer, MoldArchetype::FullCube, WedgeHeading::West, med, coat));
            }
        }
        parts.push(Self::part(-47, 0, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::West, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        for x in -49..=-48 {
            for z in -1..=1 {
                parts.push(Self::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
                parts.push(Self::part(x, z, 4, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
            }
            for &sz in &[-2, 2] {
                let h = if sz < 0 { WedgeHeading::South } else { WedgeHeading::North };
                parts.push(Self::part(x, sz, 0, MoldArchetype::FullCube, h, BlockMedium::AirlockChamber, SurfaceCoat::Bare));
                for layer in 1..=3 {
                    parts.push(Self::part(x, sz, layer, MoldArchetype::HullPlate, h, BlockMedium::AlloyHull, BLUE));
                }
            }
        }
        parts.push(Self::part(-48, 0, 3, MoldArchetype::HullPlate, WedgeHeading::West, BlockMedium::CabinLight, SurfaceCoat::Bare));
        for z in -1..=1 {
            parts.push(Self::part(-50, z, -1, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
            parts.push(Self::part(-50, z, 4, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
        }
        for &sz in &[-1, 1] {
            for layer in 0..=3 {
                parts.push(Self::part(-50, sz, layer, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::TitaniumHull, CHARCOAL));
            }
            parts.push(Self::part(-51, sz, 1, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::BoardingLadder, SurfaceCoat::Bare));
        }
        parts.push(Self::part(-50, 0, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::West, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        parts.push(Self::part(-50, 0, 5, MoldArchetype::FullCube, WedgeHeading::West, BlockMedium::LaserBeacon, SurfaceCoat::Bare));
        parts.push(Self::part(-48, -1, 2, MoldArchetype::HullPlate, WedgeHeading::North, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((-48, -1, 2), SignInscription::sanitized("EVA AIRLOCK 01\nSPACEWALK", DisplayTone::Amber)));
    }

    fn emit_concourse_interior(
        &self,
        parts: &mut Vec<VehiclePart>,
        signs: &mut Vec<((i32, i32, i32), SignInscription)>,
    ) {
        for &kx in &[-10, 10] {
            parts.push(Self::part(kx, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::PhosphorConsole, SurfaceCoat::Bare));
            parts.push(Self::part(kx - 1, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CargoPod, BLUE));
            parts.push(Self::part(kx + 1, 0, 0, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::CabinCabinet, WHITE));
        }
        parts.push(Self::part(-46, 0, 2, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((-46, 0, 2), SignInscription::sanitized("UNN LEO-01\nTRADE & FUEL", DisplayTone::Cyan)));
        parts.push(Self::part(46, 0, 2, MoldArchetype::HullPlate, WedgeHeading::West, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((46, 0, 2), SignInscription::sanitized("PROPELLANT &\nHYDROPONICS", DisplayTone::Emerald)));
    }
}
