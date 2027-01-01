mod aft;
mod bridges;
mod gate;
mod spine;

use glam::{Quat, Vec3};
use crate::grid_body::GridBody;
use crate::relief::{CraftBlueprint, CraftIdentity, CraftPose};
use self::aft::AftDepot;
use self::bridges::BoardingBridges;
use self::spine::StationSpine;
pub use self::gate::{BoardingGate, BoardingGateSurvey, HatchAnchor, BOARDING_GATE_RANGE};

/// Deterministic 64-bit entity identity (`"UNN_LEO1"`) shared across all worlds and saves.
pub const UNN_LEO_STATION_CODE: u64 = 0x554E_4E5F_4C45_4F31;

/// Pure-OOP compiled-in UNN LEO-01 orbital resupply station blueprint with 10 cantilevered boarding bridges (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct UnnOrbitalStationBlueprint;

impl UnnOrbitalStationBlueprint {
    pub const TITLE: &'static str = "UNN LEO-01 ORBITAL STATION";
    pub const GATE_COUNT: usize = 10;

    /// Primary constructor doing nothing except returning the stateless blueprint.
    pub const fn new() -> Self { Self }

    pub const fn identity() -> CraftIdentity {
        CraftIdentity::new(UNN_LEO_STATION_CODE)
    }

    pub fn craft(self) -> CraftBlueprint {
        let mut parts = Vec::with_capacity(2048);
        let mut signs = Vec::with_capacity(16);
        StationSpine::new().emit(&mut parts, &mut signs);
        BoardingBridges::new().emit(&mut parts, &mut signs);
        AftDepot::new().emit(&mut parts, &mut signs);
        CraftBlueprint::new(Self::identity(), parts).with_signs(signs)
    }

    /// Instantiates a permanently anchored `GridBody` at `origin` in Earth's orbital frame.
    pub fn anchored_at(self, origin: Vec3) -> GridBody {
        let pose = CraftPose::parked(origin, Quat::IDENTITY, Vec3::Z);
        GridBody::orbital_anchor(self.craft(), pose)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use glam::Vec3;
    use crate::grid_body::GridFleet;
    use super::{BoardingGateSurvey, UnnOrbitalStationBlueprint};

    #[test]
    fn unn_station_blueprint_has_no_overlapping_parts_and_exposes_ten_vacant_boarding_gates() {
        let bp = UnnOrbitalStationBlueprint::new().craft();
        assert!(bp.part_count() > 500, "station must have full concourse, 10 bridges, and aft depot");
        let airlocks = bp.parts().iter().filter(|p| p.block_medium() == crate::BlockMedium::AirlockChamber).count();
        assert!(airlocks >= 8, "station must include dedicated EVA airlock chambers for spacewalks");
        let mut seen = HashSet::with_capacity(bp.part_count());
        for part in bp.parts() {
            let (ox, oy, elev_q, _) = part.canonical_key();
            assert!(
                seen.insert((ox, oy, elev_q)),
                "overlapping station part at ({ox}, {oy}, {elev_q})"
            );
        }
        let body = UnnOrbitalStationBlueprint::new().anchored_at(Vec3::new(0.0, 192.0, 0.0));
        let fleet = GridFleet::new(vec![body]);
        let survey = BoardingGateSurvey::new(fleet.bodies());
        let mut gates = Vec::new();
        survey.collect_gates(&mut gates);
        assert_eq!(gates.len(), UnnOrbitalStationBlueprint::GATE_COUNT);
        for (idx, gate) in gates.iter().enumerate() {
            assert_eq!(gate.number(), (idx as u8) + 1);
            assert!(survey.vacant(*gate));
        }
    }
}
