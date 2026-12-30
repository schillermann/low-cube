use world::{BlockMedium, SurfaceFind};
use super::super::HeldRelic;

pub(super) struct RelicWorldBridge {
    relic: HeldRelic,
}

impl RelicWorldBridge {
    pub(super) const fn new(relic: HeldRelic) -> Self {
        Self { relic }
    }

    pub(super) const fn block_medium(&self) -> BlockMedium {
        match self.relic {
            HeldRelic::CrustBlock => BlockMedium::CrustRock,
            HeldRelic::QuarriedStone => BlockMedium::QuarriedStone,
            HeldRelic::TimberBlock => BlockMedium::RawTimber,
            HeldRelic::PlankBlock => BlockMedium::PlanedPlanks,
            HeldRelic::CantileverCrane => BlockMedium::CantileverRig,
            HeldRelic::SteeringWheel => BlockMedium::SteeringWheel,
            HeldRelic::AircraftEngine => BlockMedium::AircraftEngine,
            HeldRelic::FlightConsole => BlockMedium::FlightConsole,
            HeldRelic::CrashCouch => BlockMedium::CrashCouch,
            HeldRelic::FusionTorch => BlockMedium::FusionTorch,
            HeldRelic::RocketNozzle => BlockMedium::RocketNozzle,
            HeldRelic::RocketCamera => BlockMedium::RocketCamera,
            HeldRelic::CarWheel => BlockMedium::CarWheel,
            HeldRelic::FieldCamera => BlockMedium::FieldCamera,
            HeldRelic::PedalCluster => BlockMedium::PedalCluster,
            HeldRelic::CopperOre => BlockMedium::CopperOre,
            HeldRelic::IronOre => BlockMedium::IronOre,
            HeldRelic::GoldOre => BlockMedium::GoldOre,
            HeldRelic::VehicleBlueprint => BlockMedium::VehicleBlueprint,
            HeldRelic::SpawnStone => BlockMedium::SpawnStone,
            HeldRelic::TitaniumHull => BlockMedium::TitaniumHull,
            HeldRelic::AlloyHull => BlockMedium::AlloyHull,
            HeldRelic::CarbonSilicate => BlockMedium::CarbonSilicate,
            HeldRelic::VitrifiedBasalt => BlockMedium::VitrifiedBasalt,
            HeldRelic::BlackBoxPod => BlockMedium::BlackBoxPod,
            HeldRelic::LaserBeacon => BlockMedium::LaserBeacon,
            HeldRelic::ArcFurnace => BlockMedium::ArcFurnace,
            HeldRelic::AssemblyBench => BlockMedium::AssemblyBench,
            HeldRelic::ElectrolysisPlant => BlockMedium::ElectrolysisPlant,
            HeldRelic::AirlockChamber => BlockMedium::AirlockChamber,
            HeldRelic::PhosphorConsole => BlockMedium::PhosphorConsole,
            HeldRelic::DockingRing => BlockMedium::DockingRing,
            HeldRelic::CrewBerth => BlockMedium::CrewBerth,
            HeldRelic::PropulsionBell => BlockMedium::PropulsionBell,
            HeldRelic::PropellantTank => BlockMedium::PropellantTank,
            HeldRelic::ThermalFin => BlockMedium::ThermalFin,
            HeldRelic::ArmoredViewport => BlockMedium::ArmoredViewport,
            HeldRelic::LandingLeg => BlockMedium::LandingLeg,
            HeldRelic::CockpitHatch => BlockMedium::CockpitHatch,
            HeldRelic::UnnHatch => BlockMedium::UnnHatch,
            HeldRelic::BelterHatch => BlockMedium::BelterHatch,
            HeldRelic::CommercialHatch => BlockMedium::CommercialHatch,
            HeldRelic::BoardingLadder => BlockMedium::BoardingLadder,
            HeldRelic::CabinLight => BlockMedium::CabinLight,
            HeldRelic::CabinPanel => BlockMedium::CabinPanel,
            HeldRelic::CargoPod => BlockMedium::CargoPod,
            HeldRelic::CabinCabinet => BlockMedium::CabinCabinet,
            HeldRelic::SuitFoundry => BlockMedium::SuitFoundry,
            HeldRelic::WallDisplay => BlockMedium::WallDisplay,
            HeldRelic::ChromaSynth => BlockMedium::ChromaSynth,
            _ => BlockMedium::TurfEarth,
        }
    }

