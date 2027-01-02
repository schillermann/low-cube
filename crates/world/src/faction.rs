use crate::celestial::{BodyId, CosmicFrame, SolarProportions, DEEP_SPACE_SECTOR_SPAN};

/// Immutable starting faction chosen once upon world creation (`0` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FactionOrigin {
    /// United Terran Nations (`UTN`) — terrestrial Earth surface start.
    Utn,
    /// Martian Independent Republic (`MIR`) — pressurized Martian habitat dome start.
    Mir,
    /// Schiller Minerals & Transit Corp (`SMTC`) — deep-space transit station between Mars and Jupiter.
    Smtc,
    /// SHARD — freeborn asteroid station start on Ceres in the Belt.
    Shard,
}

impl FactionOrigin {
    /// All four selectable starting factions in canonical roster order.
    pub const fn all() -> [Self; 4] {
        [Self::Utn, Self::Mir, Self::Smtc, Self::Shard]
    }

    /// Parses a persisted lowercase faction token from `world.toml`.
    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "utn" | "earth" | "terra" => Some(Self::Utn),
            "mir" | "mars" => Some(Self::Mir),
            "smtc" | "commercial" | "schiller" => Some(Self::Smtc),
            "shard" | "belt" | "cordon" => Some(Self::Shard),
            _ => None,
        }
    }

    /// Stable lowercase identifier persisted in `world.toml`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Utn => "utn",
            Self::Mir => "mir",
            Self::Smtc => "smtc",
            Self::Shard => "shard",
        }
    }

    /// Short uppercase badge shown on rosters, hulls, and HUD notices.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Utn => "UTN",
            Self::Mir => "MIR",
            Self::Smtc => "SMTC",
            Self::Shard => "SHARD",
        }
    }

    /// Full official faction name displayed during world creation.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Utn => "UNITED TERRAN NATIONS",
            Self::Mir => "MARTIAN INDEPENDENT REPUBLIC",
            Self::Smtc => "SCHILLER MINERALS & TRANSIT CORP",
            Self::Shard => "SHARD",
        }
    }

    /// Concise spawn location description shown on the world creation terminal.
    pub const fn spawn_caption(self) -> &'static str {
        match self {
            Self::Utn => "EARTH SURFACE",
            Self::Mir => "MARS HABITAT DOME",
            Self::Smtc => "MARS-JUPITER TRANSIT STATION",
            Self::Shard => "CERES ASTEROID STATION",
        }
    }

    /// Cycles backward through the four starting factions.
    pub const fn prev(self) -> Self {
        match self {
            Self::Utn => Self::Shard,
            Self::Mir => Self::Utn,
            Self::Smtc => Self::Mir,
            Self::Shard => Self::Smtc,
        }
    }

    /// Cycles forward through the four starting factions.
    pub const fn next(self) -> Self {
        match self {
            Self::Utn => Self::Mir,
            Self::Mir => Self::Smtc,
            Self::Smtc => Self::Shard,
            Self::Shard => Self::Utn,
        }
    }

    /// Resolves the starting `CosmicFrame` for this faction under `proportions`.
    pub fn home_frame(self, proportions: SolarProportions) -> CosmicFrame {
        match self {
            Self::Utn => CosmicFrame::Body(BodyId::EARTH),
            Self::Mir => CosmicFrame::Body(BodyId::MARS),
            Self::Shard => CosmicFrame::Body(BodyId::CERES),
            Self::Smtc => {
                // Midway between Mars (1.524 AU) and Jupiter (5.203 AU) => 3.3635 AU corridor.
                let corridor_m = 3.3635 * proportions.astronomical_unit();
                let sector_x = (corridor_m / DEEP_SPACE_SECTOR_SPAN).round() as i64;
                CosmicFrame::DeepSpace([sector_x.max(1), 0, 0])
            }
        }
    }

    /// Infers the starting faction owning `frame` when restoring a remote guest's home outpost.
    pub const fn from_frame(frame: CosmicFrame) -> Self {
        match frame {
            CosmicFrame::Body(id) if id.raw_code() == BodyId::MARS.raw_code() => Self::Mir,
            CosmicFrame::Body(id) if id.raw_code() == BodyId::CERES.raw_code() => Self::Shard,
            CosmicFrame::DeepSpace(_) => Self::Smtc,
            CosmicFrame::Body(_) | CosmicFrame::BeltAsteroid { .. } => Self::Utn,
        }
    }

    /// Appends the persisted `faction = "..."` line into a `world.toml` buffer.
    pub fn inscribe_toml(self, out: &mut String) {
        out.push_str(&format!("faction = \"{}\"\n", self.code()));
    }
}

#[cfg(test)]
mod tests {
    use super::FactionOrigin;
    use crate::celestial::{BodyId, CosmicFrame, SolarProportions};

    #[test]
    fn faction_codes_round_trip_and_cycle_cleanly() {
        for faction in FactionOrigin::all() {
            assert_eq!(FactionOrigin::from_code(faction.code()), Some(faction));
            assert_eq!(faction.next().prev(), faction);
        }
    }

    #[test]
    fn faction_home_frames_match_earth_mars_ceres_and_mars_jupiter_corridor() {
        let props = SolarProportions::true_scale(32);
        assert_eq!(FactionOrigin::Utn.home_frame(props), CosmicFrame::Body(BodyId::EARTH));
        assert_eq!(FactionOrigin::Mir.home_frame(props), CosmicFrame::Body(BodyId::MARS));
        assert_eq!(FactionOrigin::Shard.home_frame(props), CosmicFrame::Body(BodyId::CERES));
        assert!(matches!(FactionOrigin::Smtc.home_frame(props), CosmicFrame::DeepSpace([x, 0, 0]) if x > 0));
    }
}
