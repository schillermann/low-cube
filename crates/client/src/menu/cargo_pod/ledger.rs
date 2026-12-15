use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use world::{AimedFace, RelicCatalog, SatchelManifest, RELIC_SLOT_COUNT};

/// Quantized `0.5 m` world-space block coordinate identifying a placed `CargoPod` (`1` field).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CargoAnchor {
    coords: (i32, i32, i32),
}

impl CargoAnchor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(coords: (i32, i32, i32)) -> Self {
        Self { coords }
    }

    pub fn from_aimed(face: AimedFace) -> Self {
        face.transfer(|center, normal, _, _| {
            let block_center = center - normal * AimedFace::HALF_SPAN;
            let q = |v: f32| (v * 2.0).round() as i32;
            Self::new((q(block_center.x), q(block_center.y), q(block_center.z)))
        })
    }

    pub fn same_footprint(self, other: Self) -> bool {
        let ((ax, ay, az), (bx, by, bz)) = (self.coords, other.coords);
        (ax - bx).abs() <= 2 && (ay - by).abs() <= 1 && (az - bz).abs() <= 2
    }

    pub fn format_key(self) -> String {
        let (x, y, z) = self.coords;
        format!("{x}_{y}_{z}")
    }

    pub fn parse_key(raw: &str) -> Option<Self> {
        let mut parts = raw.trim().split('_');
        let x = parts.next()?.parse::<i32>().ok()?;
        let y = parts.next()?.parse::<i32>().ok()?;
        let z = parts.next()?.parse::<i32>().ok()?;
        parts.next().is_none().then_some(Self::new((x, y, z)))
    }
}

/// Focused persistent storage contract for placed Expanse `CargoPod` inventories.
pub trait CargoLedger: Send + Sync {
    fn load_pod(&self, anchor: CargoAnchor) -> SatchelManifest;
    fn save_pod(&mut self, anchor: CargoAnchor, manifest: &SatchelManifest);
    fn visit_pods(&self, visitor: &mut dyn FnMut(CargoAnchor, &SatchelManifest));
}

/// TOML serializer/deserializer for `CargoLedger` persistence (`1` field).
struct CargoDocument {
    entries: Vec<(CargoAnchor, SatchelManifest)>,
}

impl CargoDocument {
    fn new(entries: Vec<(CargoAnchor, SatchelManifest)>) -> Self {
        Self { entries }
    }

    fn capture(ledger: &dyn CargoLedger) -> Self {
        let mut entries = Vec::new();
        ledger.visit_pods(&mut |anchor, manifest| entries.push((anchor, *manifest)));
        entries.sort_by_key(|(a, _)| a.coords);
        Self::new(entries)
    }

    fn parse(raw: &str) -> Self {
        let mut entries = Vec::new();
        let mut current: Option<CargoAnchor> = None;
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some(section) = trimmed.strip_prefix("[pod.").and_then(|s| s.strip_suffix(']')) {
                current = CargoAnchor::parse_key(section);
            } else if let Some(rest) = trimmed.strip_prefix("items") {
                if let (Some(anchor), Some((_, val))) = (current, rest.split_once('=')) {
                    let mut manifest = SatchelManifest::empty();
                    for entry in val.trim().trim_matches('"').split(',') {
                        let token = entry.trim();
                        if token.is_empty() {
                            continue;
                        }
                        let (name, qty) = match token.split_once(':') {
                            Some((n, q)) => (n.trim(), q.trim().parse::<u32>().unwrap_or(1)),
                            None => (token, 1),
                        };
                        if let Some(code) = RelicCatalog::parse_token(name) {
                            manifest.credit_code(code, qty);
                        }
                    }
                    entries.push((anchor, manifest));
                }
            }
        }
        Self::new(entries)
    }

    fn seed_into(self, ledger: &mut dyn CargoLedger) {
        for (anchor, manifest) in self.entries {
            ledger.save_pod(anchor, &manifest);
        }
    }

    fn format_toml(&self) -> String {
        let mut out = String::from("# Expanse CargoPod Persistent Storage\n\n");
        for (anchor, manifest) in &self.entries {
            let items: Vec<String> = (1..RELIC_SLOT_COUNT)
                .filter_map(|c| {
                    let qty = manifest.count_of(c as u8);
                    let slug = RelicCatalog::new(c as u8).slug();
                    (qty > 0 && slug != "empty").then(|| format!("{slug}:{qty}"))
                })
                .collect();
            if !items.is_empty() {
                out.push_str(&format!("[pod.{}]\nitems = \"{}\"\n\n", anchor.format_key(), items.join(", ")));
            }
        }
        out
    }
}

