use std::path::Path;
use world::{FactionOrigin, SolarProportions, WorldSeed};
use crate::toml_document::TomlDocument;
use super::domain::{WorldSlug, WorldTitle};
use super::seed_scale::{ScaleTier, SeedPhrase};

/// Immutable generation parameters (scale, seed, starting faction) locked at world creation (`3` fields).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldGenesis {
    tier: ScaleTier,
    phrase: SeedPhrase,
    faction: FactionOrigin,
}

impl WorldGenesis {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(tier: ScaleTier, phrase: SeedPhrase, faction: FactionOrigin) -> Self {
        Self { tier, phrase, faction }
    }
}

/// Immutable descriptor of a player-created world composed exclusively of domain objects (`3` fields).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldSpec {
    slug: WorldSlug,
    title: WorldTitle,
    genesis: WorldGenesis,
}

impl WorldSpec {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_genesis(slug: WorldSlug, title: WorldTitle, genesis: WorldGenesis) -> Self {
        Self { slug, title, genesis }
    }

    pub const fn with_faction(
        slug: WorldSlug,
        title: WorldTitle,
        tier: ScaleTier,
        phrase: SeedPhrase,
        faction: FactionOrigin,
    ) -> Self {
        Self::from_genesis(slug, title, WorldGenesis::new(tier, phrase, faction))
    }

    pub const fn new(
        slug: WorldSlug,
        title: WorldTitle,
        tier: ScaleTier,
        phrase: SeedPhrase,
    ) -> Self {
        Self::with_faction(slug, title, tier, phrase, FactionOrigin::Utn)
    }

    pub const fn slug(&self) -> &WorldSlug {
        &self.slug
    }

    pub const fn faction(&self) -> FactionOrigin {
        self.genesis.faction
    }

    pub fn with_slug(&self, slug: WorldSlug) -> Self {
        Self::from_genesis(slug, self.title.clone(), self.genesis.clone())
    }

    pub fn same_slug(&self, candidate: &WorldSlug) -> bool {
        self.slug.matches(candidate)
    }

    pub fn announce_portal_banner(&self) {
        self.title.announce_portal_banner();
    }

    #[cfg(test)]
    pub fn matches_spec(&self, title: &str, blocks: u32, seed_label: &str, seed: WorldSeed) -> bool {
        self.title.matches_text(title)
            && self.genesis.tier.blocks() == blocks
            && self.genesis.phrase.matches_label(seed_label)
            && self.genesis.phrase.seed() == seed
    }

    pub fn continue_badge(&self) -> String {
        self.title.short_badge()
    }

    pub fn dossier_summary(&self) -> (String, String) {
        (
            self.title.short_label(),
            format!(
                "{} // {} // {}",
                self.genesis.faction.tag(),
                self.genesis.tier.compact_label(),
                self.genesis.phrase.short_label(),
            ),
        )
    }

    pub fn roster_button_label(&self, active: bool) -> String {
        let summary = format!(
            "[{}] {}  |  {}  |  SEED {}",
            self.genesis.faction.tag(),
            self.title.short_label(),
            self.genesis.tier.compact_label(),
            self.genesis.phrase.short_label(),
        );
        if active {
            format!("[ACTIVE] {summary}")
        } else {
            summary
        }
    }

    /// Resolves `SolarProportions` through the `SeededCosmos<EpsteinReachCosmos<...>>` decorator chain.
    pub fn proportions(&self, belt_density: f32) -> SolarProportions {
        self.genesis.tier.cosmos_scale(belt_density, self.genesis.phrase.seed()).proportions()
    }

    pub fn write_manifest(&self, root: &Path, created_epoch: u64, played_epoch: u64) {
        let dir = self.slug.directory_in(root);
        std::fs::create_dir_all(&dir).expect("Failed to create world save directory");
        let mut content = String::from("[world]\n");
        self.title.inscribe_toml(&mut content);
        self.genesis.faction.inscribe_toml(&mut content);
        self.genesis.tier.inscribe_toml(&mut content);
        self.genesis.phrase.inscribe_toml(&mut content);
        content.push_str(&format!("created_epoch = {created_epoch}\n"));
        content.push_str(&format!("last_played_epoch = {played_epoch}\n"));
        std::fs::write(dir.join("world.toml"), content).expect("Failed to write world.toml");
    }

    pub fn stamp_played(&self, root: &Path, played_epoch: u64) {
        let manifest = self.slug.directory_in(root).join("world.toml");
        let created = manifest
            .to_str()
            .and_then(TomlDocument::from_file)
            .and_then(|doc| doc.section_property("world", "created_epoch", true))
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|&v| v > 0)
            .unwrap_or(played_epoch);
        self.write_manifest(root, created, played_epoch);
    }

    pub fn from_toml(slug: WorldSlug, doc: &TomlDocument) -> Option<(Self, u64)> {
        let raw_name = doc.section_property("world", "name", true)?;
        let title = WorldTitle::sanitized(&raw_name);
        if title.blank() {
            return None;
        }
        let faction = doc
            .section_property("world", "faction", true)
            .and_then(|v| FactionOrigin::from_code(&v))
            .unwrap_or(FactionOrigin::Utn);
        let tier = ScaleTier::clamped(
            doc.section_property("world", "size", true)
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(1),
        );
        let seed_bits = doc
            .section_property("world", "seed", true)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let raw_label = doc.section_property("world", "seed_label", true).unwrap_or_default();
        let phrase = SeedPhrase::rehydrated(WorldSeed::new(seed_bits), &raw_label);
        let created = doc
            .section_property("world", "created_epoch", true)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let played = doc
            .section_property("world", "last_played_epoch", true)
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|&v| v > 0)
            .unwrap_or(created);
        Some((Self::with_faction(slug, title, tier, phrase, faction), played))
    }
}
