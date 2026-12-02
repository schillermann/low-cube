use glam::Vec3;
use crate::{BlockMedium, CosmicFrame, PlanetaryWorld};

/// Polymorphic planetary arrival-site collection contract ("Tell, Don't Ask").
pub trait ArrivalSites {
    fn collect_sites<W: PlanetaryWorld + ?Sized>(&self, world: &W, out: &mut Vec<(Vec3, Vec3)>);
}

/// Concrete `ArrivalSites` querying placed blocks of a specific `BlockMedium` (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct MediumArrivalSites {
    medium: BlockMedium,
}

impl MediumArrivalSites {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(medium: BlockMedium) -> Self {
        Self { medium }
    }

    pub const fn admin_plinths() -> Self {
        Self::new(BlockMedium::SpawnStone)
    }

    pub const fn origin_plinth() -> Self {
        Self::new(BlockMedium::OriginStone)
    }

    pub const fn crew_berths() -> Self {
        Self::new(BlockMedium::CrewBerth)
    }
}

impl ArrivalSites for MediumArrivalSites {
    fn collect_sites<W: PlanetaryWorld + ?Sized>(&self, world: &W, out: &mut Vec<(Vec3, Vec3)>) {
        world.collect_medium_sites(self.medium, out);
    }
}

/// Decorator preferring `preferred` arrival sites and consulting `fallback` only when none exist (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct PrioritizedArrivalSites<P, F> {
    preferred: P,
    fallback: F,
}

impl<P, F> PrioritizedArrivalSites<P, F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(preferred: P, fallback: F) -> Self {
        Self { preferred, fallback }
    }
}

impl PrioritizedArrivalSites<MediumArrivalSites, MediumArrivalSites> {
    /// Sanctuary arrival chain preferring admin `SpawnStone` plinths over the world's `OriginStone`.
    pub const fn sanctuary() -> Self {
        Self::new(MediumArrivalSites::admin_plinths(), MediumArrivalSites::origin_plinth())
    }
}

impl<P: ArrivalSites, F: ArrivalSites> ArrivalSites for PrioritizedArrivalSites<P, F> {
    fn collect_sites<W: PlanetaryWorld + ?Sized>(&self, world: &W, out: &mut Vec<(Vec3, Vec3)>) {
        let mark = out.len();
        self.preferred.collect_sites(world, out);
        if out.len() == mark {
            self.fallback.collect_sites(world, out);
        }
    }
}

/// Optional player-bound `CrewBerth` (`2×4×2`) respawn anchor; fresh players always start `Unbound` on Earth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrewBerthAnchor {
    Unbound,
    Bound {
        frame: CosmicFrame,
        position: Vec3,
    },
}

impl CrewBerthAnchor {
    pub const fn unbound() -> Self {
        Self::Unbound
    }

    pub const fn bound_at(frame: CosmicFrame, position: Vec3) -> Self {
        Self::Bound { frame, position }
    }

    pub const fn bound(self) -> bool {
        matches!(self, Self::Bound { .. })
    }

    pub const fn anchor_frame(self) -> Option<CosmicFrame> {
        match self {
            Self::Unbound => None,
            Self::Bound { frame, .. } => Some(frame),
        }
    }

    pub const fn anchor_point(self) -> Option<Vec3> {
        match self {
            Self::Unbound => None,
            Self::Bound { position, .. } => Some(position),
        }
    }

    /// Binds to the nearest placed `CrewBerth` within `reach_meters` of `probe` in the world's active `CosmicFrame`.
    pub fn bind_near<W: PlanetaryWorld + ?Sized>(world: &W, probe: Vec3, reach_meters: f32) -> Self {
        let mut berths = Vec::new();
        MediumArrivalSites::crew_berths().collect_sites(world, &mut berths);
        let limit_sq = reach_meters * reach_meters;
        let nearest = berths
            .into_iter()
            .filter_map(|(pos, _)| {
                let d2 = (pos - probe).length_squared();
                (d2 <= limit_sq).then_some((d2, pos))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest {
            Some((_, pos)) => Self::bound_at(world.cosmic_frame(), pos),
            None => Self::Unbound,
        }
    }
}

/// Decorator resolving respawn to a player-bound `CrewBerth` if intact, otherwise falling back to Earth's spawn block (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct BerthArrivalSites<F> {
    anchor: CrewBerthAnchor,
    earth_fallback: F,
}

impl<F> BerthArrivalSites<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(anchor: CrewBerthAnchor, earth_fallback: F) -> Self {
        Self { anchor, earth_fallback }
    }
}

impl BerthArrivalSites<PrioritizedArrivalSites<MediumArrivalSites, MediumArrivalSites>> {
    /// Respawn chain checking an optional bound `CrewBerth` before falling back to Earth `SpawnStone`/`OriginStone`.
    pub const fn for_anchor(anchor: CrewBerthAnchor) -> Self {
        Self::new(anchor, PrioritizedArrivalSites::sanctuary())
    }
}

impl<F: ArrivalSites> ArrivalSites for BerthArrivalSites<F> {
    fn collect_sites<W: PlanetaryWorld + ?Sized>(&self, world: &W, out: &mut Vec<(Vec3, Vec3)>) {
        if let CrewBerthAnchor::Bound { position, .. } = self.anchor {
            let mut berths = Vec::new();
            MediumArrivalSites::crew_berths().collect_sites(world, &mut berths);
            if let Some(&(pos, up)) = berths.iter().find(|(p, _)| (*p - position).length_squared() <= 4.0) {
                out.push((pos, up));
                return;
            }
        }
        self.earth_fallback.collect_sites(world, out);
    }
}
