use world::PlanetaryWorld;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use super::beam_stream::BeamStream;
use super::marker_mount::MarkerMount;
use super::stance::{GripManifest, ToolStance};

/// Focused contract for executing a single hand-side impulse against an avatar origin and world.
pub(super) trait HandImpulse {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        stream: &mut BeamStream,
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
        _stream: &mut BeamStream,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        origin.act_hand(side, world)
    }
}

/// Pure-OOP `HandImpulse` decorator routing clicks only on the hand gripping the Multi-Tool (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ToolHandImpulse<I: HandImpulse, M: MarkerMount> {
    inner: I,
    stance: ToolStance,
    mount: M,
}

impl<I: HandImpulse, M: MarkerMount> ToolHandImpulse<I, M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I, stance: ToolStance, mount: M) -> Self {
        Self { inner, stance, mount }
    }

    fn begin_excavation(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        stream: &mut BeamStream,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let edge = origin.mounted_nozzle().mining_edge();
        if let Some(face) = world.aimed_surface_face(eye, forward) {
            if world.surface_yields_to(eye, forward, edge) {
                *stream = BeamStream::begin(face);
            }
        }
        self.inner.act(side, origin, stream, world)
    }

    fn place_construct_block(
        &self,
        origin: &mut dyn Avatar,
        stream: &mut BeamStream,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        *stream = stream.cease();
        self.mount.commit(origin, world)
    }
}

impl<I: HandImpulse, M: MarkerMount> HandImpulse for ToolHandImpulse<I, M> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        stream: &mut BeamStream,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if !grip.holds_on_side(HeldRelic::RigWrench.code(), side) {
            return self.inner.act(side, origin, stream, world);
        }
        self.stance.dispatch_with(
            (origin, stream, world),
            |(orig, st, w)| {
                *st = st.cease();
                self.inner.act(side, orig, st, w)
            },
            |(orig, st, w)| self.begin_excavation(side, orig, st, w),
            |(orig, st, w)| self.place_construct_block(orig, st, w),
        )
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
        stream: &mut BeamStream,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        let grip = GripManifest::new(origin.snapshot_manifest());
        if !grip.holds_tool_on_side(side) {
            return false;
        }
        self.inner.act(side, origin, stream, world)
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
        stream: &mut BeamStream,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        if origin.satchel_open() || origin.helm_occupied() {
            *stream = stream.cease();
            return origin.act_hand(side, world);
        }
        self.inner.act(side, origin, stream, world)
    }
}
