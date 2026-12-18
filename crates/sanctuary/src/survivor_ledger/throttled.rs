use std::collections::HashMap;
use world::{Callsign, SurvivorRecord, SurvivorWelcome};
use super::SurvivorStore;

const CHECKPOINT_STRIDE_SQ: f32 = 64.0;

/// `SurvivorStore` decorator throttling live `note()` disk writes against the last persisted record while always passing `seal()` through (`2` fields).
pub struct ThrottledSurvivors<S> {
    origin: S,
    persisted: HashMap<[u8; 32], SurvivorRecord>,
}

impl<S> ThrottledSurvivors<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, persisted: HashMap<[u8; 32], SurvivorRecord>) -> Self {
        Self { origin, persisted }
    }
}

impl<S: SurvivorStore> ThrottledSurvivors<S> {
    /// Secondary constructor seeding the persisted watermark from `origin`'s replayed roster.
    pub fn wrapping(origin: S) -> Self {
        let mut entries = Vec::new();
        origin.export_roster(&mut entries);
        let persisted = entries.into_iter().collect();
        Self::new(origin, persisted)
    }

    fn warrants_disk_note(&self, pubkey: [u8; 32], record: SurvivorRecord) -> bool {
        match self.persisted.get(&pubkey) {
            None => true,
            Some(prev) => record.diverged_from(prev, CHECKPOINT_STRIDE_SQ),
        }
    }
}

impl<S: SurvivorStore> SurvivorStore for ThrottledSurvivors<S> {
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
        if self.warrants_disk_note(pubkey, record) {
            self.origin.note(pubkey, record);
            self.persisted.insert(pubkey, record);
        }
    }

    fn seal(&mut self, pubkey: [u8; 32], record: SurvivorRecord) {
        if pubkey == [0u8; 32] {
            return;
        }
        self.origin.seal(pubkey, record);
        self.persisted.insert(pubkey, record);
    }

    fn export_roster(&self, out: &mut Vec<([u8; 32], SurvivorRecord)>) {
        self.origin.export_roster(out);
    }

    fn flush_tick(&mut self) {
        self.origin.flush_tick();
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use world::{Callsign, CosmicFrame, CraftIdentity, SatchelManifest, SurvivorLocus, SurvivorRecord};
    use super::*;
    use crate::survivor_ledger::{DiskVaultSurvivors, MemorySurvivors};

    fn temp_vault(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("lc_throttled_{tag}_{nanos}.survivors"))
    }

    #[test]
    fn throttled_survivors_accumulates_small_steps_seals_short_moves_and_compacts_on_reopen() {
        let path = temp_vault("stride_seal_compact");
        let pk = [0x42u8; 32];
        let kit = SatchelManifest::starter_kit();
        {
            let disk = DiskVaultSurvivors::replay_and_open(&path, MemorySurvivors::with_starter(kit)).expect("open");
            let mut store = ThrottledSurvivors::wrapping(disk);
            store.seal(pk, SurvivorRecord::with_callsign(CosmicFrame::earth(), Vec3::ZERO, kit, Callsign::sanitized("Ada")));
            // 50 tiny 0.2m steps = 10.0m cumulative (> 8m threshold) must persist even without seal
            for i in 1..=50 {
                let rec = SurvivorRecord::with_callsign(
                    CosmicFrame::earth(),
                    Vec3::new((i as f32) * 0.2, 0.0, 0.0),
                    kit,
                    Callsign::sanitized("Ada"),
                );
                store.note(pk, rec);
            }
            // A final 0.3m step into a helmed cockpit must ALWAYS persist via seal()
            let final_locus = SurvivorLocus::helmed(
                CosmicFrame::earth(),
                Vec3::new(10.3, 0.0, 0.0),
                CraftIdentity::new(0xDEAD_BEEF),
                1,
            );
            store.seal(pk, SurvivorRecord::at_locus(final_locus, kit, Callsign::sanitized("Ada")));
        }

        let size_before_compact = std::fs::metadata(&path).expect("meta before").len();
        let reopened = DiskVaultSurvivors::replay_and_open(&path, MemorySurvivors::with_starter(kit)).expect("reopen");
        let restored = reopened.lookup(pk).expect("restored");
        assert!((restored.position().x - 10.3).abs() < 1e-4);
        assert_eq!(restored.stance(), world::SurvivorStance::helmed(CraftIdentity::new(0xDEAD_BEEF), 1));
        let size_after_compact = std::fs::metadata(&path).expect("meta after").len();
        assert!(
            size_after_compact < size_before_compact,
            "Reopening survivor WAL must compact superseded entries ({size_before_compact} -> {size_after_compact})"
        );

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{}.toml", path.display()));
    }
}
