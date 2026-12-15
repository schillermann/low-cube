mod cubes;
mod medium_shape;
mod mining_edge;
mod tones;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};

pub use self::medium_shape::MediumShape;
pub use self::mining_edge::MiningEdge;

/// Material medium governing the sculpted 3D surface of a molded block in hand and world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockMedium {
    TurfEarth,
    CrustRock,
    QuarriedStone,
    RawTimber,
    PlanedPlanks,
    Sand,
    CantileverRig,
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
    CarbonSilicate,
    VitrifiedBasalt,
    BlackBoxPod,
    LaserBeacon,
    OriginStone,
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
    ArmoredViewport,
    LandingLeg,
    CockpitHatch,
    BoardingLadder,
    CabinLight,
    CabinPanel,
    CargoPod,
}

impl BlockMedium {
    /// Compact 1-byte material identifier for world chronicles and multiplayer disclosures.
    pub const fn code(self) -> u8 {
        match self {
            Self::TurfEarth => 0,
            Self::CrustRock => 1,
            Self::QuarriedStone => 2,
            Self::RawTimber => 3,
            Self::PlanedPlanks => 4,
            Self::Sand => 5,
            Self::CantileverRig => 6,
            Self::SteeringWheel => 7,
            Self::AircraftEngine => 8,
            Self::FlightConsole => 9,
            Self::CrashCouch => 10,
            Self::CarWheel => 11,
            Self::FieldCamera => 12,
            Self::PedalCluster => 13,
            Self::CopperOre => 14,
            Self::IronOre => 15,
            Self::GoldOre => 16,
            Self::RocketNozzle => 17,
            Self::RocketCamera => 18,
            Self::VehicleBlueprint => 19,
            Self::FusionTorch => 20,
            Self::SpawnStone => 21,
            Self::TitaniumHull => 22,
            Self::CarbonSilicate => 23,
            Self::VitrifiedBasalt => 24,
            Self::BlackBoxPod => 25,
            Self::LaserBeacon => 26,
            Self::OriginStone => 27,
            Self::ArcFurnace => 28,
            Self::AssemblyBench => 29,
            Self::ElectrolysisPlant => 30,
            Self::AirlockChamber => 31,
            Self::PhosphorConsole => 33,
            Self::DockingRing => 34,
            Self::CrewBerth => 35,
            Self::PropulsionBell => 36,
            Self::PropellantTank => 37,
            Self::ThermalFin => 38,
            Self::ArmoredViewport => 39,
            Self::LandingLeg => 40,
            Self::CockpitHatch => 41,
            Self::BoardingLadder => 42,
            Self::CabinLight => 43,
            Self::CabinPanel => 44,
            Self::CargoPod => 45,
        }
    }

