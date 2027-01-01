use shipyard::{
    EarthCapsuleBlueprint, McrnDartBlueprint, UnnAscentPodBlueprint, UnnOrbitalPodBlueprint,
    UnnVanguardBlueprint,
};
use super::archive::BlueprintArchive;
use super::SavedBlueprint;

/// `BlueprintArchive` decorator merging compiled-in spacecraft blueprints (such as `MCRN DART` and UNN rockets) with player storage (`1` field).
pub struct BundledBlueprints<A> {
    inner: A,
}

impl<A: BlueprintArchive> BundledBlueprints<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A) -> Self {
        Self { inner }
    }

    fn shipped_entries(&self) -> Vec<SavedBlueprint> {
        vec![
            SavedBlueprint::new(EarthCapsuleBlueprint::TITLE.to_owned(), EarthCapsuleBlueprint::new().craft()),
            SavedBlueprint::new(McrnDartBlueprint::TITLE.to_owned(), McrnDartBlueprint::new().craft()),
            SavedBlueprint::new(UnnVanguardBlueprint::TITLE.to_owned(), UnnVanguardBlueprint::new().craft()),
            SavedBlueprint::new(UnnAscentPodBlueprint::TITLE.to_owned(), UnnAscentPodBlueprint::new().craft()),
            SavedBlueprint::new(UnnOrbitalPodBlueprint::TITLE.to_owned(), UnnOrbitalPodBlueprint::new().craft()),
        ]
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
#[path = "bundled_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tes_world_tests.rs"]
mod tes_world_tests;
