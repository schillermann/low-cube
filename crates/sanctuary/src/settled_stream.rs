use std::collections::{HashMap, HashSet};
use std::path::Path;
use world::{CraftIdentity, PlanetaryWorld, WorldFact};
use crate::chronicle_log::ChronicleStore;
use crate::fleet_ledger::FleetLedger;
use crate::fleet_replay::FleetReplayWorld;
use crate::vault_stream::{FactTape, VaultStream, VaultTape};

/// Focused streaming contract writing durable `WorldFact`s to an append-only WAL sink.
pub(crate) trait FactStream: Send {
    fn write_fact(&mut self, path: &Path, fact: &WorldFact);
    fn flush_pending(&mut self);
}

/// Core `FactStream` inscribing every fact directly into an LZ4 `VaultStream` (`1` field).
pub(crate) struct DirectFactStream {
    stream: VaultStream,
}

impl DirectFactStream {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(stream: VaultStream) -> Self {
        Self { stream }
    }
}

impl FactStream for DirectFactStream {
    fn write_fact(&mut self, path: &Path, fact: &WorldFact) {
        let mut payload = Vec::with_capacity(64);
        fact.inscribe(&mut payload);
        self.stream.write_frame(path, &payload);
    }

    fn flush_pending(&mut self) {
        self.stream.flush_pending();
    }
}

/// Declarative classifier inspecting whether a `WorldFact` opens or settles a helm lease (`1` field).
pub(crate) struct HelmFactLease<'a> {
    fact: &'a WorldFact,
}

impl<'a> HelmFactLease<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(fact: &'a WorldFact) -> Self {
        Self { fact }
    }

    pub(crate) fn claimed_craft(&self) -> Option<CraftIdentity> {
        match self.fact {
            WorldFact::HelmClaimed { craft, .. } | WorldFact::RigUndocked { craft, .. } if craft.assigned() => {
                Some(*craft)
            }
            WorldFact::OffWorld { fact: inner, .. } => Self::new(inner).claimed_craft(),
            _ => None,
        }
    }

    pub(crate) fn docked_craft(&self) -> Option<CraftIdentity> {
        match self.fact {
            WorldFact::CraftDockedOnRig { craft, .. } if craft.assigned() => Some(*craft),
            WorldFact::OffWorld { fact: inner, .. } => Self::new(inner).docked_craft(),
            _ => None,
        }
    }

    pub(crate) fn released_craft(&self) -> Option<CraftIdentity> {
        match self.fact {
            WorldFact::HelmReleased { craft, .. } if craft.assigned() => Some(*craft),
            WorldFact::GridBodyState { state } if state.identity().assigned() => Some(state.identity()),
            WorldFact::CraftDockedOnRig { craft, .. } if craft.assigned() => Some(*craft),
            WorldFact::OffWorld { fact: inner, .. } => Self::new(inner).released_craft(),
            _ => None,
        }
    }
}

/// Transactional `FactStream` decorator buffering uncommitted `HelmClaimed` leases until `HelmReleased` commits (`2` fields).
pub(crate) struct SettledFactStream<F> {
    origin: F,
    pending_claims: HashMap<CraftIdentity, WorldFact>,
}

impl<F> SettledFactStream<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: F, pending_claims: HashMap<CraftIdentity, WorldFact>) -> Self {
        Self { origin, pending_claims }
    }

    pub(crate) fn wrapping(origin: F) -> Self {
        Self::new(origin, HashMap::new())
    }
}

impl<F: FactStream> FactStream for SettledFactStream<F> {
    fn write_fact(&mut self, path: &Path, fact: &WorldFact) {
        let lease = HelmFactLease::new(fact);
        if let Some(craft) = lease.claimed_craft() {
            self.pending_claims.entry(craft).or_insert_with(|| fact.clone());
            return;
        }
        if let Some(craft) = lease.released_craft() {
            if let Some(claim) = self.pending_claims.remove(&craft) {
                self.origin.write_fact(path, &claim);
            }
        }
        self.origin.write_fact(path, fact);
    }

    fn flush_pending(&mut self) {
        self.origin.flush_pending();
    }
}

/// Self-contained cold-boot WAL replay plan applying folded fleet history directly to world, tape, and chronicle (`3` fields).
pub(crate) struct FoldedChronicle {
    replay_facts: Vec<WorldFact>,
    stored_facts: Vec<WorldFact>,
    orphaned_claims: bool,
}

