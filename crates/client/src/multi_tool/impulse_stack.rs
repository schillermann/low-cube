use world::PlanetaryWorld;
use crate::avatar::Avatar;
use super::impulse::{
    CoatNozzleImpulse, EmptyHandGuardImpulse, FreeHandInteractImpulse, HandImpulse,
    OreWarningImpulse, OriginImpulse, ToolHandImpulse,
};
use super::marker_mount::BuildSeed;
use super::nozzle_notice::ToolDeck;
use super::stance::ToolStance;

/// Domain envelope concealing the Multi-Tool coat-nozzle, ore-warning, and tool-hand action stack (`1` field).
pub(super) struct ToolActionImpulse<S: BuildSeed> {
    origin: CoatNozzleImpulse<OreWarningImpulse<ToolHandImpulse<OriginImpulse, S>>>,
}

impl<S: BuildSeed> ToolActionImpulse<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        origin: CoatNozzleImpulse<OreWarningImpulse<ToolHandImpulse<OriginImpulse, S>>>,
    ) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling the Multi-Tool hand action stack for `stance` and `seed`.
    pub(super) const fn armed(stance: ToolStance, seed: S) -> Self {
        let hand = ToolHandImpulse::new(OriginImpulse::new(), stance, seed);
        Self::new(CoatNozzleImpulse::new(OreWarningImpulse::new(hand, stance)))
    }
}

impl<S: BuildSeed> HandImpulse for ToolActionImpulse<S> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        self.origin.act(side, origin, deck, world)
    }
}

impl<H: HandImpulse + ?Sized> HandImpulse for &H {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        (**self).act(side, origin, deck, world)
    }
}

/// Domain envelope concealing the free-hand interact and empty-hand guard decorators (`1` field).
pub(super) struct FreeHandGuards<'a> {
    origin: FreeHandInteractImpulse<EmptyHandGuardImpulse<&'a dyn HandImpulse>>,
}

impl<'a> FreeHandGuards<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        origin: FreeHandInteractImpulse<EmptyHandGuardImpulse<&'a dyn HandImpulse>>,
    ) -> Self {
        Self { origin }
    }

    /// Secondary constructor wrapping an inner `HandImpulse` with free-hand guards.
    pub(super) const fn around(inner: &'a dyn HandImpulse) -> Self {
        Self::new(FreeHandInteractImpulse::new(EmptyHandGuardImpulse::new(inner)))
    }
}

impl HandImpulse for FreeHandGuards<'_> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        self.origin.act(side, origin, deck, world)
    }
}
