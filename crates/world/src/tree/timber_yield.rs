use crate::{BlockMedium, SurfaceCoat};

/// Discrete varieties of forestry yields and ecological harvests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimberYield {
    OakTimber,
    AlpineHardwood,
    TropicalHardwood,
    SucculentFiber,
    SteppeDrywood,
    VolcanicBasaltwood,
    Sapling,
    PineCone,
    JungleFruit,
    SucculentFluid,
    Twig,
    Resin,
}

/// Gathered or cast Space-Age item resting loose upon the planetary floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceFind {
    EmptyHanded,
    CoreDrill,
    SuitRadio,
    TitaniumBillet,
    CarbideBore,
    PlasmaCutter,
    CoatGun,
    PigmentCanister(SurfaceCoat),
    MagBoots,
    EvaJetpack,
    GCompressionVest,
    WeldTorch,
    ArcCapacitor,
    PlasmaManifold,
    LooseBlock(BlockMedium),
}

impl SurfaceFind {
    /// Indicates whether a tangible ground resource was gathered or cast.
    pub const fn gathered(self) -> bool {
        !matches!(self, Self::EmptyHanded)
    }

    /// Compact 1-byte wire identifier for world chronicles.
    pub const fn code(self) -> u8 {
        match self {
            Self::EmptyHanded => 0,
            Self::CoreDrill => 1,
            Self::SuitRadio => 2,
            Self::TitaniumBillet => 3,
            Self::CarbideBore => 4,
            Self::PlasmaCutter => 5,
            Self::CoatGun => 6,
            Self::PigmentCanister(coat) if coat.painted() => 6 + coat.code(),
            Self::PigmentCanister(_) => 0,
            Self::LooseBlock(medium) => 16 + medium.code(),
            Self::MagBoots => 64,
            Self::EvaJetpack => 65,
            Self::GCompressionVest => 66,
            Self::WeldTorch => 67,
            Self::ArcCapacitor => 68,
            Self::PlasmaManifold => 69,
        }
    }

    /// Reconstructs a `SurfaceFind` from its compact 1-byte chronicle identifier.
    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::CoreDrill,
            2 => Self::SuitRadio,
            3 => Self::TitaniumBillet,
            4 => Self::CarbideBore,
            5 => Self::PlasmaCutter,
            6 => Self::CoatGun,
            7..=14 => Self::PigmentCanister(SurfaceCoat::from_code(code - 6)),
            16..=63 => Self::LooseBlock(BlockMedium::from_code(code - 16)),
            64 => Self::MagBoots,
            65 => Self::EvaJetpack,
            66 => Self::GCompressionVest,
            67 => Self::WeldTorch,
            68 => Self::ArcCapacitor,
            69 => Self::PlasmaManifold,
            _ => Self::EmptyHanded,
        }
    }
}

/// Outcome of cleaving standing woodland timber with an EVA rig tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleaveOutcome {
    Missed,
    Notched,
    Felled,
}

impl CleaveOutcome {
    pub const fn struck(self) -> bool {
        !matches!(self, Self::Missed)
    }

    pub const fn felled(self) -> bool {
        matches!(self, Self::Felled)
    }
}
