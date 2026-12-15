use world::{BlockMedium, PlanetaryWorld, PlannedMount};
use crate::avatar::Avatar;
use super::nozzle_notice::ToolDeck;

/// Narrow polymorphic contract initiating a bottom-to-top construction stream in `ToolDeck`.
pub(super) trait BuildSeed {
    fn ignite(&self, deck: &mut ToolDeck) -> bool;
}

/// Null-Object `BuildSeed` refusing construction when no 3D block marker is visible (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SilentSeed;

impl SilentSeed {
    /// Primary constructor doing nothing except returning the silent seed.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl BuildSeed for SilentSeed {
    fn ignite(&self, deck: &mut ToolDeck) -> bool {
        *deck = deck.without_stream();
        false
    }
}

/// Leaf `BuildSeed` starting bottom-to-top hologram materialization at the resolved `PlannedMount` (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct PlannedSeed {
    planned: PlannedMount,
}

impl PlannedSeed {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(planned: PlannedMount) -> Self {
        Self { planned }
    }
}

impl BuildSeed for PlannedSeed {
    fn ignite(&self, deck: &mut ToolDeck) -> bool {
        *deck = deck.with_build(self.planned);
        false
    }
}

/// Narrow polymorphic contract committing a block strictly at a resolved 3D `PlannedMount` marker.
pub(super) trait MarkerMount {
    fn commit(&self, origin: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) -> bool;
}

/// Leaf `MarkerMount` committing the visible `PlannedMount` marker directly into the world (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct PlannedBlockMount {
    planned: PlannedMount,
}

impl PlannedBlockMount {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(planned: PlannedMount) -> Self {
        Self { planned }
    }
}

impl MarkerMount for PlannedBlockMount {
    fn commit(&self, _origin: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) -> bool {
        self.planned.mount_into(world)
    }
}

/// Pure-OOP `MarkerMount` decorator deducting the mounted block's medium from the satchel while keeping the nozzle (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SatchelDeductedMount<M: MarkerMount> {
    inner: M,
    medium: BlockMedium,
}

impl<M: MarkerMount> SatchelDeductedMount<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: M, medium: BlockMedium) -> Self {
        Self { inner, medium }
    }
}

impl<M: MarkerMount> MarkerMount for SatchelDeductedMount<M> {
    fn commit(&self, origin: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) -> bool {
        if !self.inner.commit(origin, world) {
            return false;
        }
        let nozzle = origin.mounted_nozzle();
        let mut updated = origin.snapshot_manifest();
        updated.deduct_medium_if_present(self.medium);
        origin.commit_manifest(updated);
        origin.mount_nozzle(nozzle);
        true
    }
}

/// Pure-OOP `MarkerMount` decorator synchronizing the avatar's tripod sight whenever a `FieldCamera` is mounted (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct TripodSyncedMount<M: MarkerMount> {
    inner: M,
    medium: BlockMedium,
}

impl<M: MarkerMount> TripodSyncedMount<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: M, medium: BlockMedium) -> Self {
        Self { inner, medium }
    }
}

impl<M: MarkerMount> MarkerMount for TripodSyncedMount<M> {
    fn commit(&self, origin: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) -> bool {
        if !self.inner.commit(origin, world) {
            return false;
        }
        if self.medium == BlockMedium::FieldCamera {
            origin.sync_placed_tripod(world);
        }
        true
    }
}

/// Pure-OOP `MarkerMount` decorator prioritizing an armed Glass-Slate blueprint marker before satchel blocks (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct BlueprintFirstMount<M: MarkerMount> {
    fallback: M,
}

impl<M: MarkerMount> BlueprintFirstMount<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(fallback: M) -> Self {
        Self { fallback }
    }
}

impl<M: MarkerMount> MarkerMount for BlueprintFirstMount<M> {
    fn commit(&self, origin: &mut dyn Avatar, world: &mut dyn PlanetaryWorld) -> bool {
        if origin.print_armed_blueprint(world) {
            return true;
        }
        self.fallback.commit(origin, world)
    }
}
