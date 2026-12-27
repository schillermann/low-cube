use glam::Vec3;
use world::{BlockMold, SatchelManifest};
use crate::attire::HeldRelic;

/// Space-Age fabrication categories displayed as luminous tabs along the frameless glass slate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlateCategory {
    EvaTools,
    HullParts,
    MachinesHab,
    CockpitRover,
    Propulsion,
    ToolMods,
    Pigments,
}

impl SlateCategory {
    pub const fn all() -> [Self; 7] {
        [
            Self::EvaTools,
            Self::HullParts,
            Self::MachinesHab,
            Self::CockpitRover,
            Self::Propulsion,
            Self::ToolMods,
            Self::Pigments,
        ]
    }

    pub const fn index(self) -> usize {
        match self {
            Self::EvaTools => 0,
            Self::HullParts => 1,
            Self::MachinesHab => 2,
            Self::CockpitRover => 3,
            Self::Propulsion => 4,
            Self::ToolMods => 5,
            Self::Pigments => 6,
        }
    }

    pub const fn next(self) -> Self {
        Self::all()[(self.index() + 1) % 7]
    }

    pub const fn prev(self) -> Self {
        Self::all()[(self.index() + 6) % 7]
    }

    pub const fn tab_label(self) -> &'static str {
        match self {
            Self::EvaTools => "EVA",
            Self::HullParts => "HULL",
            Self::MachinesHab => "MACHINES",
            Self::CockpitRover => "COCKPIT",
            Self::Propulsion => "DRIVE",
            Self::ToolMods => "MODS",
            Self::Pigments => "COATS",
        }
    }

    pub const fn accent_tint(self) -> Vec3 {
        match self {
            Self::EvaTools => Vec3::new(0.32, 0.96, 1.00),
            Self::HullParts => Vec3::new(0.42, 0.88, 1.00),
            Self::MachinesHab => Vec3::new(0.36, 0.98, 0.78),
            Self::CockpitRover => Vec3::new(0.98, 0.78, 0.32),
            Self::Propulsion => Vec3::new(0.48, 0.86, 1.00),
            Self::ToolMods => Vec3::new(0.84, 0.54, 1.00),
            Self::Pigments => Vec3::new(0.96, 0.48, 0.24),
        }
    }
}

/// Immutable Space-Age fabrication entry pairing its authoritative recipe index, product, and raw inputs (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlueprintEntry {
    recipe_idx: u8,
    product: HeldRelic,
    batch_yield: u8,
    ingredients: [(HeldRelic, u8); 2],
}

impl BlueprintEntry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        recipe_idx: u8,
        product: HeldRelic,
        batch_yield: u8,
        ingredients: [(HeldRelic, u8); 2],
    ) -> Self {
        Self { recipe_idx, product, batch_yield, ingredients }
    }

    pub const fn product(self) -> HeldRelic {
        self.product
    }

    pub const fn batch_yield(self) -> u8 {
        self.batch_yield
    }

    pub const fn world_printable(self) -> bool {
        self.product.placeable_block()
    }

    pub fn print_mold(self, shape: BlockMold) -> BlockMold {
        shape.in_medium(self.product.block_medium())
    }

    pub fn affordable_in(self, manifest: &SatchelManifest) -> bool {
        self.ingredients.iter().all(|&(item, need)| {
            need == 0 || manifest.count_of(item.code()) >= u32::from(need)
        })
    }

    /// Consumes ingredients for direct holographic world printing without adding a redundant block to the satchel.
    pub fn consume_for_world_print(self, manifest: SatchelManifest) -> Option<SatchelManifest> {
        if !self.affordable_in(&manifest) {
            return None;
        }
        let mut next = manifest;
        for (item, need) in self.ingredients {
            if need > 0 {
                next.deduct_code_if_present(item.code(), u32::from(need));
            }
        }
        Some(next)
    }

    /// Fabricates a handheld device or refined billet directly into the survivor satchel via authoritative `RecipeLedger`.
    pub fn fabricate_into_satchel(self, manifest: SatchelManifest) -> Option<SatchelManifest> {
        let mut next = manifest;
        next.apply_recipe(self.recipe_idx).then_some(next)
    }

    pub fn requirement_caption(self, manifest: &SatchelManifest) -> String {
        let mut parts = Vec::with_capacity(2);
        for (item, need) in self.ingredients {
            if need > 0 {
                let have = manifest.count_of(item.code());
                parts.push(format!("{have}/{need} {}", item.title()));
            }
        }
        if parts.is_empty() {
            return "INCLUDED WITH SUIT".to_string();
        }
        parts.join("  +  ")
    }
}

