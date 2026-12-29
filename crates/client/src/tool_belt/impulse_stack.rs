use world::PlanetaryWorld;
use crate::avatar::Avatar;
use super::impulse::{
    CoatGunImpulse, DrillHandImpulse, EmptyHandGuardImpulse, FreeHandInteractImpulse, HandImpulse,
    OreWarningImpulse, OriginImpulse,
};
use super::nozzle_notice::ToolDeck;

/// Domain envelope concealing the `CoreDrill` ore-warning and excavation impulse pair (`1` field).
struct DrillImpulse {
    origin: OreWarningImpulse<DrillHandImpulse<OriginImpulse>>,
}

impl DrillImpulse {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: OreWarningImpulse<DrillHandImpulse<OriginImpulse>>) -> Self {
        Self { origin }
    }

    const fn armed() -> Self {
        Self::new(OreWarningImpulse::new(DrillHandImpulse::new(OriginImpulse::new())))
    }
}

impl HandImpulse for DrillImpulse {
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

/// Domain envelope concealing the `CoatGun` and `CoreDrill` hand action stack (`1` field).
pub(super) struct ToolActionImpulse {
    origin: CoatGunImpulse<DrillImpulse>,
}

impl ToolActionImpulse {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: CoatGunImpulse<DrillImpulse>) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling the industrial belt tool action stack.
    pub(super) const fn armed() -> Self {
        Self::new(CoatGunImpulse::new(DrillImpulse::armed()))
    }
}

impl HandImpulse for ToolActionImpulse {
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
