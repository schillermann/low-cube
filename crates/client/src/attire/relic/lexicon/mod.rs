mod bridge;
mod cabin_dossiers;
mod dossier;

use world::{BlockMedium, SurfaceFind};
use super::HeldRelic;
use self::bridge::RelicWorldBridge;
pub use self::dossier::RelicDossier;

/// Domain lexicon and property catalog for Space-Age `HeldRelic` items (`1` field).
pub struct RelicLexicon {
    relic: HeldRelic,
}

impl RelicLexicon {
    pub const TRAY_ORDER: [HeldRelic; HeldRelic::COUNT - 1] = [
        HeldRelic::MagBoots,
        HeldRelic::EvaJetpack,
        HeldRelic::GCompressionVest,
        HeldRelic::CoreDrill,
        HeldRelic::WeldTorch,
        HeldRelic::CoatGun,
        HeldRelic::CarbideBore,
        HeldRelic::PlasmaCutter,
        HeldRelic::ArcCapacitor,
        HeldRelic::PlasmaManifold,
        HeldRelic::BlackPigment,
        HeldRelic::WhitePigment,
        HeldRelic::RedPigment,
        HeldRelic::OrangePigment,
        HeldRelic::YellowPigment,
        HeldRelic::BluePigment,
        HeldRelic::GreenPigment,
        HeldRelic::GreyPigment,
        HeldRelic::SuitRadio,
        HeldRelic::TitaniumBillet,
        HeldRelic::PropulsionBell,
        HeldRelic::PropellantTank,
        HeldRelic::ThermalFin,
        HeldRelic::ArcFurnace,
        HeldRelic::AssemblyBench,
        HeldRelic::ElectrolysisPlant,
        HeldRelic::AirlockChamber,
        HeldRelic::PhosphorConsole,
        HeldRelic::DockingRing,
        HeldRelic::CrewBerth,
        HeldRelic::GoldOre,
        HeldRelic::IronOre,
        HeldRelic::CopperOre,
        HeldRelic::PedalCluster,
        HeldRelic::CarWheel,
        HeldRelic::SteeringWheel,
        HeldRelic::FlightConsole,
        HeldRelic::CrashCouch,
        HeldRelic::FusionTorch,
        HeldRelic::RocketNozzle,
        HeldRelic::RocketCamera,
        HeldRelic::TitaniumHull,
        HeldRelic::AlloyHull,
        HeldRelic::CarbonSilicate,
        HeldRelic::ArmoredViewport,
        HeldRelic::LandingLeg,
        HeldRelic::CockpitHatch,
        HeldRelic::UnnHatch,
        HeldRelic::BelterHatch,
        HeldRelic::CommercialHatch,
        HeldRelic::BoardingLadder,
        HeldRelic::CabinLight,
        HeldRelic::CabinPanel,
        HeldRelic::WallDisplay,
        HeldRelic::CargoPod,
        HeldRelic::CabinCabinet,
        HeldRelic::SuitFoundry,
        HeldRelic::ChromaSynth,
        HeldRelic::LaserBeacon,
        HeldRelic::BlackBoxPod,
        HeldRelic::AircraftEngine,
        HeldRelic::ExcavatedEarth,
        HeldRelic::CrustBlock,
        HeldRelic::VitrifiedBasalt,
        HeldRelic::QuarriedStone,
        HeldRelic::TimberBlock,
        HeldRelic::PlankBlock,
        HeldRelic::FieldCamera,
        HeldRelic::VehicleBlueprint,
        HeldRelic::SpawnStone,
        HeldRelic::CantileverCrane,
    ];

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(relic: HeldRelic) -> Self {
        Self { relic }
    }

    pub const fn placeable_block(&self) -> bool {
        !matches!(
            self.relic,
            HeldRelic::EmptyPalm
                | HeldRelic::CoreDrill
                | HeldRelic::WeldTorch
                | HeldRelic::CoatGun
                | HeldRelic::CarbideBore
                | HeldRelic::PlasmaCutter
                | HeldRelic::ArcCapacitor
                | HeldRelic::PlasmaManifold
                | HeldRelic::BlackPigment
                | HeldRelic::WhitePigment
                | HeldRelic::RedPigment
                | HeldRelic::OrangePigment
                | HeldRelic::YellowPigment
                | HeldRelic::BluePigment
                | HeldRelic::GreenPigment
                | HeldRelic::GreyPigment
                | HeldRelic::SuitRadio
                | HeldRelic::TitaniumBillet
                | HeldRelic::MagBoots
                | HeldRelic::EvaJetpack
                | HeldRelic::GCompressionVest
        )
    }

    pub const fn stackable_in_tray(&self) -> bool {
        !matches!(
            self.relic,
            HeldRelic::EmptyPalm
                | HeldRelic::CoreDrill
                | HeldRelic::WeldTorch
                | HeldRelic::CoatGun
                | HeldRelic::CarbideBore
                | HeldRelic::PlasmaCutter
                | HeldRelic::ArcCapacitor
                | HeldRelic::PlasmaManifold
                | HeldRelic::SuitRadio
                | HeldRelic::FieldCamera
                | HeldRelic::VehicleBlueprint
                | HeldRelic::CantileverCrane
                | HeldRelic::MagBoots
                | HeldRelic::EvaJetpack
                | HeldRelic::GCompressionVest
        )
    }

