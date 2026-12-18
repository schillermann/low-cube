mod roster;
mod throttled;
mod vault;

use std::collections::HashMap;
use world::{Callsign, SatchelManifest, SurvivorRecord, SurvivorWelcome};
pub use self::roster::RosterSheet;
pub use self::throttled::ThrottledSurvivors;
pub use self::vault::DiskVaultSurvivors;

/// Authoritative per-identity survivor inventory, locus, and disambiguated callsign store.
pub trait SurvivorStore: Send {
    fn admit_or_restore(&self, pubkey: [u8; 32]) -> SurvivorWelcome;
    fn lookup(&self, pubkey: [u8; 32]) -> Option<SurvivorRecord>;
    fn resolve_callsign(
        &self,
        pubkey: [u8; 32],
        desired: Callsign,
        active: &[([u8; 32], Callsign)],
    ) -> Callsign;
    fn note(&mut self, pubkey: [u8; 32], record: SurvivorRecord);
    fn seal(&mut self, pubkey: [u8; 32], record: SurvivorRecord);
    fn export_roster(&self, _out: &mut Vec<([u8; 32], SurvivorRecord)>) {}
    fn flush_tick(&mut self) {}
}

/// In-memory `SurvivorStore` mapping `[u8; 32]` public keys to `SurvivorRecord`s (`2` fields).
pub struct MemorySurvivors {
    records: HashMap<[u8; 32], SurvivorRecord>,
    starter_kit: SatchelManifest,
}

impl MemorySurvivors {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(records: HashMap<[u8; 32], SurvivorRecord>, starter_kit: SatchelManifest) -> Self {
        Self { records, starter_kit }
    }

    pub fn with_starter(starter_kit: SatchelManifest) -> Self {
        Self::new(HashMap::new(), starter_kit.sanitized())
    }

    pub fn empty() -> Self {
        Self::with_starter(SatchelManifest::starter_kit())
    }

    fn occupied_by_other(
        &self,
        pubkey: [u8; 32],
        candidate: Callsign,
        active: &[([u8; 32], Callsign)],
    ) -> bool {
        let in_store = self
            .records
            .iter()
            .any(|(&pk, rec)| pk != pubkey && rec.callsign().matches_case_insensitive(candidate));
        let in_active = active
            .iter()
            .any(|&(pk, cs)| pk != pubkey && cs.matches_case_insensitive(candidate));
        in_store || in_active
    }
}

impl SurvivorStore for MemorySurvivors {
    fn admit_or_restore(&self, pubkey: [u8; 32]) -> SurvivorWelcome {
        if let Some(&existing) = self.records.get(&pubkey) {
            SurvivorWelcome::Restored(existing)
        } else {
            SurvivorWelcome::FreshKit(self.starter_kit)
        }
    }

    fn lookup(&self, pubkey: [u8; 32]) -> Option<SurvivorRecord> {
        self.records.get(&pubkey).copied()
    }

    fn resolve_callsign(
        &self,
        pubkey: [u8; 32],
        desired: Callsign,
        active: &[([u8; 32], Callsign)],
    ) -> Callsign {
        let existing = self.records.get(&pubkey).map_or(Callsign::unnamed(), SurvivorRecord::callsign);
        if !desired.present() && existing.present() {
            return existing;
        }
        if !desired.present() {
            for ordinal in 1..100_000u32 {
                let candidate = Callsign::numbered_survivor(ordinal);
                if !self.occupied_by_other(pubkey, candidate, active) {
                    return candidate;
                }
            }
            return Callsign::numbered_survivor(1);
        }
        for ordinal in 1..100_000u32 {
            let candidate = desired.disambiguated(ordinal);
            if !self.occupied_by_other(pubkey, candidate, active) {
                return candidate;
            }
        }
        desired
    }

    fn note(&mut self, pubkey: [u8; 32], record: SurvivorRecord) {
        if pubkey != [0u8; 32] {
            self.records.insert(pubkey, record);
        }
    }

    fn seal(&mut self, pubkey: [u8; 32], record: SurvivorRecord) {
        self.note(pubkey, record);
    }

    fn export_roster(&self, out: &mut Vec<([u8; 32], SurvivorRecord)>) {
        out.clear();
        out.extend(self.records.iter().map(|(&k, &v)| (k, v)));
        out.sort_by(|a, b| a.1.callsign().as_str().cmp(b.1.callsign().as_str()).then_with(|| a.0.cmp(&b.0)));
    }
}
