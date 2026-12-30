use glam::Vec3;
use world::SatchelManifest;

/// Polymorphic Expanse industrial station where a blueprint is physically fabricated (`0` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabricationStation {
    FieldTerminal,
    ArcFurnace,
    AssemblyBench,
    SuitFoundry,
}

impl FabricationStation {
    /// True when this entry can be fabricated directly from the handheld Glass Slate.
    pub const fn field_craftable(self) -> bool {
        matches!(self, Self::FieldTerminal)
    }

    /// Compact row prefix rendered beside each blueprint title on the Glass Slate.
    pub const fn row_badge(self, ready: bool) -> &'static str {
        match self {
            Self::FieldTerminal if ready => "+",
            Self::FieldTerminal => "-",
            Self::ArcFurnace => "[F]",
            Self::AssemblyBench => "[B]",
            Self::SuitFoundry => "[S]",
        }
    }

    /// Header badge displayed under the 3D showcase preview explaining how or where this item is built.
    pub const fn mode_caption(self, frame_assembled: bool) -> &'static str {
        match self {
            Self::FieldTerminal if frame_assembled => "FRAME ASSEMBLY",
            Self::FieldTerminal => "FIELD FABRICATION",
            Self::ArcFurnace => "REQ: ARC FURNACE",
            Self::AssemblyBench => "REQ: ASSEMBLY BENCH",
            Self::SuitFoundry => "REQ: SUIT FOUNDRY",
        }
    }

    /// Accent tint for the showcase station badge on the Expanse glass slab.
    pub const fn badge_tint(self) -> Vec3 {
        match self {
            Self::FieldTerminal => Vec3::new(0.46, 0.94, 1.0),
            Self::ArcFurnace => Vec3::new(1.0, 0.58, 0.22),
            Self::AssemblyBench => Vec3::new(0.96, 0.72, 0.24),
            Self::SuitFoundry => Vec3::new(0.36, 0.96, 0.72),
        }
    }
}

/// Authoritative fabrication order encapsulating recipe identity, batch output yield, and station (`3` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FabricationOrder {
    recipe_idx: u8,
    batch_yield: u8,
    station: FabricationStation,
}

impl FabricationOrder {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(recipe_idx: u8, batch_yield: u8, station: FabricationStation) -> Self {
        Self { recipe_idx, batch_yield, station }
    }

    /// Secondary constructor for a field-craftable Glass Slate order.
    pub const fn field(recipe_idx: u8, batch_yield: u8) -> Self {
        Self::new(recipe_idx, batch_yield, FabricationStation::FieldTerminal)
    }

    pub const fn field_craftable(self) -> bool {
        self.station.field_craftable()
    }

    pub fn built_at(self, station: FabricationStation) -> bool {
        self.station == station
    }

    /// Executes a field-craftable order against `manifest`; stationary workshop orders are read-only here.
    pub fn execute_on(self, mut manifest: SatchelManifest) -> Option<SatchelManifest> {
        if !self.station.field_craftable() {
            return None;
        }
        manifest.apply_recipe(self.recipe_idx).then_some(manifest)
    }

    pub const fn row_badge(self, ready: bool) -> &'static str {
        self.station.row_badge(ready)
    }

    pub const fn mode_caption(self, frame_assembled: bool) -> &'static str {
        self.station.mode_caption(frame_assembled)
    }

    pub const fn badge_tint(self) -> Vec3 {
        self.station.badge_tint()
    }

    pub fn yield_caption(self) -> String {
        format!("YIELD: {}X", self.batch_yield)
    }
}
