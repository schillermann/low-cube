use world::PlanetaryWorld;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use super::nozzle_notice::ToolDeck;
use super::stance::GripManifest;

/// Focused contract for executing a single hand-side impulse against an avatar origin and world.
pub(super) trait HandImpulse {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool;
}

/// Leaf `HandImpulse` forwarding the clicked hand straight to the underlying avatar (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct OriginImpulse;

impl OriginImpulse {
    /// Primary constructor doing nothing except constructing the leaf impulse.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl HandImpulse for OriginImpulse {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        _deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        origin.act_hand(side, world)
    }
}

/// Pure-OOP `HandImpulse` decorator starting `CoreDrill` excavation when the clicked hand grips `CoreDrill` (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct DrillHandImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> DrillHandImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for DrillHandImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if !grip.holds_on_side(HeldRelic::CoreDrill.code(), side) {
            return self.inner.act(side, origin, deck, world);
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let edge = origin.mounted_bit().mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                *deck = deck.with_stream(face);
            }
        }
        self.inner.act(side, origin, deck, world)
    }
}

/// Pure-OOP `HandImpulse` decorator handling standalone `CoatGun` pigment spraying and stripping (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct CoatGunImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> CoatGunImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for CoatGunImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let manifest = origin.snapshot_manifest();
        let grip = GripManifest::new(manifest);
        if !grip.holds_on_side(HeldRelic::CoatGun.code(), side) {
            return self.inner.act(side, origin, deck, world);
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        *deck = deck.reconcile_coat(&manifest);
        let coat = deck.active_coat();
        if !coat.painted() {
            return world.coat_surface(eye, forward, coat);
        }
        let Some(spent) = super::coat_action::PigmentSatchel::new(&manifest).spend(coat) else {
            return false;
        };
        if !world.coat_surface(eye, forward, coat) {
            return false;
        }
        origin.commit_manifest(spent);
        *deck = deck.reconcile_coat(&spent);
        true
    }
}

/// Pure-OOP `HandImpulse` decorator emitting a `NozzleNotice` when `CoreDrill` strikes ore too hard for the mounted bit (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct OreWarningImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> OreWarningImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for OreWarningImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if grip.holds_on_side(HeldRelic::CoreDrill.code(), side) {
            let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
            let edge = origin.mounted_bit().mining_edge();
            if let Some(face) = world.aimed_surface_face(eye, forward) {
                if !world.surface_yields_to(eye, forward, edge) && face.medium().heavy_stratum() {
                    *deck = deck.with_ore_warning(face.medium(), &origin.snapshot_manifest());
                }
            }
        }
        self.inner.act(side, origin, deck, world)
    }
}

/// Pure-OOP `HandImpulse` decorator routing empty-hand clicks to primary world interactions (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct FreeHandInteractImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> FreeHandInteractImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for FreeHandInteractImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if grip.palm_free_on_side(side) {
            return origin.act_hand(side, world);
        }
        self.inner.act(side, origin, deck, world)
    }
}

/// Pure-OOP `HandImpulse` decorator making clicks on an empty (tool-less) hand a strict no-op (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct EmptyHandGuardImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> EmptyHandGuardImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for EmptyHandGuardImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if !grip.holds_tool_on_side(side) {
            return false;
        }
        self.inner.act(side, origin, deck, world)
    }
}

/// Pure-OOP `HandImpulse` decorator bypassing tool-belt routing while ship helm is occupied (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct ModalGuardImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> ModalGuardImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for ModalGuardImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        if origin.helm_occupied() {
            *deck = deck.without_stream();
            return origin.act_hand(side, world);
        }
        self.inner.act(side, origin, deck, world)
    }
}