/// Focused interface supplying categorized Space-Age fabrication blueprints for the frameless glass slate.
pub trait SlateCatalog {
    fn collect_category(&self, category: SlateCategory, manifest: &SatchelManifest, out: &mut Vec<BlueprintEntry>);
}

const MOD_ENTRIES: [BlueprintEntry; 3] = [
    BlueprintEntry::new(30, HeldRelic::CarbideBore, 1, [(HeldRelic::ExcavatedEarth, 4), (HeldRelic::EmptyPalm, 0)]),
    BlueprintEntry::new(31, HeldRelic::PlasmaCutter, 1, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(32, HeldRelic::PigmentNozzle, 1, [(HeldRelic::CopperOre, 1), (HeldRelic::ExcavatedEarth, 2)]),
];

const EVA_ENTRIES: [BlueprintEntry; 6] = [
    BlueprintEntry::new(17, HeldRelic::RigWrench, 1, [(HeldRelic::TitaniumBillet, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(18, HeldRelic::SuitRadio, 1, [(HeldRelic::CopperOre, 2), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::new(7, HeldRelic::FieldCamera, 1, [(HeldRelic::CopperOre, 2), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::new(2, HeldRelic::VehicleBlueprint, 1, [(HeldRelic::CopperOre, 1), (HeldRelic::QuarriedStone, 1)]),
    BlueprintEntry::new(15, HeldRelic::BlackBoxPod, 1, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(16, HeldRelic::LaserBeacon, 1, [(HeldRelic::GoldOre, 2), (HeldRelic::CopperOre, 1)]),
];

const HULL_ENTRIES: [BlueprintEntry; 6] = [
    BlueprintEntry::new(0, HeldRelic::PlankBlock, 4, [(HeldRelic::TimberBlock, 1), (HeldRelic::EmptyPalm, 0)]),
    BlueprintEntry::new(103, HeldRelic::TitaniumBillet, 2, [(HeldRelic::CrustBlock, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(13, HeldRelic::TitaniumHull, 4, [(HeldRelic::TitaniumBillet, 2), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(14, HeldRelic::CarbonSilicate, 4, [(HeldRelic::GoldOre, 1), (HeldRelic::QuarriedStone, 2)]),
    BlueprintEntry::new(1, HeldRelic::CantileverCrane, 1, [(HeldRelic::PlankBlock, 2), (HeldRelic::QuarriedStone, 1)]),
    BlueprintEntry::new(51, HeldRelic::AlloyHull, 4, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 1)]),
];

const MACHINE_ENTRIES: [BlueprintEntry; 8] = [
    BlueprintEntry::new(45, HeldRelic::CargoPod, 1, [(HeldRelic::ExcavatedEarth, 4), (HeldRelic::EmptyPalm, 0)]),
    BlueprintEntry::new(47, HeldRelic::SuitFoundry, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(19, HeldRelic::ArcFurnace, 1, [(HeldRelic::IronOre, 3), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(20, HeldRelic::AssemblyBench, 1, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(21, HeldRelic::ElectrolysisPlant, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(22, HeldRelic::AirlockChamber, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(25, HeldRelic::DockingRing, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::IronOre, 2)]),
    BlueprintEntry::new(26, HeldRelic::CrewBerth, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::PlankBlock, 2)]),
];

const COCKPIT_ENTRIES: [BlueprintEntry; 15] = [
    BlueprintEntry::new(6, HeldRelic::SteeringWheel, 1, [(HeldRelic::CopperOre, 1), (HeldRelic::PlankBlock, 1)]),
    BlueprintEntry::new(4, HeldRelic::PedalCluster, 1, [(HeldRelic::IronOre, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(5, HeldRelic::CarWheel, 4, [(HeldRelic::IronOre, 1), (HeldRelic::PlankBlock, 1)]),
    BlueprintEntry::new(34, HeldRelic::LandingLeg, 2, [(HeldRelic::TitaniumHull, 2), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(35, HeldRelic::CockpitHatch, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(36, HeldRelic::BoardingLadder, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(37, HeldRelic::CrashCouch, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(38, HeldRelic::CabinLight, 2, [(HeldRelic::TitaniumHull, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(39, HeldRelic::CabinPanel, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::new(52, HeldRelic::WallDisplay, 2, [(HeldRelic::CopperOre, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(46, HeldRelic::CabinCabinet, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(9, HeldRelic::FlightConsole, 1, [(HeldRelic::GoldOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(24, HeldRelic::PhosphorConsole, 1, [(HeldRelic::GoldOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(33, HeldRelic::ArmoredViewport, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::new(12, HeldRelic::RocketCamera, 2, [(HeldRelic::CopperOre, 2), (HeldRelic::GoldOre, 1)]),
];

const PROPULSION_ENTRIES: [BlueprintEntry; 6] = [
    BlueprintEntry::new(8, HeldRelic::AircraftEngine, 1, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::new(10, HeldRelic::RocketNozzle, 2, [(HeldRelic::IronOre, 3), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::new(11, HeldRelic::FusionTorch, 1, [(HeldRelic::GoldOre, 2), (HeldRelic::IronOre, 3)]),
    BlueprintEntry::new(27, HeldRelic::PropulsionBell, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::new(28, HeldRelic::PropellantTank, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(29, HeldRelic::ThermalFin, 1, [(HeldRelic::CopperOre, 2), (HeldRelic::CarbonSilicate, 1)]),
];

const PIGMENT_ENTRIES: [BlueprintEntry; 8] = [
    BlueprintEntry::new(37, HeldRelic::BlackPigment, 16, [(HeldRelic::ExcavatedEarth, 2), (HeldRelic::EmptyPalm, 0)]),
    BlueprintEntry::new(38, HeldRelic::WhitePigment, 16, [(HeldRelic::QuarriedStone, 2), (HeldRelic::EmptyPalm, 0)]),
    BlueprintEntry::new(39, HeldRelic::RedPigment, 16, [(HeldRelic::IronOre, 1), (HeldRelic::ExcavatedEarth, 1)]),
    BlueprintEntry::new(40, HeldRelic::OrangePigment, 16, [(HeldRelic::CopperOre, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::new(41, HeldRelic::YellowPigment, 16, [(HeldRelic::GoldOre, 1), (HeldRelic::ExcavatedEarth, 1)]),
    BlueprintEntry::new(42, HeldRelic::BluePigment, 16, [(HeldRelic::CopperOre, 1), (HeldRelic::QuarriedStone, 1)]),
    BlueprintEntry::new(43, HeldRelic::GreenPigment, 16, [(HeldRelic::CopperOre, 1), (HeldRelic::TimberBlock, 1)]),
    BlueprintEntry::new(44, HeldRelic::GreyPigment, 16, [(HeldRelic::IronOre, 1), (HeldRelic::QuarriedStone, 1)]),
];

/// Complete Space-Age catalog grouping all authoritative fabrication recipes across 7 categories.
pub struct SpaceAgeCatalog;

impl SpaceAgeCatalog {
    /// Primary constructor initializing the stateless Space-Age recipe catalog.
    pub const fn new() -> Self {
        Self
    }
}

impl SlateCatalog for SpaceAgeCatalog {
    fn collect_category(&self, category: SlateCategory, _manifest: &SatchelManifest, out: &mut Vec<BlueprintEntry>) {
        out.clear();
        let slice: &[BlueprintEntry] = match category {
            SlateCategory::EvaTools => &EVA_ENTRIES,
            SlateCategory::HullParts => &HULL_ENTRIES,
            SlateCategory::MachinesHab => &MACHINE_ENTRIES,
            SlateCategory::CockpitRover => &COCKPIT_ENTRIES,
            SlateCategory::Propulsion => &PROPULSION_ENTRIES,
            SlateCategory::ToolMods => &MOD_ENTRIES,
            SlateCategory::Pigments => &PIGMENT_ENTRIES,
        };
        out.extend_from_slice(slice);
    }
}

/// Pure-OOP `SlateCatalog` decorator floating currently affordable blueprints to the top of each category.
pub struct ReadyFirstCatalog<C> {
    origin: C,
}

impl<C> ReadyFirstCatalog<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: C) -> Self {
        Self { origin }
    }
}

impl<C: SlateCatalog> SlateCatalog for ReadyFirstCatalog<C> {
    fn collect_category(&self, category: SlateCategory, manifest: &SatchelManifest, out: &mut Vec<BlueprintEntry>) {
        self.origin.collect_category(category, manifest, out);
        if !matches!(category, SlateCategory::ToolMods) {
            out.sort_by_key(|entry| !entry.affordable_in(manifest));
        }
    }
}
