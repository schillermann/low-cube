use world::PlanetaryWorld;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use super::marker_mount::BuildSeed;
use super::nozzle_notice::ToolDeck;
use super::stance::{GripManifest, ToolStance};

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

/// Pure-OOP `HandImpulse` decorator routing clicks only on the hand gripping the Multi-Tool (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ToolHandImpulse<I: HandImpulse, S: BuildSeed> {
    inner: I,
    stance: ToolStance,
    seed: S,
}

impl<I: HandImpulse, S: BuildSeed> ToolHandImpulse<I, S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I, stance: ToolStance, seed: S) -> Self {
        Self { inner, stance, seed }
    }

    fn begin_excavation(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let edge = origin.mounted_nozzle().mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                *deck = deck.with_stream(face);
            }
        }
        self.inner.act(side, origin, deck, world)
    }

    fn begin_construction(&self, deck: &mut ToolDeck) -> bool {
        self.seed.ignite(deck)
    }
}

impl<I: HandImpulse, S: BuildSeed> HandImpulse for ToolHandImpulse<I, S> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if !grip.holds_on_side(HeldRelic::RigWrench.code(), side) {
            return self.inner.act(side, origin, deck, world);
        }
        self.stance.dispatch_with(
            (origin, deck, world),
            |(orig, dk, w)| {
                *dk = dk.without_stream();
                self.inner.act(side, orig, dk, w)
            },
            |(orig, dk, w)| self.begin_excavation(side, orig, dk, w),
            |(_, dk, _)| self.begin_construction(dk),
        )
    }
}

/// Pure-OOP `HandImpulse` decorator handling pigment spraying, canister consumption, and stripping (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct CoatNozzleImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> CoatNozzleImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for CoatNozzleImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let mut manifest = origin.snapshot_manifest();
        let grip = GripManifest::new(manifest);
        if !grip.holds_on_side(HeldRelic::RigWrench.code(), side) || !origin.mounted_nozzle().coating_nozzle() {
            return self.inner.act(side, origin, deck, world);
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        *deck = deck.reconcile_coat(&manifest);
        let coat = deck.active_coat();
        if !coat.painted() {
            return world.coat_surface(eye, forward, coat);
        }
        let Some(canister) = coat.canister_code() else {
            return false;
        };
        if manifest.count_of(canister) == 0 || !world.coat_surface(eye, forward, coat) {
            return false;
        }
        manifest.deduct_code_if_present(canister, 1);
        origin.commit_manifest(manifest);
        *deck = deck.reconcile_coat(&manifest);
        true
    }
}

/// Pure-OOP `HandImpulse` decorator emitting a `NozzleNotice` when excavating an ore too hard for the mounted nozzle (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct OreWarningImpulse<I: HandImpulse> {
    inner: I,
    stance: ToolStance,
}

impl<I: HandImpulse> OreWarningImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I, stance: ToolStance) -> Self {
        Self { inner, stance }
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
        if self.stance.excavating_mode()
            && !origin.mounted_nozzle().coating_nozzle()
            && grip.holds_on_side(HeldRelic::RigWrench.code(), side)
        {
            let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
            let edge = origin.mounted_nozzle().mining_edge();
            if let Some(face) = world.aimed_surface_face(eye, forward) {
                if !world.surface_yields_to(eye, forward, edge) && face.medium().ore() {
                    *deck = deck.with_ore_warning(face.medium(), &origin.snapshot_manifest());
                }
            }
        }
        self.inner.act(side, origin, deck, world)
    }
}

/// Pure-OOP `HandImpulse` decorator routing empty-hand clicks aimed at a seat or cockpit helm (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct CockpitPerchImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> CockpitPerchImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for CockpitPerchImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if !grip.holds_tool_on_side(side) {
            let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
            let aimed = world.aimed_surface_medium(eye, forward);
            let pickup = aimed.is_some_and(world::BlockMedium::instant_pickup);
            let helm = matches!(
                aimed,
                Some(
                    world::BlockMedium::FlightConsole
                        | world::BlockMedium::PhosphorConsole
                        | world::BlockMedium::SteeringWheel
                )
            ) || origin
                .cockpit_screen()
                .is_some_and(|(screen, _)| screen.ray_hits(eye, forward, 3.2));
            if !pickup
                && (helm
                    || world.board_vehicle(eye, forward, false).is_some()
                    || world.board_passenger_seat(eye, forward).is_some())
            {
                return origin.act_hand(side, world);
            }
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

/// Pure-OOP `HandImpulse` decorator bypassing Multi-Tool routing while any modal or helm is active (`1` field).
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
        if origin.satchel_open() || origin.helm_occupied() {
            *deck = deck.without_stream();
            return origin.act_hand(side, world);
        }
        self.inner.act(side, origin, deck, world)
    }
}