impl FoldedChronicle {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        replay_facts: Vec<WorldFact>,
        stored_facts: Vec<WorldFact>,
        orphaned_claims: bool,
    ) -> Self {
        Self { replay_facts, stored_facts, orphaned_claims }
    }

    pub(crate) fn replay_into<T: VaultTape, S: ChronicleStore>(
        self,
        world: &mut dyn PlanetaryWorld,
        tape: &FactTape<T>,
        origin: &mut S,
    ) -> std::io::Result<()> {
        let mut fleet = FleetLedger::empty();
        let mut detached_crane = false;
        {
            let mut replay_world = FleetReplayWorld::new(world, &mut fleet);
            for fact in &self.replay_facts {
                let applied = fact.enact_on(&mut replay_world);
                let lease = HelmFactLease::new(fact);
                if applied && (lease.claimed_craft().is_some() || lease.docked_craft().is_some()) {
                    detached_crane = true;
                }
            }
        }
        let mut stale_disc = Vec::new();
        world.drain_disclosures(&mut stale_disc);
        let foldable_count = self.stored_facts.iter().filter(|f| f.snapshot_foldable()).count();
        if foldable_count >= 8 || detached_crane {
            let compacted = self.snapshot_log(world);
            tape.rewrite_facts(&compacted)?;
            for fact in compacted {
                origin.record(fact);
            }
        } else {
            if self.orphaned_claims {
                tape.rewrite_facts(&self.stored_facts)?;
            }
            for fact in self.stored_facts {
                origin.record(fact);
            }
        }
        Ok(())
    }

    fn snapshot_log(self, world: &mut dyn PlanetaryWorld) -> Vec<WorldFact> {
        let mut out = Vec::new();
        for fact in self.stored_facts {
            if let WorldFact::RigBlueprintBuilt { ref blueprint, .. } = fact {
                if blueprint.identity().assigned() {
                    out.push(WorldFact::CraftCommissioned { blueprint: blueprint.clone() });
                }
            } else if let WorldFact::OffWorld { ref fact, .. } = fact {
                if let WorldFact::RigBlueprintBuilt { ref blueprint, .. } = **fact {
                    if blueprint.identity().assigned() {
                        out.push(WorldFact::CraftCommissioned { blueprint: blueprint.clone() });
                    }
                }
            }
            if !fact.snapshot_foldable() {
                out.push(fact);
            }
        }
        let mut earth_snaps = Vec::new();
        world.collect_sector_snapshots(&mut earth_snaps);
        for snapshot in earth_snaps {
            out.push(WorldFact::SectorSnapshot { snapshot });
        }
        let mut off_snaps = Vec::new();
        world.collect_offworld_snapshots(&mut off_snaps);
        for (body, snapshot) in off_snaps {
            out.push(WorldFact::OffWorld { body, fact: Box::new(WorldFact::SectorSnapshot { snapshot }) });
        }
        out
    }
}

/// Crash-safe WAL fleet-history fold dropping orphaned `HelmClaimed` leases while preserving committed departures (`0` fields).
pub(crate) struct FleetHistoryFold;

impl FleetHistoryFold {
    /// Primary constructor initializing the crash-safe WAL fleet history fold.
    pub(crate) const fn new() -> Self {
        Self
    }

    pub(crate) fn fold(&self, facts: Vec<WorldFact>) -> FoldedChronicle {
        let mut last_settle_idx = HashMap::<CraftIdentity, usize>::new();
        let mut last_dock_idx = HashMap::<CraftIdentity, usize>::new();
        for (idx, fact) in facts.iter().enumerate() {
            let lease = HelmFactLease::new(fact);
            if let Some(craft) = lease.released_craft() {
                last_settle_idx.insert(craft, idx);
            }
            if let Some(craft) = lease.docked_craft() {
                last_dock_idx.insert(craft, idx);
            }
        }
        let mut replay_facts = Vec::with_capacity(facts.len());
        let mut stored_facts = Vec::with_capacity(facts.len());
        let mut kept_claim = HashSet::<CraftIdentity>::new();
        let mut orphaned_claims = false;

        for (idx, fact) in facts.into_iter().enumerate() {
            let lease = HelmFactLease::new(&fact);
            if let Some(craft) = lease.claimed_craft() {
                let committed = last_settle_idx.get(&craft).is_some_and(|&settle| settle > idx);
                if !committed {
                    orphaned_claims = true;
                } else if kept_claim.insert(craft) {
                    replay_facts.push(fact);
                }
                continue;
            }
            if let Some(craft) = lease.docked_craft() {
                if last_settle_idx.get(&craft).is_some_and(|&s| s == idx) {
                    replay_facts.push(fact);
                }
                continue;
            }
            if let Some(craft) = lease.released_craft() {
                let docked_later = last_dock_idx.get(&craft).is_some_and(|&d| d > idx);
                if docked_later {
                    replay_facts.push(fact);
                    continue;
                }
                if last_settle_idx.get(&craft).is_some_and(|&settle| settle != idx) {
                    continue;
                }
            }
            replay_facts.push(fact.clone());
            stored_facts.push(fact);
        }
        FoldedChronicle::new(replay_facts, stored_facts, orphaned_claims)
    }
}
