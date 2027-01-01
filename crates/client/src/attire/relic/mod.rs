mod codes;
mod hand_terminal;
mod lexicon;
mod mesh;
mod nozzle;
mod plinth;
mod temper;
mod tokens;
mod tools;
mod torch_grade;

use world::{BlockMedium, BlockMold, SurfaceCoat, SurfaceFind};
pub use super::rhythm::MartialStyle;
pub use mesh::RelicFigure;
pub use nozzle::DrillBit;
pub use temper::ToolCondition;
pub use torch_grade::TorchGrade;
pub(super) use tools::ToolSculpture;
use lexicon::RelicLexicon;
pub use lexicon::RelicDossier;
use temper::ToolTemper;
use tokens::RelicTokenLexicon;

/// Space-Age EVA tool, transceiver, billet, multi-block machine, or scalable module (`0..=40`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldRelic {
    EmptyPalm,
    QuarriedStone,
    CoreDrill,
    SuitRadio,
    ExcavatedEarth,
    TimberBlock,
    PlankBlock,
    CrustBlock,
    CantileverCrane,
    SteeringWheel,
    AircraftEngine,
    FlightConsole,
    CrashCouch,
    CarWheel,
    FieldCamera,
    PedalCluster,
    CopperOre,
    IronOre,
    GoldOre,
    RocketNozzle,
    RocketCamera,
    VehicleBlueprint,
    FusionTorch,
    SpawnStone,
    TitaniumHull,
    AlloyHull,
    CarbonSilicate,
    VitrifiedBasalt,
    BlackBoxPod,
    LaserBeacon,
    TitaniumBillet,
    ArcFurnace,
    AssemblyBench,
    ElectrolysisPlant,
    AirlockChamber,
    PhosphorConsole,
    DockingRing,
    CrewBerth,
    PropulsionBell,
    PropellantTank,
    ThermalFin,
    CarbideBore,
    PlasmaCutter,
    CoatGun,
    ArmoredViewport,
    LandingLeg,
    CockpitHatch,
    BoardingLadder,
    BlackPigment,
    WhitePigment,
    RedPigment,
    OrangePigment,
    YellowPigment,
    BluePigment,
    GreenPigment,
    GreyPigment,
    CabinLight,
    CabinPanel,
    CargoPod,
    CabinCabinet,
    SuitFoundry,
    MagBoots,
    EvaJetpack,
    GCompressionVest,
    WallDisplay,
    ChromaSynth,
    WeldTorch,
    UnnHatch,
    BelterHatch,
    CommercialHatch,
    ArcCapacitor,
    PlasmaManifold,
}

impl HeldRelic {
    pub const COUNT: usize = 72;
    pub const TRAY_ORDER: [Self; Self::COUNT - 1] = RelicLexicon::TRAY_ORDER;

    #[cfg(test)]
    pub fn next(self) -> Self {
        Self::from_code((self.code() + 1) % (Self::COUNT as u8))
    }

    pub const fn suit_slot(self) -> Option<world::SuitSlot> {
        world::SuitSlot::for_relic_code(self.code())
    }

    pub const fn pigment_coat(self) -> Option<SurfaceCoat> {
        SurfaceCoat::from_canister_code(self.code())
    }

    pub const fn from_pigment_coat(coat: SurfaceCoat) -> Option<Self> {
        match coat.canister_code() {
            Some(code) => Some(Self::from_code(code)),
            None => None,
        }
    }

    pub const fn title(self) -> &'static str { RelicLexicon::new(self).title() }
    pub const fn dossier(self) -> RelicDossier { RelicLexicon::new(self).dossier() }
    pub fn parse_token(&self, token: &str) -> Option<Self> { RelicLexicon::new(*self).parse(token) }
    pub const fn gripped(self) -> bool { !matches!(self, Self::EmptyPalm) }
    pub const fn free_palm(self) -> bool { matches!(self, Self::EmptyPalm) }
    pub const fn right_hand_tool(self) -> bool { matches!(self, Self::CoreDrill | Self::WeldTorch | Self::CoatGun) }
    /// True when this item is a handheld right-hand weapon (sidearm, pulse rifle, etc.).
    pub const fn right_hand_weapon(self) -> bool { false }
    /// True when this item belongs in the right hand (tools, weapons, or placeable blocks/machines).
    pub const fn right_hand_work(self) -> bool {
        self.right_hand_tool() || self.right_hand_weapon() || self.placeable_block()
    }
    pub const fn welding_torch(self) -> bool { matches!(self, Self::WeldTorch) }
    pub const fn offhand_defense(self) -> bool { false }
    pub const fn fits_hand(self, side: f32) -> bool {
        if side > 0.0 { self.right_hand_tool() || self.right_hand_weapon() } else { self.offhand_defense() }
    }
    pub const fn handheld_tool(self) -> bool {
        self.right_hand_tool() || self.right_hand_weapon() || self.offhand_defense()
    }
    pub const fn scalable_module(self) -> bool {
        matches!(self, Self::PropulsionBell | Self::PropellantTank | Self::ThermalFin)
    }
    pub const fn independent_palm_mold(self) -> bool {
        matches!(
            self,
            Self::FieldCamera
                | Self::RocketNozzle
                | Self::RocketCamera
                | Self::CockpitHatch
                | Self::UnnHatch
                | Self::BelterHatch
                | Self::CommercialHatch
                | Self::BoardingLadder
        ) || self.scalable_module()
    }
    pub const fn wearable(self) -> bool { ToolTemper::new(self).wearable() }
    pub const fn endurance_span(self) -> u16 { ToolTemper::new(self).endurance_span() }
    pub const fn harvest_strain(medium: BlockMedium) -> u16 { ToolTemper::harvest_strain(medium) }
    pub const fn rotatable_in_palm(self) -> bool {
        self.placeable_block()
            && !matches!(self, Self::VehicleBlueprint | Self::BlackBoxPod | Self::LaserBeacon)
    }
    pub const fn turnable_in_palm(self) -> bool {
        self.placeable_block() && self.block_medium().mechanical_part()
    }
    pub const fn stowed_block(self) -> bool {
        self.placeable_block()
            && !matches!(
                self,
                Self::CantileverCrane | Self::FieldCamera | Self::VehicleBlueprint | Self::BlackBoxPod
            )
    }
    pub const fn stackable_in_tray(self) -> bool { RelicLexicon::new(self).stackable_in_tray() }
    pub const fn rig_tool(self) -> bool { ToolTemper::new(self).rig_tool() }
    pub const fn placeable_block(self) -> bool { RelicLexicon::new(self).placeable_block() }
    pub const fn construct_block(self) -> bool {
        self.placeable_block() && !matches!(self, Self::VehicleBlueprint)
    }
    pub const fn block_medium(self) -> BlockMedium { RelicLexicon::new(self).block_medium() }
    pub const fn from_medium(medium: BlockMedium) -> Self { RelicLexicon::from_medium(medium) }
    pub const fn martial_style(self) -> MartialStyle { ToolTemper::new(self).martial_style() }
    pub const fn figure(self, mold: BlockMold) -> RelicFigure {
        RelicFigure::new(self, mold, ToolCondition::from_mold(mold))
    }
    pub const fn worn_figure(self, mold: BlockMold, condition: ToolCondition) -> RelicFigure {
        RelicFigure::new(self, mold, condition)
    }
    pub const fn surface_find(self) -> SurfaceFind { RelicLexicon::new(self).surface_find() }
    pub const fn from_surface_find(find: SurfaceFind) -> Self { RelicLexicon::from_surface_find(find) }
}
