use crate::block::{BlockMedium, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::relief::VehiclePart;
use crate::{DisplayTone, SignInscription};
use super::spine::StationSpine;

const WHITE: SurfaceCoat = SurfaceCoat::CeramicWhite;
const BLUE: SurfaceCoat = SurfaceCoat::HullBlue;
const GREEN: SurfaceCoat = SurfaceCoat::VerdigrisGreen;
const SLATE: SurfaceCoat = SurfaceCoat::AlloySlate;
const CHARCOAL: SurfaceCoat = SurfaceCoat::Charcoal;

/// Aft hydroponics bay, EVA maintenance airlock, propellant tank farm, and vertical radiator wings (`0` fields).
pub(super) struct AftDepot;

impl AftDepot {
    pub(super) const fn new() -> Self { Self }

    pub(super) fn emit(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        self.emit_hydroponics_bay(parts);
        self.emit_aft_eva_airlock(parts, signs);
        self.emit_propellant_farm(parts);
        self.emit_radiator_wings(parts);
    }

    fn emit_hydroponics_bay(&self, parts: &mut Vec<VehiclePart>) {
        for x in 47..=54 {
            for z in -2..=2 {
                parts.push(StationSpine::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::AlloyHull, SLATE));
                parts.push(StationSpine::part(x, z, 5, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::AlloyHull, WHITE));
            }
            for &side_z in &[-3, 3] {
                let h = if side_z < 0 { WedgeHeading::South } else { WedgeHeading::North };
                if side_z == -3 && x == 50 {
                    parts.push(StationSpine::part(x, side_z, 4, MoldArchetype::HullPlate, h, BlockMedium::AlloyHull, BLUE));
                    continue;
                }
                parts.push(StationSpine::part(x, side_z, 0, MoldArchetype::HullPlate, h, BlockMedium::AlloyHull, GREEN));
                parts.push(StationSpine::part(x, side_z, 4, MoldArchetype::HullPlate, h, BlockMedium::AlloyHull, GREEN));
                for layer in 1..=3 {
                    parts.push(StationSpine::part(x, side_z, layer, MoldArchetype::HullPlate, h, BlockMedium::ArmoredViewport, SurfaceCoat::Bare));
                }
            }
            if x == 50 {
                parts.push(StationSpine::part(x, 0, 4, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::CabinLight, SurfaceCoat::Bare));
            }
        }
        for z in -3..=3 {
            for layer in -1..=5 {
                parts.push(StationSpine::part(55, z, layer, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::AlloyHull, BLUE));
            }
        }
    }

    fn emit_aft_eva_airlock(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        parts.push(StationSpine::part(50, -3, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        for z in -5..=-4 {
            for x in 49..=51 {
                parts.push(StationSpine::part(x, z, -1, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, CHARCOAL));
                parts.push(StationSpine::part(x, z, 4, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, CHARCOAL));
            }
            for &sx in &[48, 52] {
                let h = if sx < 50 { WedgeHeading::West } else { WedgeHeading::East };
                parts.push(StationSpine::part(sx, z, 0, MoldArchetype::FullCube, h, BlockMedium::AirlockChamber, SurfaceCoat::Bare));
                for layer in 1..=3 {
                    parts.push(StationSpine::part(sx, z, layer, MoldArchetype::HullPlate, h, BlockMedium::AlloyHull, BLUE));
                }
            }
        }
        parts.push(StationSpine::part(50, -4, 3, MoldArchetype::HullPlate, WedgeHeading::South, BlockMedium::CabinLight, SurfaceCoat::Bare));
        for x in 49..=51 {
            parts.push(StationSpine::part(x, -6, -1, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, CHARCOAL));
            parts.push(StationSpine::part(x, -6, 4, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, CHARCOAL));
        }
        for &sx in &[49, 51] {
            for layer in 0..=3 {
                parts.push(StationSpine::part(sx, -6, layer, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::TitaniumHull, CHARCOAL));
            }
            parts.push(StationSpine::part(sx, -7, 1, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::BoardingLadder, SurfaceCoat::Bare));
        }
        parts.push(StationSpine::part(50, -6, 0, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::UnnHatch, SurfaceCoat::Bare));
        parts.push(StationSpine::part(50, -6, 5, MoldArchetype::FullCube, WedgeHeading::South, BlockMedium::LaserBeacon, SurfaceCoat::Bare));
        parts.push(StationSpine::part(49, -4, 2, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((49, -4, 2), SignInscription::sanitized("EVA AIRLOCK 02\nSPACEWALK", DisplayTone::Amber)));
    }

    fn emit_propellant_farm(&self, parts: &mut Vec<VehiclePart>) {
        for x in 56..=66 {
            parts.push(StationSpine::part(x, 0, 2, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::TitaniumHull, SLATE));
            if x % 2 == 0 {
                for &(tz, ty) in &[(-2, 0), (2, 0), (-2, 4), (2, 4)] {
                    let coat = if x == 60 || x == 62 { BLUE } else { WHITE };
                    parts.push(StationSpine::part(x, tz, ty, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::PropellantTank, coat));
                }
            }
        }
    }

    fn emit_radiator_wings(&self, parts: &mut Vec<VehiclePart>) {
        for &wx in &[58, 64] {
            for &side_z in &[-4, -5, -6, 4, 5, 6] {
                let h = if side_z < 0 { WedgeHeading::South } else { WedgeHeading::North };
                parts.push(StationSpine::part(wx, side_z, 2, MoldArchetype::FinPlate, h, BlockMedium::ThermalFin, SLATE));
                parts.push(StationSpine::part(wx + 1, side_z, 2, MoldArchetype::FinPlate, h, BlockMedium::ThermalFin, SLATE));
            }
            for &wy in &[-3, -4, -5, 6, 7, 8] {
                parts.push(StationSpine::part(wx, 0, wy, MoldArchetype::FinPlate, WedgeHeading::East, BlockMedium::ThermalFin, BLUE));
            }
        }
    }
}