    pub(super) const fn from_medium(medium: BlockMedium) -> HeldRelic {
        match medium {
            BlockMedium::TurfEarth | BlockMedium::Sand => HeldRelic::ExcavatedEarth,
            BlockMedium::CrustRock => HeldRelic::CrustBlock,
            BlockMedium::QuarriedStone => HeldRelic::QuarriedStone,
            BlockMedium::RawTimber => HeldRelic::TimberBlock,
            BlockMedium::PlanedPlanks => HeldRelic::PlankBlock,
            BlockMedium::CantileverRig => HeldRelic::CantileverCrane,
            BlockMedium::SteeringWheel => HeldRelic::SteeringWheel,
            BlockMedium::AircraftEngine => HeldRelic::AircraftEngine,
            BlockMedium::FlightConsole => HeldRelic::FlightConsole,
            BlockMedium::CrashCouch => HeldRelic::CrashCouch,
            BlockMedium::RocketNozzle => HeldRelic::RocketNozzle,
            BlockMedium::RocketCamera => HeldRelic::RocketCamera,
            BlockMedium::CarWheel => HeldRelic::CarWheel,
            BlockMedium::FieldCamera => HeldRelic::FieldCamera,
            BlockMedium::PedalCluster => HeldRelic::PedalCluster,
            BlockMedium::CopperOre => HeldRelic::CopperOre,
            BlockMedium::IronOre => HeldRelic::IronOre,
            BlockMedium::GoldOre => HeldRelic::GoldOre,
            BlockMedium::VehicleBlueprint => HeldRelic::VehicleBlueprint,
            BlockMedium::FusionTorch => HeldRelic::FusionTorch,
            BlockMedium::SpawnStone => HeldRelic::SpawnStone,
            BlockMedium::TitaniumHull => HeldRelic::TitaniumHull,
            BlockMedium::AlloyHull => HeldRelic::AlloyHull,
            BlockMedium::CarbonSilicate => HeldRelic::CarbonSilicate,
            BlockMedium::VitrifiedBasalt => HeldRelic::VitrifiedBasalt,
            BlockMedium::BlackBoxPod => HeldRelic::BlackBoxPod,
            BlockMedium::LaserBeacon => HeldRelic::LaserBeacon,
            BlockMedium::ArcFurnace => HeldRelic::ArcFurnace,
            BlockMedium::AssemblyBench => HeldRelic::AssemblyBench,
            BlockMedium::ElectrolysisPlant => HeldRelic::ElectrolysisPlant,
            BlockMedium::AirlockChamber => HeldRelic::AirlockChamber,
            BlockMedium::PhosphorConsole => HeldRelic::PhosphorConsole,
            BlockMedium::DockingRing => HeldRelic::DockingRing,
            BlockMedium::CrewBerth => HeldRelic::CrewBerth,
            BlockMedium::PropulsionBell => HeldRelic::PropulsionBell,
            BlockMedium::PropellantTank => HeldRelic::PropellantTank,
            BlockMedium::ThermalFin => HeldRelic::ThermalFin,
            BlockMedium::ArmoredViewport => HeldRelic::ArmoredViewport,
            BlockMedium::LandingLeg => HeldRelic::LandingLeg,
            BlockMedium::CockpitHatch => HeldRelic::CockpitHatch,
            BlockMedium::UnnHatch => HeldRelic::UnnHatch,
            BlockMedium::BelterHatch => HeldRelic::BelterHatch,
            BlockMedium::CommercialHatch => HeldRelic::CommercialHatch,
            BlockMedium::BoardingLadder => HeldRelic::BoardingLadder,
            BlockMedium::CabinLight => HeldRelic::CabinLight,
            BlockMedium::CabinPanel => HeldRelic::CabinPanel,
            BlockMedium::CargoPod => HeldRelic::CargoPod,
            BlockMedium::CabinCabinet => HeldRelic::CabinCabinet,
            BlockMedium::SuitFoundry => HeldRelic::SuitFoundry,
            BlockMedium::WallDisplay => HeldRelic::WallDisplay,
            BlockMedium::ChromaSynth => HeldRelic::ChromaSynth,
            BlockMedium::OriginStone => HeldRelic::EmptyPalm,
        }
    }

    pub(super) const fn surface_find(&self) -> SurfaceFind {
        match self.relic {
            HeldRelic::EmptyPalm => SurfaceFind::EmptyHanded,
            HeldRelic::CoreDrill => SurfaceFind::CoreDrill,
            HeldRelic::SuitRadio => SurfaceFind::SuitRadio,
            HeldRelic::TitaniumBillet => SurfaceFind::TitaniumBillet,
            HeldRelic::CarbideBore => SurfaceFind::CarbideBore,
            HeldRelic::PlasmaCutter => SurfaceFind::PlasmaCutter,
            HeldRelic::CoatGun => SurfaceFind::CoatGun,
            HeldRelic::MagBoots => SurfaceFind::MagBoots,
            HeldRelic::EvaJetpack => SurfaceFind::EvaJetpack,
            HeldRelic::GCompressionVest => SurfaceFind::GCompressionVest,
            HeldRelic::WeldTorch => SurfaceFind::WeldTorch,
            relic if relic.pigment_coat().is_some() => match relic.pigment_coat() {
                Some(coat) => SurfaceFind::PigmentCanister(coat),
                None => SurfaceFind::EmptyHanded,
            },
            _ => SurfaceFind::LooseBlock(self.block_medium()),
        }
    }

    pub(super) const fn from_surface_find(find: SurfaceFind) -> HeldRelic {
        match find {
            SurfaceFind::EmptyHanded => HeldRelic::EmptyPalm,
            SurfaceFind::CoreDrill => HeldRelic::CoreDrill,
            SurfaceFind::SuitRadio => HeldRelic::SuitRadio,
            SurfaceFind::TitaniumBillet => HeldRelic::TitaniumBillet,
            SurfaceFind::CarbideBore => HeldRelic::CarbideBore,
            SurfaceFind::PlasmaCutter => HeldRelic::PlasmaCutter,
            SurfaceFind::CoatGun => HeldRelic::CoatGun,
            SurfaceFind::MagBoots => HeldRelic::MagBoots,
            SurfaceFind::EvaJetpack => HeldRelic::EvaJetpack,
            SurfaceFind::GCompressionVest => HeldRelic::GCompressionVest,
            SurfaceFind::WeldTorch => HeldRelic::WeldTorch,
            SurfaceFind::PigmentCanister(coat) => match HeldRelic::from_pigment_coat(coat) {
                Some(relic) => relic,
                None => HeldRelic::EmptyPalm,
            },
            SurfaceFind::LooseBlock(medium) => Self::from_medium(medium),
        }
    }
}
