use crate::block::BlockMedium;
use super::SurfaceSightRay;

/// Focused contract exposing a spacecraft or rover deck's helm control and ray interception.
pub(crate) trait HelmDeck {
    fn helm_medium(&self) -> Option<BlockMedium>;
    fn direct_medium(&self) -> Option<BlockMedium>;
    fn flatscreen_hit(&self, ray: SurfaceSightRay) -> bool;
    fn ray_touches_medium(&self, ray: SurfaceSightRay, medium: BlockMedium) -> bool;
}

/// `HelmDeck` decorator refusing helm engagement whenever the ray directly strikes a bulkhead doorway (`1` field).
pub(crate) struct DoorwayGuardedDeck<D> {
    origin: D,
}

impl<D: HelmDeck> DoorwayGuardedDeck<D> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: HelmDeck> HelmDeck for DoorwayGuardedDeck<D> {
    fn helm_medium(&self) -> Option<BlockMedium> {
        if self.origin.direct_medium().is_some_and(BlockMedium::boarding_access) {
            return None;
        }
        self.origin.helm_medium()
    }

    fn direct_medium(&self) -> Option<BlockMedium> {
        self.origin.direct_medium()
    }

    fn flatscreen_hit(&self, ray: SurfaceSightRay) -> bool {
        self.origin.flatscreen_hit(ray)
    }

    fn ray_touches_medium(&self, ray: SurfaceSightRay, medium: BlockMedium) -> bool {
        self.origin.ray_touches_medium(ray, medium)
    }
}

/// Unified single-source-of-truth helm sight-ray probe over any `HelmDeck` (`1` field).
pub(crate) struct HelmProbe<D> {
    deck: D,
}

impl<D: HelmDeck> HelmProbe<D> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(deck: D) -> Self {
        Self { deck }
    }

    pub(crate) fn targets_helm(&self, ray: SurfaceSightRay) -> bool {
        let Some(target) = self.deck.helm_medium() else {
            return false;
        };
        self.deck.direct_medium() == Some(target)
            || self.deck.flatscreen_hit(ray)
            || self.deck.ray_touches_medium(ray, target)
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use super::*;

    struct ProbeDeck {
        helm: Option<BlockMedium>,
        direct: Option<BlockMedium>,
        screen: bool,
    }

    impl HelmDeck for ProbeDeck {
        fn helm_medium(&self) -> Option<BlockMedium> { self.helm }
        fn direct_medium(&self) -> Option<BlockMedium> { self.direct }
        fn flatscreen_hit(&self, _ray: SurfaceSightRay) -> bool { self.screen }
        fn ray_touches_medium(&self, _ray: SurfaceSightRay, _medium: BlockMedium) -> bool { false }
    }

    #[test]
    fn doorway_guarded_deck_blocks_helm_and_screen_when_striking_hatch() {
        let ray = SurfaceSightRay::new(Vec3::ZERO, Vec3::Z);
        let blocked = ProbeDeck {
            helm: Some(BlockMedium::FlightConsole),
            direct: Some(BlockMedium::CockpitHatch),
            screen: true,
        };
        assert!(!HelmProbe::new(DoorwayGuardedDeck::new(blocked)).targets_helm(ray));

        let console = ProbeDeck {
            helm: Some(BlockMedium::FlightConsole),
            direct: Some(BlockMedium::TitaniumHull),
            screen: true,
        };
        assert!(HelmProbe::new(DoorwayGuardedDeck::new(console)).targets_helm(ray));
    }
}
