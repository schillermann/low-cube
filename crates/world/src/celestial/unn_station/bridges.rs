use crate::block::{BlockMedium, HatchForm, MoldArchetype, SurfaceCoat, WedgeHeading};
use crate::relief::VehiclePart;
use crate::{DisplayTone, SignInscription};
use super::spine::{StationSpine, GATE_X_CELLS};

const WHITE: SurfaceCoat = SurfaceCoat::CeramicWhite;
const BLUE: SurfaceCoat = SurfaceCoat::HullBlue;
const SLATE: SurfaceCoat = SurfaceCoat::AlloySlate;
const CHARCOAL: SurfaceCoat = SurfaceCoat::Charcoal;

/// Outer Z-cell index of each cantilevered boarding bridge tip (`±10` = `±5.0 m` from centerline).
pub(super) const BRIDGE_TIP_Z: i32 = 10;

/// 10 cantilevered horizontal boarding bridges (`GATE 01`–`05` Port `-Z`, `GATE 06`–`10` Starboard `+Z`) (`0` fields).
pub(super) struct BoardingBridges;

impl BoardingBridges {
    pub(super) const fn new() -> Self { Self }

    pub(super) fn emit(&self, parts: &mut Vec<VehiclePart>, signs: &mut Vec<((i32, i32, i32), SignInscription)>) {
        for (idx, &gx) in GATE_X_CELLS.iter().enumerate() {
            let port_gate = (idx as u8) + 1;
            let stbd_gate = (idx as u8) + 6;
            self.emit_bridge(gx, -1, port_gate, parts, signs);
            self.emit_bridge(gx, 1, stbd_gate, parts, signs);
        }
    }

    fn emit_bridge(
        &self,
        gx: i32,
        z_sign: i32,
        gate_num: u8,
        parts: &mut Vec<VehiclePart>,
        signs: &mut Vec<((i32, i32, i32), SignInscription)>,
    ) {
        let out_heading = if z_sign < 0 { WedgeHeading::South } else { WedgeHeading::North };
        for step in 4..=9 {
            let z = step * z_sign;
            for dx in -1..=1 {
                parts.push(StationSpine::part(gx + dx, z, -1, MoldArchetype::FullCube, out_heading, BlockMedium::AlloyHull, SLATE));
                let roof_coat = if step == 8 { BLUE } else { WHITE };
                parts.push(StationSpine::part(gx + dx, z, 4, MoldArchetype::FullCube, out_heading, BlockMedium::AlloyHull, roof_coat));
            }
            for &side_dx in &[-2, 2] {
                let side_h = if side_dx < 0 { WedgeHeading::West } else { WedgeHeading::East };
                let (med, coat) = if step == 5 || step == 7 {
                    (BlockMedium::ArmoredViewport, SurfaceCoat::Bare)
                } else {
                    (BlockMedium::AlloyHull, if step == 8 { BLUE } else { WHITE })
                };
                for layer in 0..=3 {
                    let m = if layer == 0 || layer == 3 { BlockMedium::AlloyHull } else { med };
                    let c = if layer == 0 || layer == 3 { if step == 8 { BLUE } else { WHITE } } else { coat };
                    parts.push(StationSpine::part(gx + side_dx, z, layer, MoldArchetype::HullPlate, side_h, m, c));
                }
            }
            if step == 6 {
                parts.push(StationSpine::part(gx, z, 3, MoldArchetype::HullPlate, out_heading, BlockMedium::CabinLight, SurfaceCoat::Bare));
            }
        }
        let tip_z = BRIDGE_TIP_Z * z_sign;
        parts.push(StationSpine::part(
            gx,
            tip_z,
            0,
            HatchForm::FloorPocket.sealed_archetype(),
            out_heading,
            BlockMedium::UnnHatch,
            SurfaceCoat::Bare,
        ));
        for &dx in &[-1, 1] {
            for layer in 0..=3 {
                parts.push(StationSpine::part(gx + dx, tip_z, layer, MoldArchetype::FullCube, out_heading, BlockMedium::TitaniumHull, CHARCOAL));
            }
        }
        for dx in -1..=1 {
            parts.push(StationSpine::part(gx + dx, tip_z, -1, MoldArchetype::FullCube, out_heading, BlockMedium::TitaniumHull, CHARCOAL));
            parts.push(StationSpine::part(gx + dx, tip_z, 4, MoldArchetype::FullCube, out_heading, BlockMedium::TitaniumHull, CHARCOAL));
        }
        parts.push(StationSpine::part(gx, tip_z, 5, MoldArchetype::FullCube, out_heading, BlockMedium::LaserBeacon, SurfaceCoat::Bare));
        let sign_z = 4 * z_sign;
        parts.push(StationSpine::part(gx - 1, sign_z, 2, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::WallDisplay, SurfaceCoat::Bare));
        signs.push(((
            gx - 1,
            sign_z,
            2,
        ), SignInscription::sanitized(&format!("GATE {:02}\nBOARDING", gate_num), DisplayTone::Cyan)));
    }
}
