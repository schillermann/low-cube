use std::path::{Path, PathBuf};
use world::{Callsign, SurvivorRecord, SurvivorWelcome};
use crate::chronicle_decorators::{CleanHeaderTape, Lz4VaultTape, VaultJournal, VaultStream, VaultTape};
use super::{RosterSheet, SurvivorStore};

struct SurvivorEntry {
    pubkey: [u8; 32],
    record: SurvivorRecord,
}

impl SurvivorEntry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(pubkey: [u8; 32], record: SurvivorRecord) -> Self {
        Self { pubkey, record }
    }

    fn encoded(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(128);
        payload.extend_from_slice(&self.pubkey);
        self.record.inscribe(&mut payload);
        payload
    }
}

/// SSD write-ahead `SurvivorStore` decorator compacting on open and persisting every accepted checkpoint (`4` fields).
pub struct DiskVaultSurvivors<S> {
    origin: S,
    vault_path: PathBuf,
    stream: VaultStream,
    dirty: bool,
}

impl<S> DiskVaultSurvivors<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_stream(origin: S, vault_path: PathBuf, stream: VaultStream, dirty: bool) -> Self {
        Self { origin, vault_path, stream, dirty }
    }

    pub const fn new(origin: S, vault_path: PathBuf) -> Self {
        Self::with_stream(origin, vault_path, VaultStream::Dormant, false)
    }
}

impl<S: SurvivorStore> DiskVaultSurvivors<S> {
    fn sync_roster_sheet(&self) {
        let mut entries = Vec::new();
        self.origin.export_roster(&mut entries);
        RosterSheet::for_vault(&self.vault_path).write(&entries);
    }

    fn append_frame(&mut self, pubkey: [u8; 32], record: SurvivorRecord) {
        let payload = SurvivorEntry::new(pubkey, record).encoded();
        self.stream.write_frame(&self.vault_path, &payload);
        self.dirty = true;
    }

    /// Replays LZ4-compressed `LCWAL03` frames into `origin`, compacts superseded entries, and opens `path` for append.
    pub fn replay_and_open(path: impl AsRef<Path>, mut origin: S) -> std::io::Result<Self> {
        let vault_path = path.as_ref().to_path_buf();
        let tape = CleanHeaderTape::new(Lz4VaultTape::new(vault_path.clone()), vault_path.clone());
        let mut replayed = 0usize;
        if let VaultJournal::Frames(frames) = tape.read_journal()? {
            replayed = frames.len();
            for slice in frames {
                if slice.len() > 32 {
                    let mut pubkey = [0u8; 32];
                    pubkey.copy_from_slice(&slice[..32]);
                    if let Some((record, _)) = SurvivorRecord::decode(&slice[32..]) {
                        origin.note(pubkey, record);
                    }
                }
            }
        }
        let mut latest = Vec::new();
        origin.export_roster(&mut latest);
        if replayed > latest.len() {
            let compacted: Vec<Vec<u8>> = latest
                .iter()
                .map(|&(pk, rec)| SurvivorEntry::new(pk, rec).encoded())
                .collect();
            tape.rewrite_frames(&compacted)?;
        }
        let stream = tape.open_stream()?;
        let built = Self::with_stream(origin, vault_path, stream, false);
        built.sync_roster_sheet();
        Ok(built)
    }
}

impl<S> Drop for DiskVaultSurvivors<S> {
    fn drop(&mut self) {
        self.stream.flush_pending();
    }
}

impl<S: SurvivorStore> SurvivorStore for DiskVaultSurvivors<S> {
    fn admit_or_restore(&self, pubkey: [u8; 32]) -> SurvivorWelcome {
        self.origin.admit_or_restore(pubkey)
    }

    fn lookup(&self, pubkey: [u8; 32]) -> Option<SurvivorRecord> {
        self.origin.lookup(pubkey)
    }

    fn resolve_callsign(
        &self,
        pubkey: [u8; 32],
        desired: Callsign,
        active: &[([u8; 32], Callsign)],
    ) -> Callsign {
        self.origin.resolve_callsign(pubkey, desired, active)
    }

    fn note(&mut self, pubkey: [u8; 32], record: SurvivorRecord) {
        if pubkey == [0u8; 32] {
            return;
        }
        self.origin.note(pubkey, record);
        self.append_frame(pubkey, record);
    }

    fn seal(&mut self, pubkey: [u8; 32], record: SurvivorRecord) {
        if pubkey == [0u8; 32] {
            return;
        }
        self.origin.seal(pubkey, record);
        self.append_frame(pubkey, record);
        self.stream.flush_pending();
        self.sync_roster_sheet();
        self.dirty = false;
    }

    fn export_roster(&self, out: &mut Vec<([u8; 32], SurvivorRecord)>) {
        self.origin.export_roster(out);
    }

    fn flush_tick(&mut self) {
        if self.dirty {
            self.stream.flush_pending();
            self.sync_roster_sheet();
            self.dirty = false;
        }
        self.origin.flush_tick();
    }
}
