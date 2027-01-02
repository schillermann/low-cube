mod mir_dome;
mod shard_station;
mod smtc_station;

use glam::Vec3;
use crate::faction::FactionOrigin;
use crate::grid_body::GridBody;
use super::catalog::{BodyId, SolarCatalog};
use super::cosmic_frame::CosmicFrame;
use super::proportions::SolarProportions;
use super::unn_station::UnnOrbitalStationBlueprint;

pub use self::mir_dome::{MirHabitatDomeBlueprint, MIR_DOME_CODE};
pub use self::shard_station::{ShardAsteroidStationBlueprint, SHARD_STATION_CODE};
pub use self::smtc_station::{SmtcTransitStationBlueprint, SMTC_STATION_CODE};

/// Polymorphic station-anchored spawn override replacing `Option<Vec3>` (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StationSpawn {
    PlanetaryPlinth,
    DeckAnchor(Vec3),
}

impl StationSpawn {
    pub const fn locus(self) -> Option<Vec3> {
        match self {
            Self::PlanetaryPlinth => None,
            Self::DeckAnchor(pos) => Some(pos),
        }
    }
}

/// Pure-OOP factory resolving the home `CosmicFrame`, anchored habitat/station `GridBody`, and spawn deck for a `FactionOrigin` (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct FactionOutpost {
    faction: FactionOrigin,
    proportions: SolarProportions,
}

impl FactionOutpost {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(faction: FactionOrigin, proportions: SolarProportions) -> Self {
        Self { faction, proportions }
    }

    pub fn home_frame(self) -> CosmicFrame {
        self.faction.home_frame(self.proportions)
    }

    fn body_half(self, id: BodyId) -> f32 {
        let ratio = SolarCatalog::new()
            .spec_for(id)
            .map_or(0.5, |s| s.physique().diameter_ratio());
        (self.proportions.voxel_blocks(ratio) as f32) * 0.5
    }

    /// Instantiates the faction's home orbital/surface structure, its station anchor center, and spawn deck.
    pub fn build(self, leo_center: Vec3) -> (GridBody, Vec3, StationSpawn) {
        match self.faction {
            FactionOrigin::Utn => (
                UnnOrbitalStationBlueprint::new().anchored_at(leo_center),
                leo_center,
                StationSpawn::PlanetaryPlinth,
            ),
            FactionOrigin::Mir => {
                let mars_half = self.body_half(BodyId::MARS);
                let origin = Vec3::new(0.0, mars_half, 0.0);
                (
                    MirHabitatDomeBlueprint::new().anchored_at(origin),
                    origin,
                    StationSpawn::DeckAnchor(Vec3::new(0.0, mars_half + 1.0, 0.0)),
                )
            }
            FactionOrigin::Shard => {
                let ceres_half = self.body_half(BodyId::CERES);
                let origin = Vec3::new(0.0, ceres_half, 0.0);
                (
                    ShardAsteroidStationBlueprint::new().anchored_at(origin),
                    origin,
                    StationSpawn::DeckAnchor(Vec3::new(0.0, ceres_half + 1.0, 0.0)),
                )
            }
            FactionOrigin::Smtc => {
                let origin = Vec3::ZERO;
                (
                    SmtcTransitStationBlueprint::new().anchored_at(origin),
                    origin,
                    StationSpawn::DeckAnchor(Vec3::new(0.0, 1.0, 0.0)),
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use crate::BlockMedium;
    use super::{MirHabitatDomeBlueprint, ShardAsteroidStationBlueprint, SmtcTransitStationBlueprint};

    fn assert_non_overlapping_blueprint(parts: &[crate::VehiclePart], label: &str) {
        assert!(parts.len() > 100, "{label} must assemble a full pressurized habitat/station");
        let mut seen = HashSet::with_capacity(parts.len());
        for part in parts {
            let (ox, oy, elev_q, _) = part.canonical_key();
            assert!(seen.insert((ox, oy, elev_q)), "{label} overlapping part at ({ox}, {oy}, {elev_q})");
        }
        assert!(parts.iter().any(|p| p.block_medium() == BlockMedium::AirlockChamber), "{label} needs an airlock");
        assert!(parts.iter().any(|p| p.block_medium() == BlockMedium::ArcFurnace), "{label} needs an ArcFurnace");
        assert!(parts.iter().any(|p| p.block_medium() == BlockMedium::AssemblyBench), "{label} needs an AssemblyBench");
        assert!(parts.iter().any(|p| p.block_medium() == BlockMedium::CargoPod), "{label} needs a CargoPod");
    }

    #[test]
    fn mir_dome_shard_station_and_smtc_station_have_no_overlapping_parts_and_complete_facilities() {
        assert_non_overlapping_blueprint(MirHabitatDomeBlueprint::new().craft().parts(), "MIR Dome");
        assert_non_overlapping_blueprint(ShardAsteroidStationBlueprint::new().craft().parts(), "SHARD Station");
        assert_non_overlapping_blueprint(SmtcTransitStationBlueprint::new().craft().parts(), "SMTC Transit Station");
    }
}
