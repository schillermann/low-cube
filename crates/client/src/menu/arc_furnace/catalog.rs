use glam::Vec3;
use world::{BlockMold, MeshTarget, RelicCatalog, SatchelManifest};
use crate::attire::{HeldRelic, LimbFrame};

const AMBER_CHAMBER: Vec3 = Vec3::new(0.98, 0.58, 0.18);
const VACUUM_CYAN: Vec3 = Vec3::new(0.28, 0.92, 1.00);

/// Polymorphic ambient pressure state of an active `ArcFurnace` crucible (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChamberAtmosphere {
    Pressurized,
    Vacuum,
}

impl ChamberAtmosphere {
    pub const fn from_vacuum(vacuum: bool) -> Self {
        if vacuum {
            Self::Vacuum
        } else {
            Self::Pressurized
        }
    }

    pub const fn vacuum(self) -> bool {
        matches!(self, Self::Vacuum)
    }

    pub const fn banner(self) -> &'static str {
        match self {
            Self::Pressurized => "CHAMBER: 1.00 ATM // TERRESTRIAL ALLOYS READY - VACUUM TITANIUM LOCKED",
            Self::Vacuum => "VACUUM LOCK: 0.00 ATM // SPACE TITANIUM UNLOCKED",
        }
    }

    pub const fn accent_rgb(self) -> Vec3 {
        match self {
            Self::Pressurized => AMBER_CHAMBER,
            Self::Vacuum => VACUUM_CYAN,
        }
    }
}

/// Immutable electric/vacuum smelting recipe executed exclusively inside a placed `ArcFurnace` (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmeltRecipe {
    recipe_idx: u8,
    product: HeldRelic,
    batch_yield: u8,
    ingredients: &'static [(HeldRelic, u8)],
}

impl SmeltRecipe {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        recipe_idx: u8,
        product: HeldRelic,
        batch_yield: u8,
        ingredients: &'static [(HeldRelic, u8)],
    ) -> Self {
        Self { recipe_idx, product, batch_yield, ingredients }
    }

    /// Complete industrial smelting catalog of the `ArcFurnace` (terrestrial alloys + vacuum-only space titanium).
    pub const CATALOG: [Self; 3] = [
        Self::new(
            51,
            HeldRelic::AlloyHull,
            4,
            &[(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 1)],
        ),
        Self::new(
            14,
            HeldRelic::CarbonSilicate,
            4,
            &[(HeldRelic::QuarriedStone, 2), (HeldRelic::CrustBlock, 1)],
        ),
        Self::new(
            103,
            HeldRelic::TitaniumBillet,
            2,
            &[(HeldRelic::CrustBlock, 1), (HeldRelic::IronOre, 1)],
        ),
    ];

    pub const fn title(self) -> &'static str {
        self.product.title()
    }

    pub const fn batch_yield(self) -> u8 {
        self.batch_yield
    }

    pub const fn vacuum_required(self) -> bool {
        RelicCatalog::vacuum_smelt_recipe(self.recipe_idx)
    }

    pub const fn vacuum_locked(self, chamber: ChamberAtmosphere) -> bool {
        self.vacuum_required() && !chamber.vacuum()
    }

    pub fn affordable_in(self, manifest: &SatchelManifest) -> bool {
        self.ingredients
            .iter()
            .all(|&(item, need)| manifest.count_of(item.code()) >= u32::from(need))
    }

    pub fn ready_in(self, manifest: &SatchelManifest, chamber: ChamberAtmosphere) -> bool {
        !self.vacuum_locked(chamber) && self.affordable_in(manifest)
    }

    pub fn badge_caption(self, manifest: &SatchelManifest, chamber: ChamberAtmosphere) -> &'static str {
        if self.vacuum_locked(chamber) {
            "VACUUM ONLY"
        } else if self.affordable_in(manifest) {
            "READY"
        } else {
            "NEED MATS"
        }
    }

    pub fn smelt(
        self,
        mut manifest: SatchelManifest,
        chamber: ChamberAtmosphere,
    ) -> Option<(SatchelManifest, u8)> {
        if self.vacuum_locked(chamber) {
            return None;
        }
        manifest.apply_recipe(self.recipe_idx).then_some((manifest, self.recipe_idx))
    }

    pub fn stock_caption(self, manifest: &SatchelManifest) -> String {
        format!("PACK: {}", manifest.count_of(self.product.code()))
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

/// Highlighted crucible alloy recipe and turntable spin phase (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct CrucibleSelection {
    index: usize,
    spin: f32,
}

impl CrucibleSelection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(index: usize, spin: f32) -> Self {
        Self { index, spin }
    }

    pub const fn initial() -> Self {
        Self::new(0, 0.3)
    }

    pub const fn select(self, index: usize) -> Self {
        Self::new(index % SmeltRecipe::CATALOG.len(), self.spin)
    }

    pub const fn step_up(self) -> Self {
        let len = SmeltRecipe::CATALOG.len();
        Self::new((self.index + len - 1) % len, self.spin)
    }

    pub const fn step_down(self) -> Self {
        let len = SmeltRecipe::CATALOG.len();
        Self::new((self.index + 1) % len, self.spin)
    }

    pub fn advanced(self, dt: f32) -> Self {
        Self::new(self.index, (self.spin + dt * 0.72).rem_euclid(core::f32::consts::TAU))
    }

    pub const fn matches(self, idx: usize) -> bool {
        self.index == idx
    }

    pub const fn spin(self) -> f32 {
        self.spin
    }

    pub const fn recipe(self) -> SmeltRecipe {
        SmeltRecipe::CATALOG[self.index % SmeltRecipe::CATALOG.len()]
    }
}
