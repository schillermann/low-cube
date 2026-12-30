use glam::Vec3;
use world::{BlockMold, MeshTarget, SatchelManifest};
use crate::attire::{HeldRelic, LimbFrame};
use super::entries::{
    COCKPIT_ENTRIES, EVA_ENTRIES, HULL_ENTRIES, MACHINE_ENTRIES, SHOP_INDEX_ENTRIES,
};
use super::handheld::{DaylightInk, SlabInk, TabletInk};
use super::station::{FabricationOrder, FabricationStation};

/// Space-Age fabrication categories displayed as luminous tabs along the frameless glass slate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlateCategory {
    EvaTools,
    HullParts,
    MachinesHab,
    CockpitRover,
    WorkshopIndex,
}

impl SlateCategory {
    pub const fn all() -> [Self; 5] {
        [
            Self::EvaTools,
            Self::HullParts,
            Self::MachinesHab,
            Self::CockpitRover,
            Self::WorkshopIndex,
        ]
    }

    const fn index(self) -> usize {
        match self {
            Self::EvaTools => 0,
            Self::HullParts => 1,
            Self::MachinesHab => 2,
            Self::CockpitRover => 3,
            Self::WorkshopIndex => 4,
        }
    }

    pub const fn next(self) -> Self {
        Self::all()[(self.index() + 1) % 5]
    }

    pub const fn prev(self) -> Self {
        Self::all()[(self.index() + 4) % 5]
    }

    pub const fn tab_label(self) -> &'static str {
        match self {
            Self::EvaTools => "EVA",
            Self::HullParts => "HULL",
            Self::MachinesHab => "MACHINES",
            Self::CockpitRover => "COCKPIT",
            Self::WorkshopIndex => "SHOPS",
        }
    }

    pub const fn accent_tint(self) -> Vec3 {
        match self {
            Self::EvaTools => Vec3::new(0.32, 0.96, 1.00),
            Self::HullParts => Vec3::new(0.42, 0.88, 1.00),
            Self::MachinesHab => Vec3::new(0.36, 0.98, 0.78),
            Self::CockpitRover => Vec3::new(0.98, 0.78, 0.32),
            Self::WorkshopIndex => Vec3::new(0.96, 0.64, 0.24),
        }
    }
}

/// Immutable Space-Age blueprint entry pairing its fabrication order, product, and raw inputs (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlueprintEntry {
    order: FabricationOrder,
    product: HeldRelic,
    ingredients: [(HeldRelic, u8); 2],
}

impl BlueprintEntry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        order: FabricationOrder,
        product: HeldRelic,
        ingredients: [(HeldRelic, u8); 2],
    ) -> Self {
        Self { order, product, ingredients }
    }

    /// Secondary constructor for a field-craftable Glass Slate blueprint.
    pub const fn field(
        recipe_idx: u8,
        product: HeldRelic,
        batch_yield: u8,
        ingredients: [(HeldRelic, u8); 2],
    ) -> Self {
        Self::new(FabricationOrder::field(recipe_idx, batch_yield), product, ingredients)
    }

    /// Secondary constructor for a read-only stationary workshop blueprint displayed in the `SHOPS` index.
    pub const fn at_station(
        recipe_idx: u8,
        product: HeldRelic,
        batch_yield: u8,
        station: FabricationStation,
        ingredients: [(HeldRelic, u8); 2],
    ) -> Self {
        Self::new(FabricationOrder::new(recipe_idx, batch_yield, station), product, ingredients)
    }

    pub const fn field_craftable(self) -> bool {
        self.order.field_craftable()
    }

    #[cfg(test)]
    pub fn produces(self, relic: HeldRelic) -> bool {
        self.product == relic
    }

    #[cfg(test)]
    pub fn pigment_product(self) -> bool {
        self.product.pigment_coat().is_some()
    }

    #[cfg(test)]
    pub fn built_at(self, station: FabricationStation) -> bool {
        self.order.built_at(station)
    }

    pub fn affordable_in(self, manifest: &SatchelManifest) -> bool {
        self.ingredients.iter().all(|&(item, need)| {
            need == 0 || manifest.count_of(item.code()) >= u32::from(need)
        })
    }

    /// Fabricates a field-craftable item into `manifest` and equips placeable blocks into a free left palm.
    pub fn fabricate_into_satchel(self, manifest: SatchelManifest) -> Option<SatchelManifest> {
        let mut updated = self.order.execute_on(manifest)?;
        if self.product.placeable_block() {
            let (right, left) = updated.held_codes();
            if left == HeldRelic::EmptyPalm.code() {
                updated.reconcile_hands(right, self.product.code());
            }
        }
        Some(updated)
    }

    pub fn row_caption(self, manifest: &SatchelManifest) -> String {
        let badge = self.order.row_badge(self.affordable_in(manifest));
        format!("{badge} {}", self.product.title())
    }

    pub fn emit_showcase(self, stage: &LimbFrame, armed_mold: BlockMold, target: &mut dyn MeshTarget) {
        let mold = armed_mold.in_medium(self.product.block_medium());
        self.product.figure(mold).emit_showcase(stage, target);
    }

    pub fn emit_mode_badge(self, cx: f32, y: f32, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let frame_assembled = self.product.placeable_block() && !self.product.block_medium().hand_placed();
        let caption = self.order.mode_caption(frame_assembled);
        DaylightInk::new(SlabInk::body(self.order.badge_tint())).center(caption, cx, y, slate, target);
    }

    pub fn emit_brief(self, cx: f32, top_y: f32, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        self.product.dossier().emit_slate_brief(cx, top_y, slate, target);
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

    pub fn yield_caption(self) -> String {
        self.order.yield_caption()
    }
}

/// Focused interface supplying categorized Space-Age fabrication blueprints for the frameless glass slate.
pub trait SlateCatalog {
    fn collect_category(&self, category: SlateCategory, manifest: &SatchelManifest, out: &mut Vec<BlueprintEntry>);
}

/// Complete Space-Age catalog grouping field fabrication blueprints & stationary workshop references across 5 tabs.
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
            SlateCategory::WorkshopIndex => &SHOP_INDEX_ENTRIES,
        };
        out.extend_from_slice(slice);
    }
}

/// Pure-OOP `SlateCatalog` decorator floating currently affordable field blueprints to the top of each category.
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
        out.sort_by_key(|entry| !(entry.field_craftable() && entry.affordable_in(manifest)));
    }
}
