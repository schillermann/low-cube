use world::PlanetaryWorld;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use super::beam_stream::BeamStream;
use super::stance::{GripManifest, SatchelBlockChoice, ToolStance};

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

/// Pure-OOP `HandImpulse` decorator routing clicks only on the hand gripping the Multi-Tool (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ToolHandImpulse<I: HandImpulse> {
    inner: I,
    stance: ToolStance,
}

impl<I: HandImpulse> ToolHandImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I, stance: ToolStance) -> Self {
        Self { inner, stance }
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
        if origin.print_armed_blueprint(world) {
            return true;
        }
        let manifest = origin.snapshot_manifest();
        let Some((relic, mold)) = SatchelBlockChoice::new(manifest).selected_block() else {
            return false;
        };
        let (eye, forward, foot_pos, _, _) = SightCapture::from_avatar(origin).aim_ray();
        if !world.place_molded_surface_block(eye, forward, foot_pos, mold) {
            return false;
        }
        let nozzle = origin.mounted_nozzle();
        let mut updated = manifest;
        updated.deduct_code_if_present(relic.code(), 1);
        origin.commit_manifest(updated);
        origin.mount_nozzle(nozzle);
        true
    }
}

impl<I: HandImpulse> HandImpulse for ToolHandImpulse<I> {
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
