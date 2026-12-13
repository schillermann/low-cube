use std::collections::HashSet;
use std::path::{Path, PathBuf};
use world::{CraftIdentity, PlanetaryWorld, WorldFact};
use crate::chronicle_log::ChronicleStore;
use crate::settled_stream::{DirectFactStream, FactStream, FleetHistoryFold, SettledFactStream};
pub use crate::vault_stream::{CleanHeaderTape, FactTape, Lz4VaultTape, VaultJournal, VaultStream, VaultTape};

/// `ChronicleStore` decorator deduplicating idempotent stratum disclosures and vehicle blueprint commissions.
pub struct CompactedChronicle<S> {
    origin: S,
    disclosed_strata: HashSet<(u16, u8, i32, i32, i32)>,
    commissioned_crafts: HashSet<CraftIdentity>,
}

impl<S> CompactedChronicle<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        origin: S,
        disclosed_strata: HashSet<(u16, u8, i32, i32, i32)>,
        commissioned_crafts: HashSet<CraftIdentity>,
    ) -> Self {
        Self { origin, disclosed_strata, commissioned_crafts }
    }

    pub fn wrapping(origin: S) -> Self {
        Self::new(origin, HashSet::new(), HashSet::new())
    }

    fn redundant(&mut self, body_code: u16, fact: &WorldFact) -> bool {
        match fact {
            WorldFact::StratumDisclosed { face, stratum } => {
                let key = stratum.transfer(|u, v, elev, _| (body_code, *face, u, v, elev));
                !self.disclosed_strata.insert(key)
            }
            WorldFact::CraftCommissioned { blueprint } if blueprint.identity().assigned() => {
                !self.commissioned_crafts.insert(blueprint.identity())
            }
            WorldFact::OffWorld { body, fact: inner } => self.redundant(body.raw_code(), inner),
            _ => false,
        }
    }
}

impl<S: ChronicleStore> ChronicleStore for CompactedChronicle<S> {
    fn total(&self) -> u32 {
        self.origin.total()
    }

    fn record(&mut self, fact: WorldFact) {
        if !fact.durable() || self.redundant(0, &fact) {
            return;
        }
        self.origin.record(fact);
    }

    fn batch_from(&self, ack_seq: u32) -> Option<(u32, Vec<WorldFact>)> {
        self.origin.batch_from(ack_seq)
    }

    fn fact_at(&self, index: usize) -> Option<&WorldFact> {
        self.origin.fact_at(index)
    }

    fn supersede(&mut self, index: u32) {
        self.origin.supersede(index);
    }

    fn compact_sectors(&mut self, earth_half: f32, world: &mut dyn PlanetaryWorld) -> Vec<u32> {
        self.origin.compact_sectors(earth_half, world)
    }

    fn flush_tick(&mut self) {
        self.origin.flush_tick();
    }
}

/// Append-only buffered SSD write-ahead journal decorator persisting durable `WorldFact`s across server restarts.
pub struct DiskVaultChronicle<S> {
    origin: S,
    journal_path: PathBuf,
    stream: Box<dyn FactStream>,
    dirty: bool,
}

impl<S> DiskVaultChronicle<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) fn with_fact_stream(
        origin: S,
        journal_path: PathBuf,
        stream: Box<dyn FactStream>,
        dirty: bool,
    ) -> Self {
        Self { origin, journal_path, stream, dirty }
    }

    pub fn with_stream(origin: S, journal_path: PathBuf, stream: VaultStream, dirty: bool) -> Self {
        let settled = SettledFactStream::wrapping(DirectFactStream::new(stream));
        Self::with_fact_stream(origin, journal_path, Box::new(settled), dirty)
    }

    pub fn new(origin: S, journal_path: PathBuf) -> Self {
        Self::with_stream(origin, journal_path, VaultStream::Dormant, false)
    }
}

impl<S> Drop for DiskVaultChronicle<S> {
    fn drop(&mut self) {
        self.stream.flush_pending();
    }
}

impl<S: ChronicleStore> DiskVaultChronicle<S> {
    /// Replays existing WAL entries onto `world` + `origin`, compacting historical raycast logs into `SectorSnapshot`s.
    pub fn replay_and_open(
        path: impl AsRef<Path>,
        mut origin: S,
        world: &mut dyn PlanetaryWorld,
    ) -> std::io::Result<Self> {
        let journal_path = path.as_ref().to_path_buf();
        let tape = FactTape::new(CleanHeaderTape::new(
            Lz4VaultTape::new(journal_path.clone()),
            journal_path.clone(),
        ));
        let decoded = tape.read_facts()?;
        if !decoded.is_empty() {
            FleetHistoryFold::new()
                .fold(decoded)
                .replay_into(world, &tape, &mut origin)?;
        }
        let stream = tape.open_stream()?;
        Ok(Self::with_stream(origin, journal_path, stream, false))
    }
}

impl<S: ChronicleStore> ChronicleStore for DiskVaultChronicle<S> {
    fn total(&self) -> u32 {
        self.origin.total()
    }

    fn record(&mut self, fact: WorldFact) {
        let before = self.origin.total();
        self.origin.record(fact.clone());
        if self.origin.total() > before {
            self.stream.write_fact(&self.journal_path, &fact);
            self.dirty = true;
        }
    }

    fn batch_from(&self, ack_seq: u32) -> Option<(u32, Vec<WorldFact>)> {
        self.origin.batch_from(ack_seq)
    }

    fn fact_at(&self, index: usize) -> Option<&WorldFact> {
        self.origin.fact_at(index)
    }

    fn supersede(&mut self, index: u32) {
        self.origin.supersede(index);
    }

    fn compact_sectors(&mut self, earth_half: f32, world: &mut dyn PlanetaryWorld) -> Vec<u32> {
        self.origin.compact_sectors(earth_half, world)
    }

    fn flush_tick(&mut self) {
        if self.dirty {
            self.stream.flush_pending();
            self.dirty = false;
        }
        self.origin.flush_tick();
    }
}