    /// Reconstructs a `BlockMedium` from its compact 1-byte chronicle identifier.
    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::CrustRock,
            2 => Self::QuarriedStone,
            3 => Self::RawTimber,
            4 => Self::PlanedPlanks,
            5 => Self::Sand,
            6 => Self::CantileverRig,
            7 => Self::SteeringWheel,
            8 => Self::AircraftEngine,
            9 => Self::FlightConsole,
            10 => Self::CrashCouch,
            11 => Self::CarWheel,
            12 => Self::FieldCamera,
            13 => Self::PedalCluster,
            14 => Self::CopperOre,
            15 => Self::IronOre,
            16 => Self::GoldOre,
            17 => Self::RocketNozzle,
            18 => Self::RocketCamera,
            19 => Self::VehicleBlueprint,
            20 => Self::FusionTorch,
            21 => Self::SpawnStone,
            22 => Self::TitaniumHull,
            23 => Self::CarbonSilicate,
            24 => Self::VitrifiedBasalt,
            25 => Self::BlackBoxPod,
            26 => Self::LaserBeacon,
            27 => Self::OriginStone,
            28 => Self::ArcFurnace,
            29 => Self::AssemblyBench,
            30 => Self::ElectrolysisPlant,
            31 => Self::AirlockChamber,
            33 => Self::PhosphorConsole,
            34 => Self::DockingRing,
            35 => Self::CrewBerth,
            36 => Self::PropulsionBell,
            37 => Self::PropellantTank,
            38 => Self::ThermalFin,
            39 => Self::ArmoredViewport,
            40 => Self::LandingLeg,
            41 => Self::CockpitHatch,
            42 => Self::BoardingLadder,
            43 => Self::CabinLight,
            44 => Self::CabinPanel,
            45 => Self::CargoPod,
            _ => Self::TurfEarth,
        }
    }

    /// Indicates whether placement and removal of this block medium are restricted to the server admin.
    pub const fn admin_restricted(self) -> bool {
        matches!(self, Self::SpawnStone | Self::OriginStone)
    }

    /// Indicates whether this medium is a permanent, unmineable world sanctuary landmark.
    pub const fn indestructible(self) -> bool {
        matches!(self, Self::OriginStone)
    }

    /// Indicates whether this medium is an Expanse-grade aerospace hull alloy or composite armor plate.
    pub const fn aerospace_hull(self) -> bool {
        matches!(self, Self::TitaniumHull | Self::CarbonSilicate)
    }

    /// Indicates whether this medium provides ceramic carbon-silicate thermal entry and impact shielding.
    pub const fn thermal_shielded(self) -> bool {
        matches!(self, Self::CarbonSilicate | Self::ArmoredViewport | Self::CockpitHatch)
    }

    /// Indicates whether this medium is a toggleable spacecraft boarding access component (cockpit hatch).
    pub const fn boarding_access(self) -> bool {
        matches!(self, Self::CockpitHatch)
    }

    /// Indicates whether this medium can be actuated via a `SignalCommand` (`CockpitHatch` or `LaserBeacon`).
    pub const fn switchable_target(self) -> bool {
        matches!(self, Self::LaserBeacon | Self::CockpitHatch)
    }

    /// Indicates whether this medium is a stratified subterranean mineral ore deposit.
    pub const fn mineral_ore(self) -> bool {
        matches!(self, Self::CopperOre | Self::IronOre | Self::GoldOre)
    }

    /// Indicates whether this block medium settles downward under planetary gravity when unsupported below.
    pub const fn settles_under_gravity(self) -> bool {
        matches!(self, Self::Sand)
    }

    /// Indicates whether this block medium is a vehicle engine or steering control.
    pub const fn vehicle_engine(self) -> bool {
        matches!(
            self,
            Self::SteeringWheel | Self::AircraftEngine | Self::FlightConsole | Self::RocketNozzle | Self::FusionTorch
        )
    }

    /// Indicates whether this block medium is a sculpted mechanical vehicle component.
    pub const fn mechanical_part(self) -> bool {
        self.vehicle_engine()
            || matches!(
                self,
                Self::CarWheel
                    | Self::PedalCluster
                    | Self::RocketCamera
                    | Self::ArmoredViewport
                    | Self::LandingLeg
                    | Self::CockpitHatch
                    | Self::BoardingLadder
                    | Self::CrashCouch
                    | Self::CabinLight
                    | Self::CabinPanel
                    | Self::CargoPod
            )
    }

    /// Indicates whether this medium is a portable item picked up in a single click without excavation stages.
    pub const fn instant_pickup(self) -> bool {
        matches!(
            self,
            Self::FieldCamera | Self::BlackBoxPod | Self::LaserBeacon
        )
    }

    /// Indicates whether this medium is physical spacecraft residue (plasma-fused basalt or crash black-box pod).
    pub const fn flight_residue(self) -> bool {
        matches!(self, Self::VitrifiedBasalt | Self::BlackBoxPod)
    }

    /// Indicates whether this medium is a mineral ore deposit (copper, iron, or gold).
    pub const fn ore(self) -> bool {
        matches!(self, Self::CopperOre | Self::IronOre | Self::GoldOre)
    }

    /// Indicates whether this medium yields to the given `MiningEdge` during excavation.
    pub const fn yields_to(self, edge: MiningEdge) -> bool {
        match self {
            Self::OriginStone => false,
            Self::QuarriedStone
            | Self::CopperOre
            | Self::IronOre
            | Self::CarbonSilicate => edge.pierces_stone(),
            Self::CrustRock
            | Self::GoldOre
            | Self::VitrifiedBasalt
            | Self::TitaniumHull => edge.pierces_crust(),
            _ => true,
        }
    }

    pub(super) const fn sculpted_tones(self) -> (Vec3, Vec3) {
        self::tones::MediumPalette::new(self).sculpted_tones()
    }

    /// Primary and secondary debris particle colors emitted when striking this block medium.
    pub const fn debris_tones(self) -> (Vec3, Vec3) {
        self::tones::MediumPalette::new(self).debris_tones()
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit_box(
        u0: f32, u1: f32, v0: f32, v1: f32, h0: f32, h1: f32,
        frame: &SurfaceFrame, wall_col: Vec3, top_col: Vec3, bottom_cap: bool, target: &mut dyn MeshTarget,
    ) {
        let (n, t, b) = (frame.normal(), frame.tangent(), frame.bitangent());
        let [b0, b1, b2, b3] = [
            frame.point_at(u0, v0, h0), frame.point_at(u1, v0, h0),
            frame.point_at(u1, v1, h0), frame.point_at(u0, v1, h0),
        ];
        let [p0, p1, p2, p3] = [
            frame.point_at(u0, v0, h1), frame.point_at(u1, v0, h1),
            frame.point_at(u1, v1, h1), frame.point_at(u0, v1, h1),
        ];
        let top_glow = if crate::MeadowCrown::new(frame.normal(), 0).verdant(top_col) { 0.02 } else { 0.0 };
        target.push_quad(Quad::glowing(p0, p1, p2, p3, n, top_col, top_glow));
        if bottom_cap {
            target.push_quad(Quad::new(b0, b3, b2, b1, -n, wall_col));
        }
        target.push_quad(Quad::new(b0, b1, p1, p0, -b, wall_col));
        target.push_quad(Quad::new(p3, p2, b2, b3, b, wall_col));
        target.push_quad(Quad::new(b3, b0, p0, p3, -t, wall_col));
        target.push_quad(Quad::new(b1, b2, p2, p1, t, wall_col));
    }
}
