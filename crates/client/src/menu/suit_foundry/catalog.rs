use world::SatchelManifest;
use crate::attire::HeldRelic;

/// Immutable EVA equipment recipe fabricated exclusively at a placed `SuitFoundry` bench (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoundryRecipe {
    recipe_idx: u8,
    product: HeldRelic,
    slot_tag: &'static str,
    ingredients: [(HeldRelic, u8); 2],
}

impl FoundryRecipe {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        recipe_idx: u8,
        product: HeldRelic,
        slot_tag: &'static str,
        ingredients: [(HeldRelic, u8); 2],
    ) -> Self {
        Self { recipe_idx, product, slot_tag, ingredients }
    }

    /// Complete catalog of craftable EVA suit equipment available at the `SuitFoundry`.
    pub const CATALOG: [Self; 3] = [
        Self::new(
            48,
            HeldRelic::MagBoots,
            "BOOTS",
            [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)],
        ),
        Self::new(
            49,
            HeldRelic::EvaJetpack,
            "BACK",
            [(HeldRelic::TitaniumHull, 2), (HeldRelic::GoldOre, 2)],
        ),
        Self::new(
            50,
            HeldRelic::GCompressionVest,
            "TORSO",
            [(HeldRelic::TitaniumHull, 2), (HeldRelic::CarbonSilicate, 2)],
        ),
    ];

    pub const fn product(self) -> HeldRelic { self.product }
    pub const fn slot_tag(self) -> &'static str { self.slot_tag }

    pub fn affordable_in(self, manifest: &SatchelManifest) -> bool {
        self.ingredients.iter().all(|&(item, need)| {
            need == 0 || manifest.count_of(item.code()) >= u32::from(need)
        })
    }

    pub fn fabricate(self, mut manifest: SatchelManifest) -> Option<SatchelManifest> {
        manifest.apply_recipe(self.recipe_idx).then_some(manifest)
    }

    pub fn cost_caption(self, manifest: &SatchelManifest) -> String {
        let mut parts = Vec::with_capacity(2);
        for (item, need) in self.ingredients {
            if need > 0 {
                let have = manifest.count_of(item.code());
                parts.push(format!("{have}/{need} {}", item.title()));
            }
        }
        parts.join("  +  ")
    }
}