    pub const fn title(&self) -> &'static str {
        match self.relic {
            HeldRelic::EmptyPalm => "EMPTY SATCHEL",
            HeldRelic::QuarriedStone => "STONE BLOCK",
            HeldRelic::CoreDrill => "CORE DRILL",
            HeldRelic::CarbideBore => "CARBIDE BORE",
            HeldRelic::PlasmaCutter => "PLASMA CUTTER",
            HeldRelic::CoatGun => "COAT GUN",
            HeldRelic::BlackPigment => "BLACK PIGMENT",
            HeldRelic::WhitePigment => "WHITE PIGMENT",
            HeldRelic::RedPigment => "RED PIGMENT",
            HeldRelic::OrangePigment => "ORANGE PIGMENT",
            HeldRelic::YellowPigment => "YELLOW PIGMENT",
            HeldRelic::BluePigment => "BLUE PIGMENT",
            HeldRelic::GreenPigment => "GREEN PIGMENT",
            HeldRelic::GreyPigment => "GREY PIGMENT",
            HeldRelic::SuitRadio => "SUIT RADIO",
            HeldRelic::ExcavatedEarth => "EARTH BLOCK",
            HeldRelic::TimberBlock => "WOOD BLOCK",
            HeldRelic::PlankBlock => "WOOD PLANKS",
            HeldRelic::CrustBlock => "CRUST BLOCK",
            HeldRelic::CantileverCrane => "CRANE LIFT",
            HeldRelic::SteeringWheel => "STEERING WHEEL",
            HeldRelic::AircraftEngine => "PLANE ENGINE",
            HeldRelic::FlightConsole => "FLIGHT CONSOLE",
            HeldRelic::FusionTorch => "FUSION TORCH",
            HeldRelic::RocketNozzle => "ROCKET NOZZLE",
            HeldRelic::RocketCamera => "ROCKET CAMERA",
            HeldRelic::CarWheel => "CAR WHEEL",
            HeldRelic::FieldCamera => "FIELD CAMERA",
            HeldRelic::PedalCluster => "PEDAL BLOCK",
            HeldRelic::CopperOre => "COPPER ORE",
            HeldRelic::IronOre => "IRON ORE",
            HeldRelic::GoldOre => "GOLD ORE",
            HeldRelic::VehicleBlueprint => "BLUEPRINT BLOCK",
            HeldRelic::SpawnStone => "SPAWN STONE",
            HeldRelic::TitaniumHull => "TITANIUM HULL",
            HeldRelic::AlloyHull => "ALLOY HULL",
            HeldRelic::CarbonSilicate => "CARBON LACE",
            HeldRelic::VitrifiedBasalt => "VITRIFIED BASALT",
            HeldRelic::BlackBoxPod => "BLACKBOX POD",
            HeldRelic::LaserBeacon => "LASER BEACON",
            HeldRelic::TitaniumBillet => "SPACE TITANIUM",
            HeldRelic::ArcFurnace => "ARC FURNACE",
            HeldRelic::AssemblyBench => "ASSEMBLY BENCH",
            HeldRelic::ElectrolysisPlant => "ELECTROLYSIS PLANT",
            HeldRelic::AirlockChamber => "AIRLOCK CHAMBER",
            HeldRelic::PhosphorConsole => "PHOSPHOR CONSOLE",
            HeldRelic::DockingRing => "DOCKING RING",
            HeldRelic::CrewBerth => "CREW BERTH",
            HeldRelic::PropulsionBell => "PROPULSION BELL",
            HeldRelic::PropellantTank => "PROPELLANT TANK",
            HeldRelic::ThermalFin => "THERMAL FIN",
            HeldRelic::ArmoredViewport => "ARMORED VIEWPORT",
            HeldRelic::LandingLeg => "LANDING LEG",
            HeldRelic::CockpitHatch => "MCRN HATCH",
            HeldRelic::UnnHatch => "UNN HATCH",
            HeldRelic::BelterHatch => "BELTER HATCH",
            HeldRelic::CommercialHatch => "COMMERCIAL HATCH",
            HeldRelic::BoardingLadder => "BOARDING LADDER",
            HeldRelic::CrashCouch => "CRASH COUCH",
            HeldRelic::CabinLight => "CABIN LIGHT",
            HeldRelic::CabinPanel => "CABIN PANEL",
            HeldRelic::CargoPod => "CARGO POD",
            HeldRelic::CabinCabinet => "CABIN CABINET",
            HeldRelic::SuitFoundry => "SUIT FOUNDRY",
            HeldRelic::MagBoots => "MAG-LOCK BOOTS",
            HeldRelic::EvaJetpack => "COLD-GAS JETPACK",
            HeldRelic::GCompressionVest => "HIGH-G VEST",
            HeldRelic::WallDisplay => "WALL DISPLAY",
            HeldRelic::ChromaSynth => "HULL COAT UNIT",
            HeldRelic::WeldTorch => "EVA ARC TORCH",
            HeldRelic::ArcCapacitor => "ARC CAPACITOR MK.II",
            HeldRelic::PlasmaManifold => "PLASMA MANIFOLD MK.III",
        }
    }

    pub const fn dossier(&self) -> RelicDossier {
        RelicDossier::for_relic(self.relic)
    }

    pub const fn block_medium(&self) -> BlockMedium {
        RelicWorldBridge::new(self.relic).block_medium()
    }

    pub const fn from_medium(medium: BlockMedium) -> HeldRelic {
        RelicWorldBridge::from_medium(medium)
    }

    pub const fn surface_find(&self) -> SurfaceFind {
        RelicWorldBridge::new(self.relic).surface_find()
    }

    pub const fn from_surface_find(find: SurfaceFind) -> HeldRelic {
        RelicWorldBridge::from_surface_find(find)
    }
}
