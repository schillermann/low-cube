use world::McrnDartBlueprint;
use super::archive::BlueprintArchive;
use super::SavedBlueprint;

/// `BlueprintArchive` decorator merging compiled-in spacecraft blueprints (such as `MCRN DART`) with player storage (`1` field).
pub struct BundledBlueprints<A> {
    inner: A,
}

impl<A: BlueprintArchive> BundledBlueprints<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A) -> Self {
        Self { inner }
    }

    fn shipped_entries(&self) -> Vec<SavedBlueprint> {
        vec![SavedBlueprint::new(
            McrnDartBlueprint::TITLE.to_owned(),
            McrnDartBlueprint::new().craft(),
        )]
    }
}

impl<A: BlueprintArchive> BlueprintArchive for BundledBlueprints<A> {
    fn load_saved(&self) -> Vec<SavedBlueprint> {
        let mut entries = self.inner.load_saved();
        for bundled in self.shipped_entries() {
            let exists = entries
                .iter()
                .any(|e| e.title_text().eq_ignore_ascii_case(bundled.title_text()));
            if !exists {
                entries.push(bundled);
            }
        }
        entries.sort_by(|a, b| {
            a.title_text()
                .to_ascii_uppercase()
                .cmp(&b.title_text().to_ascii_uppercase())
        });
        entries
    }

    fn store(&mut self, entry: &SavedBlueprint) {
        self.inner.store(entry);
    }

    fn expunge(&mut self, title: &str) {
        self.inner.expunge(title);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::archive::MemoryBlueprints;

    #[test]
    fn bundled_blueprints_include_mcrn_dart_even_when_directory_empty() {
        let archive = BundledBlueprints::new(MemoryBlueprints::empty());
        let saved = archive.load_saved();
        let dart = saved
            .iter()
            .find(|e| e.title_text() == McrnDartBlueprint::TITLE)
            .expect("MCRN DART must be shipped as a built-in blueprint");
        assert!(dart.blueprint().drivable());
        assert!(dart.blueprint().spacefaring());
        assert!(dart.blueprint().attitude_capable());
        assert!(dart.blueprint().aerospace_framed());
        assert!(dart.blueprint().thermal_shielded());
        assert!(dart.blueprint().camera_equipped());
        assert!(dart.blueprint().wheel_ground_lift() > 0.20);
    }

    #[test]
    fn bundled_blueprints_do_not_duplicate_saved_mcrn_dart() {
        let mut mem = MemoryBlueprints::empty();
        mem.store(&SavedBlueprint::new(
            McrnDartBlueprint::TITLE.to_owned(),
            McrnDartBlueprint::new().craft(),
        ));
        let archive = BundledBlueprints::new(mem);
        let count = archive
            .load_saved()
            .iter()
            .filter(|e| e.title_text() == McrnDartBlueprint::TITLE)
            .count();
        assert_eq!(count, 1);
    }

    #[test]
    fn world_2_spawns_with_mcrn_dart_hanging_on_crane_when_present() {
        use std::path::PathBuf;
        use world::SatchelManifest;
        use crate::world_vault::{DiskWorldVault, RealmPort, WorldArchive, WorldSlug};

        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let worlds_dir = root.join("worlds");
        if !worlds_dir.join("world_2/chronicle.wal").exists() {
            return;
        }
        let vault = DiskWorldVault::at_path(worlds_dir, SatchelManifest::empty());
        let target_slug = WorldSlug::new("world_2".to_owned());
        let Some(spec) = vault.load_roster().into_iter().find(|s| s.same_slug(&target_slug)) else {
            return;
        };
        let world = vault.mount_solitary(&spec);
        let mut snaps = Vec::new();
        world.collect_sector_snapshots(&mut snaps);
        let dart_count = McrnDartBlueprint::new().craft().part_count();
        let dart_rig = snaps
            .iter()
            .flat_map(|s| s.columns().rigs().iter())
            .find(|rig| rig.craft_cells().len() == dart_count);
        let rig = dart_rig.expect("Expected MCRN DART hanging on crane in WORLD 2");
        let diagonal_legs = rig
            .craft_cells()
            .iter()
            .filter(|(_, _, _, stamp)| {
                world::BlockMedium::from_code(stamp[2]) == world::BlockMedium::LandingLeg
                    && world::MoldArchetype::from_code(stamp[0]) == world::MoldArchetype::VerticalChamfer
            })
            .count();
        assert_eq!(diagonal_legs, 4, "Expected 4 diagonal 45° X-stance landing legs on WORLD 2 MCRN DART");
    }
}
