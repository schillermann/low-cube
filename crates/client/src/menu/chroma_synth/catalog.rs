use glam::Vec3;
use world::{BlockMold, MeshTarget, SatchelManifest, SurfaceCoat};
use crate::attire::{HeldRelic, LimbFrame};

/// Immutable primary pigment recipe synthesized exclusively at a placed `ChromaSynth` bench (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChromaRecipe {
    recipe_idx: u8,
    product: HeldRelic,
    coat: SurfaceCoat,
    ingredients: &'static [(HeldRelic, u8)],
}

impl ChromaRecipe {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        recipe_idx: u8,
        product: HeldRelic,
        coat: SurfaceCoat,
        ingredients: &'static [(HeldRelic, u8)],
    ) -> Self {
        Self { recipe_idx, product, coat, ingredients }
    }

    /// Complete catalog of the 5 vacuum-rated ceramic-polymer hull-coat cartridges (`HULL COAT UNIT // CS-05`).
    pub const CATALOG: [Self; 5] = [
        Self::new(
            39,
            HeldRelic::RedPigment,
            SurfaceCoat::SignalRed,
            &[(HeldRelic::IronOre, 1), (HeldRelic::ExcavatedEarth, 1)],
        ),
        Self::new(
            41,
            HeldRelic::YellowPigment,
            SurfaceCoat::HazardYellow,
            &[(HeldRelic::IronOre, 1), (HeldRelic::QuarriedStone, 1)],
        ),
        Self::new(
            42,
            HeldRelic::BluePigment,
            SurfaceCoat::HullBlue,
            &[(HeldRelic::CopperOre, 1), (HeldRelic::QuarriedStone, 1)],
        ),
        Self::new(
            38,
            HeldRelic::WhitePigment,
            SurfaceCoat::CeramicWhite,
            &[(HeldRelic::QuarriedStone, 2)],
        ),
        Self::new(
            37,
            HeldRelic::BlackPigment,
            SurfaceCoat::Charcoal,
            &[(HeldRelic::CrustBlock, 1), (HeldRelic::ExcavatedEarth, 1)],
        ),
    ];

    pub const fn label(self) -> &'static str {
        self.coat.label()
    }

    pub const fn swatch_rgb(self) -> Vec3 {
        self.coat.swatch_rgb()
    }

    pub fn affordable_in(self, manifest: &SatchelManifest) -> bool {
        self.ingredients
            .iter()
            .all(|&(item, need)| manifest.count_of(item.code()) >= u32::from(need))
    }

    pub fn synthesize(self, mut manifest: SatchelManifest) -> Option<SatchelManifest> {
        manifest.apply_recipe(self.recipe_idx).then_some(manifest)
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

/// Highlighted primary pigment vial and turntable spin phase (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct VialSelection {
    index: usize,
    spin: f32,
}

impl VialSelection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(index: usize, spin: f32) -> Self {
        Self { index, spin }
    }

    pub const fn initial() -> Self {
        Self::new(0, 0.3)
    }

    pub const fn select(self, index: usize) -> Self {
        Self::new(index % ChromaRecipe::CATALOG.len(), self.spin)
    }

    pub const fn step_up(self) -> Self {
        let len = ChromaRecipe::CATALOG.len();
        Self::new((self.index + len - 1) % len, self.spin)
    }

    pub const fn step_down(self) -> Self {
        let len = ChromaRecipe::CATALOG.len();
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

    pub const fn recipe(self) -> ChromaRecipe {
        ChromaRecipe::CATALOG[self.index % ChromaRecipe::CATALOG.len()]
    }
}
