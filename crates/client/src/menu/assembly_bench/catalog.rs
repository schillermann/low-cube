use world::{BlockMold, MeshTarget, SatchelManifest};
use crate::attire::{HeldRelic, LimbFrame};

/// Machine Shop (`AssemblyBench`) fabrication divisions (`DRIVES`, `AIRLOCKS`, `AVIONICS`, `TOOLS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopCategory {
    Drives,
    Airlocks,
    Avionics,
    Tools,
}

impl ShopCategory {
    pub const ALL: [Self; 4] = [Self::Drives, Self::Airlocks, Self::Avionics, Self::Tools];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Drives => "DRIVES",
            Self::Airlocks => "AIRLOCKS",
            Self::Avionics => "AVIONICS",
            Self::Tools => "TOOLS",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Drives => 0,
            Self::Airlocks => 1,
            Self::Avionics => 2,
            Self::Tools => 3,
        }
    }

    pub const fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub const fn prev(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub const fn recipes(self) -> &'static [ShopRecipe] {
        match self {
            Self::Drives => &DRIVES_SHOP,
            Self::Airlocks => &AIRLOCKS_SHOP,
            Self::Avionics => &AVIONICS_SHOP,
            Self::Tools => &TOOLS_SHOP,
        }
    }
}

/// Precision CNC / metal-3D-printer recipe fabricated exclusively at an `AssemblyBench` (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShopRecipe {
    recipe_idx: u8,
    product: HeldRelic,
    batch_yield: u8,
    ingredients: &'static [(HeldRelic, u8)],
}

impl ShopRecipe {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        recipe_idx: u8,
        product: HeldRelic,
        batch_yield: u8,
        ingredients: &'static [(HeldRelic, u8)],
    ) -> Self {
        Self { recipe_idx, product, batch_yield, ingredients }
    }

    pub fn label(self) -> &'static str { self.product.title() }

    pub fn output_caption(self) -> String {
        format!("CNC OUTPUT  //  +{} {}", self.batch_yield, self.product.title())
    }

    pub fn affordable_in(self, manifest: &SatchelManifest) -> bool {
        self.ingredients
            .iter()
            .all(|&(item, need)| manifest.count_of(item.code()) >= u32::from(need))
    }

    pub fn fabricate_into(self, mut manifest: SatchelManifest, pending: &mut Vec<u8>) -> Option<SatchelManifest> {
        if !manifest.apply_recipe(self.recipe_idx) {
            return None;
        }
        pending.push(self.recipe_idx);
        Some(manifest)
    }

    pub fn stock_caption(self, manifest: &SatchelManifest) -> String {
        format!("STOCK: {}", manifest.count_of(self.product.code()))
    }

    pub fn cost_caption(self, manifest: &SatchelManifest) -> String {
        let mut parts = Vec::with_capacity(self.ingredients.len());
        for &(item, need) in self.ingredients {
            let have = manifest.count_of(item.code());
            parts.push(format!("{have}/{need} {}", item.title()));
        }
        parts.join("  +  ")
    }

    pub fn emit_showcase(self, stage: &LimbFrame, target: &mut dyn MeshTarget) {
        self.product.figure(BlockMold::cube()).emit_showcase(stage, target);
    }

    pub fn emit_brief(self, cx: f32, top_y: f32, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        self.product.dossier().emit_slate_brief(cx, top_y, slate, target);
    }
}

const DRIVES_SHOP: [ShopRecipe; 6] = [
    ShopRecipe::new(10, HeldRelic::RocketNozzle, 2, &[(HeldRelic::AlloyHull, 2), (HeldRelic::GoldOre, 1)]),
    ShopRecipe::new(11, HeldRelic::FusionTorch, 1, &[(HeldRelic::TitaniumBillet, 2), (HeldRelic::GoldOre, 2)]),
    ShopRecipe::new(27, HeldRelic::PropulsionBell, 1, &[(HeldRelic::TitaniumHull, 1), (HeldRelic::GoldOre, 1)]),
    ShopRecipe::new(28, HeldRelic::PropellantTank, 1, &[(HeldRelic::TitaniumHull, 1), (HeldRelic::IronOre, 1)]),
    ShopRecipe::new(29, HeldRelic::ThermalFin, 1, &[(HeldRelic::CopperOre, 2), (HeldRelic::CarbonSilicate, 1)]),
    ShopRecipe::new(8, HeldRelic::AircraftEngine, 1, &[(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)]),
];