/// In-memory `CargoLedger` storing per-pod `SatchelManifest` contents (`1` field).
pub struct MemoryCargoLedger {
    pods: HashMap<CargoAnchor, SatchelManifest>,
}

impl MemoryCargoLedger {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(pods: HashMap<CargoAnchor, SatchelManifest>) -> Self {
        Self { pods }
    }

    pub fn empty() -> Self {
        Self::new(HashMap::new())
    }

    fn matching_anchor(&self, target: CargoAnchor) -> CargoAnchor {
        if self.pods.contains_key(&target) {
            return target;
        }
        self.pods
            .keys()
            .copied()
            .find(|a| a.same_footprint(target))
            .unwrap_or(target)
    }
}

impl CargoLedger for MemoryCargoLedger {
    fn load_pod(&self, anchor: CargoAnchor) -> SatchelManifest {
        let key = self.matching_anchor(anchor);
        self.pods.get(&key).copied().unwrap_or_else(SatchelManifest::empty)
    }

    fn save_pod(&mut self, anchor: CargoAnchor, manifest: &SatchelManifest) {
        let key = self.matching_anchor(anchor);
        let vacant = (1..RELIC_SLOT_COUNT).all(|c| manifest.count_of(c as u8) == 0);
        if vacant {
            self.pods.remove(&key);
        } else {
            self.pods.insert(key, *manifest);
        }
    }

    fn visit_pods(&self, visitor: &mut dyn FnMut(CargoAnchor, &SatchelManifest)) {
        for (&anchor, manifest) in &self.pods {
            visitor(anchor, manifest);
        }
    }
}

/// Generic `CargoLedger` decorator synchronizing any inner `CargoLedger` to a world `cargo.toml` file (`2` fields).
pub struct DiskCargoLedger<L> {
    origin: L,
    path: PathBuf,
}

impl<L> DiskCargoLedger<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: L, path: PathBuf) -> Self {
        Self { origin, path }
    }
}

impl DiskCargoLedger<MemoryCargoLedger> {
    pub fn at_path(path: PathBuf) -> Self {
        let mut origin = MemoryCargoLedger::empty();
        if let Ok(raw) = fs::read_to_string(&path) {
            CargoDocument::parse(&raw).seed_into(&mut origin);
        }
        Self::new(origin, path)
    }
}

impl<L: CargoLedger> CargoLedger for DiskCargoLedger<L> {
    fn load_pod(&self, anchor: CargoAnchor) -> SatchelManifest {
        self.origin.load_pod(anchor)
    }

    fn save_pod(&mut self, anchor: CargoAnchor, manifest: &SatchelManifest) {
        self.origin.save_pod(anchor, manifest);
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).expect("Failed to create directory for CargoPod ledger");
        }
        let body = CargoDocument::capture(&self.origin).format_toml();
        fs::write(&self.path, body).expect("Failed to persist CargoPod ledger to disk");
    }

    fn visit_pods(&self, visitor: &mut dyn FnMut(CargoAnchor, &SatchelManifest)) {
        self.origin.visit_pods(visitor);
    }
}

#[cfg(test)]
mod tests {
    use world::SatchelManifest;
    use super::{CargoAnchor, CargoLedger, DiskCargoLedger};

    #[test]
    fn disk_cargo_ledger_persists_and_reloads_cargo_pod_manifest() {
        let path = std::env::temp_dir().join(format!("lc_cargo_ledger_{}.toml", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let anchor = CargoAnchor::new((-6, 130, 6));
        let mut stock = SatchelManifest::empty();
        stock.credit_code(4, 294);
        stock.credit_code(19, 6);

        let mut writer = DiskCargoLedger::at_path(path.clone());
        writer.save_pod(anchor, &stock);

        let reader = DiskCargoLedger::at_path(path.clone());
        let loaded = reader.load_pod(CargoAnchor::new((-5, 130, 6)));
        assert_eq!(loaded.count_of(4), 294);
        assert_eq!(loaded.count_of(19), 6);
        let _ = std::fs::remove_file(&path);
    }
}
