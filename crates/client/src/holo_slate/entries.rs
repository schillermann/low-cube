use crate::attire::HeldRelic;
use super::catalog::BlueprintEntry;
use super::station::FabricationStation;

pub(super) const EVA_ENTRIES: [BlueprintEntry; 5] = [
    BlueprintEntry::field(54, HeldRelic::WeldTorch, 1, [(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::field(17, HeldRelic::CoreDrill, 1, [(HeldRelic::TitaniumBillet, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::field(18, HeldRelic::SuitRadio, 1, [(HeldRelic::CopperOre, 2), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::field(7, HeldRelic::FieldCamera, 1, [(HeldRelic::CopperOre, 2), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::field(2, HeldRelic::VehicleBlueprint, 1, [(HeldRelic::CopperOre, 1), (HeldRelic::QuarriedStone, 1)]),
];

pub(super) const HULL_ENTRIES: [BlueprintEntry; 3] = [
    BlueprintEntry::field(0, HeldRelic::PlankBlock, 4, [(HeldRelic::TimberBlock, 1), (HeldRelic::EmptyPalm, 0)]),
    BlueprintEntry::field(13, HeldRelic::TitaniumHull, 4, [(HeldRelic::TitaniumBillet, 2), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::field(1, HeldRelic::CantileverCrane, 1, [(HeldRelic::PlankBlock, 2), (HeldRelic::QuarriedStone, 1)]),
];

pub(super) const MACHINE_ENTRIES: [BlueprintEntry; 7] = [
    BlueprintEntry::field(45, HeldRelic::CargoPod, 1, [(HeldRelic::ExcavatedEarth, 4), (HeldRelic::EmptyPalm, 0)]),
    BlueprintEntry::field(53, HeldRelic::ChromaSynth, 1, [(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::field(19, HeldRelic::ArcFurnace, 1, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::field(20, HeldRelic::AssemblyBench, 1, [(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::field(47, HeldRelic::SuitFoundry, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::field(21, HeldRelic::ElectrolysisPlant, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::field(26, HeldRelic::CrewBerth, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::PlankBlock, 2)]),
];

pub(super) const COCKPIT_ENTRIES: [BlueprintEntry; 8] = [
    BlueprintEntry::field(6, HeldRelic::SteeringWheel, 1, [(HeldRelic::CopperOre, 1), (HeldRelic::PlankBlock, 1)]),
    BlueprintEntry::field(4, HeldRelic::PedalCluster, 1, [(HeldRelic::IronOre, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::field(5, HeldRelic::CarWheel, 4, [(HeldRelic::IronOre, 1), (HeldRelic::PlankBlock, 1)]),
    BlueprintEntry::field(36, HeldRelic::BoardingLadder, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::field(37, HeldRelic::CrashCouch, 1, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::field(38, HeldRelic::CabinLight, 2, [(HeldRelic::TitaniumHull, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::field(39, HeldRelic::CabinPanel, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::field(46, HeldRelic::CabinCabinet, 1, [(HeldRelic::TitaniumHull, 1), (HeldRelic::IronOre, 1)]),
];

pub(super) const SHOP_INDEX_ENTRIES: [BlueprintEntry; 18] = [
    BlueprintEntry::at_station(51, HeldRelic::AlloyHull, 4, FabricationStation::ArcFurnace, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::at_station(14, HeldRelic::CarbonSilicate, 4, FabricationStation::ArcFurnace, [(HeldRelic::QuarriedStone, 2), (HeldRelic::CrustBlock, 1)]),
    BlueprintEntry::at_station(103, HeldRelic::TitaniumBillet, 2, FabricationStation::ArcFurnace, [(HeldRelic::CrustBlock, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::at_station(10, HeldRelic::RocketNozzle, 2, FabricationStation::AssemblyBench, [(HeldRelic::AlloyHull, 2), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::at_station(11, HeldRelic::FusionTorch, 1, FabricationStation::AssemblyBench, [(HeldRelic::TitaniumBillet, 2), (HeldRelic::GoldOre, 2)]),
    BlueprintEntry::at_station(27, HeldRelic::PropulsionBell, 1, FabricationStation::AssemblyBench, [(HeldRelic::TitaniumHull, 1), (HeldRelic::GoldOre, 1)]),
    BlueprintEntry::at_station(28, HeldRelic::PropellantTank, 1, FabricationStation::AssemblyBench, [(HeldRelic::TitaniumHull, 1), (HeldRelic::IronOre, 1)]),
    BlueprintEntry::at_station(29, HeldRelic::ThermalFin, 1, FabricationStation::AssemblyBench, [(HeldRelic::CopperOre, 2), (HeldRelic::CarbonSilicate, 1)]),
    BlueprintEntry::at_station(8, HeldRelic::AircraftEngine, 1, FabricationStation::AssemblyBench, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::at_station(9, HeldRelic::FlightConsole, 1, FabricationStation::AssemblyBench, [(HeldRelic::AlloyHull, 2), (HeldRelic::GoldOre, 2)]),
    BlueprintEntry::at_station(25, HeldRelic::DockingRing, 1, FabricationStation::AssemblyBench, [(HeldRelic::TitaniumHull, 2), (HeldRelic::IronOre, 2)]),
    BlueprintEntry::at_station(22, HeldRelic::AirlockChamber, 1, FabricationStation::AssemblyBench, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CopperOre, 1)]),
    BlueprintEntry::at_station(58, HeldRelic::ArcCapacitor, 1, FabricationStation::AssemblyBench, [(HeldRelic::AlloyHull, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::at_station(59, HeldRelic::PlasmaManifold, 1, FabricationStation::AssemblyBench, [(HeldRelic::TitaniumHull, 2), (HeldRelic::GoldOre, 2)]),
    BlueprintEntry::at_station(32, HeldRelic::CoatGun, 1, FabricationStation::AssemblyBench, [(HeldRelic::AlloyHull, 1), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::at_station(48, HeldRelic::MagBoots, 1, FabricationStation::SuitFoundry, [(HeldRelic::IronOre, 2), (HeldRelic::CopperOre, 2)]),
    BlueprintEntry::at_station(49, HeldRelic::EvaJetpack, 1, FabricationStation::SuitFoundry, [(HeldRelic::TitaniumHull, 2), (HeldRelic::GoldOre, 2)]),
    BlueprintEntry::at_station(50, HeldRelic::GCompressionVest, 1, FabricationStation::SuitFoundry, [(HeldRelic::TitaniumHull, 2), (HeldRelic::CarbonSilicate, 2)]),
];