const AIRLOCKS_SHOP: [ShopRecipe; 7] = [
    ShopRecipe::new(34, HeldRelic::LandingLeg, 2, &[(HeldRelic::TitaniumHull, 2), (HeldRelic::IronOre, 1)]),
    ShopRecipe::new(35, HeldRelic::CockpitHatch, 1, &[(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 1)]),
    ShopRecipe::new(55, HeldRelic::UnnHatch, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 1)]),
    ShopRecipe::new(56, HeldRelic::BelterHatch, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 1)]),
    ShopRecipe::new(57, HeldRelic::CommercialHatch, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 1)]),
    ShopRecipe::new(25, HeldRelic::DockingRing, 1, &[(HeldRelic::TitaniumHull, 2), (HeldRelic::IronOre, 2)]),
    ShopRecipe::new(22, HeldRelic::AirlockChamber, 1, &[(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 1)]),
];

const AVIONICS_SHOP: [ShopRecipe; 7] = [
    ShopRecipe::new(9, HeldRelic::FlightConsole, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::GoldOre, 2)]),
    ShopRecipe::new(24, HeldRelic::PhosphorConsole, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::GoldOre, 2)]),
    ShopRecipe::new(12, HeldRelic::RocketCamera, 2, &[(HeldRelic::AlloyHull, 1), (HeldRelic::GoldOre, 1)]),
    ShopRecipe::new(33, HeldRelic::ArmoredViewport, 1, &[(HeldRelic::TitaniumHull, 2), (HeldRelic::GoldOre, 1)]),
    ShopRecipe::new(52, HeldRelic::WallDisplay, 2, &[(HeldRelic::AlloyHull, 1), (HeldRelic::CopperOre, 1)]),
    ShopRecipe::new(16, HeldRelic::LaserBeacon, 1, &[(HeldRelic::AlloyHull, 1), (HeldRelic::GoldOre, 2)]),
    ShopRecipe::new(15, HeldRelic::BlackBoxPod, 1, &[(HeldRelic::AlloyHull, 1), (HeldRelic::CopperOre, 1)]),
];

const TOOLS_SHOP: [ShopRecipe; 6] = [
    ShopRecipe::new(54, HeldRelic::WeldTorch, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 1)]),
    ShopRecipe::new(58, HeldRelic::ArcCapacitor, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 2)]),
    ShopRecipe::new(59, HeldRelic::PlasmaManifold, 1, &[(HeldRelic::TitaniumHull, 2), (HeldRelic::GoldOre, 2)]),
    ShopRecipe::new(30, HeldRelic::CarbideBore, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 1)]),
    ShopRecipe::new(31, HeldRelic::PlasmaCutter, 1, &[(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 2)]),
    ShopRecipe::new(32, HeldRelic::CoatGun, 1, &[(HeldRelic::AlloyHull, 1), (HeldRelic::CopperOre, 2)]),
];

/// Active category, highlighted recipe row, and showcase turntable phase (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct ShopSelection {
    category: ShopCategory,
    index: usize,
    spin: f32,
}

impl ShopSelection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(category: ShopCategory, index: usize, spin: f32) -> Self {
        Self { category, index, spin }
    }

    pub const fn initial() -> Self {
        Self::new(ShopCategory::Tools, 0, 0.3)
    }

    pub const fn with_category(self, category: ShopCategory) -> Self {
        Self::new(category, 0, self.spin)
    }

    pub const fn prev_category(self) -> Self {
        self.with_category(self.category.prev())
    }

    pub const fn next_category(self) -> Self {
        self.with_category(self.category.next())
    }

    pub fn in_category(self, category: ShopCategory) -> bool {
        self.category == category
    }

    pub const fn recipes(self) -> &'static [ShopRecipe] {
        self.category.recipes()
    }

    pub fn showcase_stage(self, slate: &LimbFrame, cx: f32, cy: f32) -> LimbFrame {
        slate.shifted(cx, cy + 0.036, -0.028).yawed(self.spin).scaled(1.65)
    }

    pub const fn select_row(self, index: usize) -> Self {
        let len = self.category.recipes().len();
        Self::new(self.category, index % len, self.spin)
    }

    pub const fn step_up(self) -> Self {
        let len = self.category.recipes().len();
        Self::new(self.category, (self.index + len - 1) % len, self.spin)
    }

    pub const fn step_down(self) -> Self {
        let len = self.category.recipes().len();
        Self::new(self.category, (self.index + 1) % len, self.spin)
    }

    pub fn advanced(self, dt: f32) -> Self {
        Self::new(self.category, self.index, (self.spin + dt * 0.68).rem_euclid(core::f32::consts::TAU))
    }

    pub const fn matches_row(self, idx: usize) -> bool { self.index == idx }

    pub const fn recipe(self) -> ShopRecipe {
        let list = self.category.recipes();
        list[self.index % list.len()]
    }
}
