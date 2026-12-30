use super::{HeldRelic, RelicLexicon};

pub(super) trait RelicTokenLexicon {
    fn parse(&self, token: &str) -> Option<HeldRelic>;
}

impl RelicTokenLexicon for RelicLexicon {
    fn parse(&self, token: &str) -> Option<HeldRelic> {
        let key: String = token
            .trim()
            .chars()
            .filter(|c| !matches!(c, '_' | '-' | ' '))
            .map(|c| c.to_ascii_lowercase())
            .collect();
        match key.as_str() {
            "camera" | "fieldcamera" => Some(HeldRelic::FieldCamera),
            "stoneblock" | "quarriedstone" | "stone" => Some(HeldRelic::QuarriedStone),
            "coredrill" | "drill" | "kernbohrer" => Some(HeldRelic::CoreDrill),
            "suitradio" | "radio" | "transceiver" | "funkgeraet" => Some(HeldRelic::SuitRadio),
            "earthblock" | "excavatedearth" | "earth" | "dirt" | "regolith" => Some(HeldRelic::ExcavatedEarth),
            "woodblock" | "timberblock" | "timber" => Some(HeldRelic::TimberBlock),
            "woodplanks" | "plankblock" | "planks" => Some(HeldRelic::PlankBlock),
            "crustblock" | "crust" => Some(HeldRelic::CrustBlock),
            "cranelift" | "cantilevercrane" | "crane" => Some(HeldRelic::CantileverCrane),
            "steeringwheel" | "steering" => Some(HeldRelic::SteeringWheel),
            "planeengine" | "aircraftengine" => Some(HeldRelic::AircraftEngine),
            "flightconsole" | "console" | "steuerkonsole" => Some(HeldRelic::FlightConsole),
            "fusiontorch" | "fusiondrive" | "epstein" | "fusionsantrieb" => Some(HeldRelic::FusionTorch),
            "rocketnozzle" | "nozzle" | "triebwerk" | "rocket" => Some(HeldRelic::RocketNozzle),
            "rocketcamera" | "hullcamera" | "spacecamera" | "raketenkamera" | "nosecamera" => Some(HeldRelic::RocketCamera),
            "carwheel" | "wheel" => Some(HeldRelic::CarWheel),
            "pedalblock" | "pedalcluster" | "pedals" | "pedal" => Some(HeldRelic::PedalCluster),
            "copperore" | "copper" | "kupfer" => Some(HeldRelic::CopperOre),
            "ironore" | "iron" | "eisen" => Some(HeldRelic::IronOre),
            "goldore" | "gold" | "golderz" => Some(HeldRelic::GoldOre),
            "blueprint" | "blueprintblock" | "vehicleblueprint" | "bauplan" => Some(HeldRelic::VehicleBlueprint),
            "spawnstone" | "spawnblock" | "spawnpoint" | "arrivalstone" => Some(HeldRelic::SpawnStone),
            "titaniumhull" | "titanium" | "titaniumalloy" | "titan" | "titanhuelle" => Some(HeldRelic::TitaniumHull),
            "alloyhull" | "earthhull" | "aluminumhull" | "aluminium" | "stahlhuelle" | "aluhuelle" => Some(HeldRelic::AlloyHull),
            "carbonsilicate" | "carbonlace" | "silicatelace" | "cermet" | "keramik" => Some(HeldRelic::CarbonSilicate),
            "vitrifiedbasalt" | "fusedbasalt" | "scorchbasalt" | "schmelzbasalt" => Some(HeldRelic::VitrifiedBasalt),
            "blackboxpod" | "blackbox" | "flightblackbox" | "flugschreiber" => Some(HeldRelic::BlackBoxPod),
            "laserbeacon" | "opticalbeacon" | "leuchtfeuer" | "beacon" => Some(HeldRelic::LaserBeacon),
            "titaniumbillet" | "spacetitanium" | "titanrohling" | "titanbarren" => Some(HeldRelic::TitaniumBillet),
            "arcfurnace" | "lichtbogenschmelze" | "furnace" => Some(HeldRelic::ArcFurnace),
            "assemblybench" | "fabrikator" | "bench" => Some(HeldRelic::AssemblyBench),
            "electrolysisplant" | "elektrolyse" | "electrolysis" => Some(HeldRelic::ElectrolysisPlant),
            "airlockchamber" | "airlock" | "luftschleuse" => Some(HeldRelic::AirlockChamber),
            "phosphorconsole" | "phosphorflugkonsole" => Some(HeldRelic::PhosphorConsole),
            "dockingring" | "andockring" => Some(HeldRelic::DockingRing),
            "crewberth" | "spawnkoje" | "koje" | "berth" => Some(HeldRelic::CrewBerth),
            "propulsionbell" | "scalablethruster" | "skalierbarerthruster" => Some(HeldRelic::PropulsionBell),
            "propellanttank" | "scalabletank" | "treibstofftank" => Some(HeldRelic::PropellantTank),
            "thermalfin" | "scalableradiator" | "kuehlfinne" => Some(HeldRelic::ThermalFin),
            "carbidebore" | "carbide" | "stonecutter" | "steinaufsatz" => Some(HeldRelic::CarbideBore),
            "plasmacutter" | "plasma" | "plasmabrenner" | "plasmaaufsatz" => Some(HeldRelic::PlasmaCutter),
            "coatgun" | "spraygun" | "paintgun" | "lackierpistole" => Some(HeldRelic::CoatGun),
            "armoredviewport" | "viewport" | "sichtluke" | "visor" => Some(HeldRelic::ArmoredViewport),
            "landingleg" | "landingstrut" | "landebein" | "stuetze" => Some(HeldRelic::LandingLeg),
            "cockpithatch" | "mcrnhatch" | "hatch" | "einstiegsluke" | "luke" => Some(HeldRelic::CockpitHatch),
            "unnhatch" | "unnairlock" => Some(HeldRelic::UnnHatch),
            "belterhatch" | "tychohatch" => Some(HeldRelic::BelterHatch),
            "commercialhatch" | "civilianhatch" => Some(HeldRelic::CommercialHatch),
            "boardingladder" | "ladder" | "leiter" | "einstiegsleiter" => Some(HeldRelic::BoardingLadder),
            "crashcouch" | "couch" | "pilotseat" | "raketenstuhl" => Some(HeldRelic::CrashCouch),
            "cabinlight" | "lightstrip" | "kabinenlicht" => Some(HeldRelic::CabinLight),
            "cabinpanel" | "wallpanel" | "kabinenpanel" => Some(HeldRelic::CabinPanel),
            "cargopod" | "cargo" | "crate" | "fracht" | "frachtkiste" => Some(HeldRelic::CargoPod),
            "cabincabinet" | "suitlocker" | "locker" | "spind" | "schrank" => Some(HeldRelic::CabinCabinet),
            "suitfoundry" | "suitpress" | "evafoundry" | "anzugmaschine" => Some(HeldRelic::SuitFoundry),
            "magboots" | "maglockboots" | "magnetstiefel" | "boots" => Some(HeldRelic::MagBoots),
            "evajetpack" | "jetpack" | "mmu" | "raketenrucksack" => Some(HeldRelic::EvaJetpack),
            "gvest" | "compressionvest" | "highgvest" | "gsuit" | "druckweste" => Some(HeldRelic::GCompressionVest),
            "walldisplay" | "digitaldisplay" | "display" | "sign" | "schild" => Some(HeldRelic::WallDisplay),
            "chromasynth" | "chemosynthesizer" | "pigmentmachine" | "farbmaschine" | "chromalab" => Some(HeldRelic::ChromaSynth),
            "weldtorch" | "arctorch" | "schweissgeraet" | "schweisser" | "welder" => Some(HeldRelic::WeldTorch),
            "arccapacitor" | "weldermk2" | "lichtbogenkondensator" => Some(HeldRelic::ArcCapacitor),
            "plasmamanifold" | "weldermk3" | "plasmaverteiler" => Some(HeldRelic::PlasmaManifold),
            "blackpigment" | "schwarzfarbe" | "matteblack" => Some(HeldRelic::BlackPigment),
            "whitepigment" | "weissfarbe" | "ceramicwhite" => Some(HeldRelic::WhitePigment),
            "redpigment" | "rotfarbe" | "signalred" => Some(HeldRelic::RedPigment),
            "orangepigment" | "orangefarbe" | "safetyorange" => Some(HeldRelic::OrangePigment),
            "yellowpigment" | "gelbfarbe" | "hazardyellow" => Some(HeldRelic::YellowPigment),
            "bluepigment" | "blaufarbe" | "cobaltblue" => Some(HeldRelic::BluePigment),
            "greenpigment" | "gruenfarbe" | "oxidegreen" => Some(HeldRelic::GreenPigment),
            "greypigment" | "graufarbe" | "alloygrey" => Some(HeldRelic::GreyPigment),
            _ => None,
        }
    }
}
