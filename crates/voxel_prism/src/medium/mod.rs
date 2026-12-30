mod codes;
mod tones;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::mining_edge::MiningEdge;
use crate::{MeshTarget, Quad};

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
    CabinCabinet,
    SuitFoundry,
    AlloyHull,
    WallDisplay,
    ChromaSynth,
    UnnHatch,
    BelterHatch,
    CommercialHatch,
}

impl BlockMedium {
    /// True when this raw natural material is held directly in hand and placed mechanically in one click.
    pub const fn hand_placed(self) -> bool {
        matches!(
            self,
            Self::TurfEarth
                | Self::Sand
                | Self::QuarriedStone
                | Self::RawTimber
                | Self::CrustRock
        )
    }

    /// True when this refined timber block is framed first and fastened mechanically by the assembly driver.
    pub const fn timber_framed(self) -> bool {
        matches!(self, Self::PlanedPlanks)
    }

    /// True when this refined or structural block places an open skeleton (`Frame`) first
    /// and is finished with the standalone Expanse `WeldTorch`.
    pub const fn weld_assembled(self) -> bool {
        !self.hand_placed()
            && !self.indestructible()
            && !self.mineral_ore()
            && !self.flight_residue()
            && !matches!(self, Self::SpawnStone)
    }

    /// True when this medium is a heavy `2×2×3` shipyard machine requiring extended bolting/welding (`1.75 s`).
    pub const fn heavy_machine(self) -> bool {
        matches!(
            self,
            Self::ArcFurnace
                | Self::ChromaSynth
                | Self::SuitFoundry
                | Self::AssemblyBench
                | Self::ElectrolysisPlant
        )
    }

    /// Baseline assembly duration in seconds required by the standalone `WeldTorch` to finish a `Frame` into `Intact`.
    pub const fn weld_duration_secs(self) -> f32 {
        if self.heavy_machine() {
            1.75
        } else if self.timber_framed() {
            0.24
        } else {
            0.32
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
        matches!(self, Self::TitaniumHull | Self::AlloyHull | Self::CarbonSilicate)
    }

    /// Indicates whether this medium provides ceramic carbon-silicate thermal entry and impact shielding.
    pub const fn thermal_shielded(self) -> bool {
        self.boarding_access() || matches!(self, Self::CarbonSilicate | Self::ArmoredViewport)
    }

    /// Indicates whether this medium is a toggleable spacecraft boarding access component (any faction airlock hatch).
    pub const fn boarding_access(self) -> bool {
        matches!(
            self,
            Self::CockpitHatch | Self::UnnHatch | Self::BelterHatch | Self::CommercialHatch
        )
    }

    /// Indicates whether this medium can be actuated via a `SignalCommand` (airlock hatches or `LaserBeacon`).
    pub const fn switchable_target(self) -> bool {
        self.boarding_access() || matches!(self, Self::LaserBeacon)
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
            || self.boarding_access()
            || matches!(
                self,
                Self::CarWheel
                    | Self::PedalCluster
                    | Self::RocketCamera
                    | Self::ArmoredViewport
                    | Self::LandingLeg
                    | Self::BoardingLadder
                    | Self::CrashCouch
                    | Self::CabinLight
                    | Self::CabinPanel
                    | Self::CargoPod
                    | Self::CabinCabinet
                    | Self::SuitFoundry
                    | Self::WallDisplay
                    | Self::ChromaSynth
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

    /// Indicates whether this medium requires an upgraded `CoreDrill` bit (`CarbideBore` or `PlasmaCutter`).
    pub const fn heavy_stratum(self) -> bool {
        matches!(
            self,
            Self::CrustRock
                | Self::VitrifiedBasalt
                | Self::AlloyHull
                | Self::CarbonSilicate
                | Self::GoldOre
                | Self::TitaniumHull
        )
    }

    /// Indicates whether this medium yields to the given `MiningEdge` during excavation.
    ///
    /// Grounded Expanse 3-tier progression:
    /// - `RegolithBit` (`BarePalm`): soil, timber, `QuarriedStone`, surface `CopperOre` & `IronOre`
    /// - `CarbideBore` (`CopperPick`): deep `CrustRock`, `VitrifiedBasalt`, `AlloyHull`, `CarbonSilicate` (+ 2x speed on rock/ore)
    /// - `PlasmaCutter` (`TitaniumPick`): `GoldOre` & armored `TitaniumHull`
    pub const fn yields_to(self, edge: MiningEdge) -> bool {
        match self {
            Self::OriginStone => false,
            Self::CrustRock
            | Self::VitrifiedBasalt
            | Self::AlloyHull
            | Self::CarbonSilicate => edge.pierces_stone(),
            Self::GoldOre | Self::TitaniumHull => edge.pierces_crust(),
            _ => true,
        }
    }

    /// Sculpted primary and secondary surface tones used by procedural block meshes.
    pub const fn sculpted_tones(self) -> (Vec3, Vec3) {
        self::tones::MediumPalette::new(self).sculpted_tones()
    }

    /// Primary and secondary debris particle colors emitted when striking this block medium.
    pub const fn debris_tones(self) -> (Vec3, Vec3) {
        self::tones::MediumPalette::new(self).debris_tones()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit_box(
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
        let verdant_top = top_col.y > top_col.x * 1.15 && top_col.y > top_col.z * 1.15;
        let top_glow = if verdant_top { 0.02 } else { 0.0 };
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
