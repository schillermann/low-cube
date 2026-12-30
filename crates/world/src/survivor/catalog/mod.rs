mod recipes;

use crate::{BlockMedium, SurfaceFind};
use self::recipes::RecipeLedger;

/// Total number of Space-Age held/stowed item codes (`0..=71`, fitting inside the 7-bit `0..=127` palm wire span).
pub const RELIC_SLOT_COUNT: usize = 72;

/// Domain catalog mapping `BlockMedium`, `SurfaceFind`, config tokens, and Space-Age fabrication recipes to item codes (`<= 4` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelicCatalog {
    code: u8,
}

impl RelicCatalog {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(code: u8) -> Self {
        Self { code }
    }

    pub const fn code(self) -> u8 {
        self.code
    }

    pub const fn guest_permitted(self) -> bool {
        self.code > 0
            && (self.code as usize) < RELIC_SLOT_COUNT
            && self.code != 23
    }

    /// Indicates whether a survivor may expend this item through wear or consumption.
    pub const fn expendable(self) -> bool {
        false
    }

    pub const fn slug(self) -> &'static str {
        match self.code {
            1 => "quarried_stone",
            2 => "core_drill",
            3 => "suit_radio",
            4 => "earth",
            5 => "timber",
            6 => "planks",
            7 => "crust_rock",
            8 => "cantilever_crane",
            9 => "steering_wheel",
            10 => "aircraft_engine",
            11 => "flight_console",
            12 => "crash_couch",
            13 => "car_wheel",
            14 => "field_camera",
            15 => "pedal_cluster",
            16 => "copper_ore",
            17 => "iron_ore",
            18 => "gold_ore",
            19 => "rocket_nozzle",
            20 => "rocket_camera",
            21 => "vehicle_blueprint",
            22 => "fusion_torch",
            23 => "spawn_stone",
            24 => "titanium_hull",
            25 => "carbon_silicate",
            26 => "vitrified_basalt",
            27 => "black_box_pod",
            28 => "laser_beacon",
            29 => "titanium_billet",
            30 => "arc_furnace",
            31 => "assembly_bench",
            32 => "electrolysis_plant",
            33 => "airlock_chamber",
            34 => "alloy_hull",
            35 => "phosphor_console",
            36 => "docking_ring",
            37 => "crew_berth",
            38 => "propulsion_bell",
            39 => "propellant_tank",
            40 => "thermal_fin",
            41 => "carbide_bore",
            42 => "plasma_cutter",
            43 => "coat_gun",
            44 => "armored_viewport",
            45 => "landing_leg",
            46 => "cockpit_hatch",
            47 => "boarding_ladder",
            48 => "black_pigment",
            49 => "white_pigment",
            50 => "red_pigment",
            51 => "orange_pigment",
            52 => "yellow_pigment",
            53 => "blue_pigment",
            54 => "green_pigment",
            55 => "grey_pigment",
            56 => "cabin_light",
            57 => "cabin_panel",
            58 => "cargo_pod",
            59 => "cabin_cabinet",
            60 => "suit_foundry",
            61 => "mag_boots",
            62 => "eva_jetpack",
            63 => "g_vest",
            64 => "wall_display",
            65 => "chroma_synth",
            66 => "weld_torch",
            67 => "unn_hatch",
            68 => "belter_hatch",
            69 => "commercial_hatch",
            70 => "arc_capacitor",
            71 => "plasma_manifold",
            _ => "empty",
        }
    }

    pub const fn from_medium(medium: BlockMedium) -> u8 {
        match medium {
            BlockMedium::QuarriedStone => 1,
            BlockMedium::TurfEarth | BlockMedium::Sand => 4,
            BlockMedium::RawTimber => 5,
            BlockMedium::PlanedPlanks => 6,
            BlockMedium::CrustRock => 7,
            BlockMedium::CantileverRig => 8,
            BlockMedium::SteeringWheel => 9,
            BlockMedium::AircraftEngine => 10,
            BlockMedium::FlightConsole => 11,
            BlockMedium::CrashCouch => 12,
            BlockMedium::CarWheel => 13,
            BlockMedium::FieldCamera => 14,
            BlockMedium::PedalCluster => 15,
            BlockMedium::CopperOre => 16,
            BlockMedium::IronOre => 17,
            BlockMedium::GoldOre => 18,
            BlockMedium::RocketNozzle => 19,
            BlockMedium::RocketCamera => 20,
            BlockMedium::VehicleBlueprint => 21,
            BlockMedium::FusionTorch => 22,
            BlockMedium::SpawnStone => 23,
            BlockMedium::TitaniumHull => 24,
            BlockMedium::CarbonSilicate => 25,
            BlockMedium::VitrifiedBasalt => 26,
            BlockMedium::BlackBoxPod => 27,
            BlockMedium::LaserBeacon => 28,
            BlockMedium::ArcFurnace => 30,
            BlockMedium::AssemblyBench => 31,
            BlockMedium::ElectrolysisPlant => 32,
            BlockMedium::AirlockChamber => 33,
            BlockMedium::PhosphorConsole => 35,
            BlockMedium::DockingRing => 36,
            BlockMedium::CrewBerth => 37,
            BlockMedium::PropulsionBell => 38,
            BlockMedium::PropellantTank => 39,
            BlockMedium::ThermalFin => 40,
            BlockMedium::ArmoredViewport => 44,
            BlockMedium::LandingLeg => 45,
            BlockMedium::CockpitHatch => 46,
            BlockMedium::BoardingLadder => 47,
            BlockMedium::CabinLight => 56,
            BlockMedium::CabinPanel => 57,
            BlockMedium::CargoPod => 58,
            BlockMedium::CabinCabinet => 59,
            BlockMedium::SuitFoundry => 60,
            BlockMedium::AlloyHull => 34,
            BlockMedium::WallDisplay => 64,
            BlockMedium::ChromaSynth => 65,
            BlockMedium::UnnHatch => 67,
            BlockMedium::BelterHatch => 68,
            BlockMedium::CommercialHatch => 69,
            BlockMedium::OriginStone => 0,
        }
    }

    pub const fn from_find(find: SurfaceFind) -> u8 {
        match find {
            SurfaceFind::EmptyHanded => 0,
            SurfaceFind::CoreDrill => 2,
            SurfaceFind::SuitRadio => 3,
            SurfaceFind::TitaniumBillet => 29,
            SurfaceFind::CarbideBore => 41,
            SurfaceFind::PlasmaCutter => 42,
            SurfaceFind::CoatGun => 43,
            SurfaceFind::PigmentCanister(coat) => match coat.canister_code() {
                Some(code) => code,
                None => 0,
            },
            SurfaceFind::MagBoots => 61,
            SurfaceFind::EvaJetpack => 62,
            SurfaceFind::GCompressionVest => 63,
            SurfaceFind::WeldTorch => 66,
            SurfaceFind::ArcCapacitor => 70,
            SurfaceFind::PlasmaManifold => 71,
            SurfaceFind::LooseBlock(m) => Self::from_medium(m),
        }
    }

    pub fn parse_token(token: &str) -> Option<u8> {
        RecipeLedger::parse_token(token)
    }

    pub const fn recipe_spec(recipe_idx: u8) -> Option<(u8, u32, [(u8, u32); 2])> {
        RecipeLedger::new(recipe_idx).spec()
    }

    pub const fn vacuum_smelt_recipe(recipe_idx: u8) -> bool {
        RecipeLedger::new(recipe_idx).vacuum_smelt()
    }
}
