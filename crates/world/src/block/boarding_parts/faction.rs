use glam::Vec3;
use super::super::timber_grain::BlockMedium;
use super::MCRN_ORANGE;

const UNN_COBALT: Vec3 = Vec3::new(0.16, 0.36, 0.62);
const BELTER_GOLD: Vec3 = Vec3::new(0.84, 0.62, 0.14);
const COMMERCIAL_SLATE: Vec3 = Vec3::new(0.46, 0.52, 0.58);

/// Expanse faction architectural style for a `CockpitHatch` / airlock door.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HatchFaction {
    Mcrn,
    Unn,
    Belter,
    Commercial,
}

impl HatchFaction {
    pub const fn from_medium(medium: BlockMedium) -> Self {
        match medium {
            BlockMedium::UnnHatch => Self::Unn,
            BlockMedium::BelterHatch => Self::Belter,
            BlockMedium::CommercialHatch => Self::Commercial,
            _ => Self::Mcrn,
        }
    }

    pub const fn accent_tone(self) -> Vec3 {
        match self {
            Self::Mcrn => MCRN_ORANGE,
            Self::Unn => UNN_COBALT,
            Self::Belter => BELTER_GOLD,
            Self::Commercial => COMMERCIAL_SLATE,
        }
    }
}
