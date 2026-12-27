use glam::Vec3;
use world::{BlockMold, CardinalTurn, MiningEdge, MoldArchetype, SatchelManifest};
use super::{HeldRelic, ToolCondition};

/// Interchangeable EVA Multi-Tool barrel attachment governing which planetary hardness strata yield to excavation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolNozzle {
    RegolithNozzle,
    CarbideBore,
    PlasmaCutter,
    PigmentNozzle,
}

impl ToolNozzle {
    pub const fn code(self) -> u8 {
        match self {
            Self::RegolithNozzle => 0,
            Self::CarbideBore => 1,
            Self::PlasmaCutter => 2,
            Self::PigmentNozzle => 3,
        }
    }

    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::CarbideBore,
            2 => Self::PlasmaCutter,
            3 => Self::PigmentNozzle,
            _ => Self::RegolithNozzle,
        }
    }

    pub const fn from_mold(mold: BlockMold) -> Self {
        Self::from_code(mold.chronicle_bytes()[0])
    }

    pub const fn into_mold(self, condition: ToolCondition) -> BlockMold {
        BlockMold::new(
            MoldArchetype::from_code(self.code()),
            CardinalTurn::from_code(condition.stage()),
        )
    }

    pub const fn coating_nozzle(self) -> bool {
        matches!(self, Self::PigmentNozzle)
    }

    /// Returns a barrel attachment compatible with Construct mode (swapping out `PigmentNozzle`).
    pub const fn for_construct(self) -> Self {
        match self {
            Self::PigmentNozzle => Self::RegolithNozzle,
            other => other,
        }
    }

    pub const fn mining_edge(self) -> MiningEdge {
        match self {
            Self::RegolithNozzle | Self::PigmentNozzle => MiningEdge::BarePalm,
            Self::CarbideBore => MiningEdge::CopperPick,
            Self::PlasmaCutter => MiningEdge::TitaniumPick,
        }
    }

    pub const fn from_attachment(relic: HeldRelic) -> Option<Self> {
        match relic {
            HeldRelic::CarbideBore => Some(Self::CarbideBore),
            HeldRelic::PlasmaCutter => Some(Self::PlasmaCutter),
            HeldRelic::PigmentNozzle => Some(Self::PigmentNozzle),
            _ => None,
        }
    }

    pub fn owned_in(self, manifest: &SatchelManifest) -> bool {
        match self {
            Self::RegolithNozzle => true,
            Self::CarbideBore => manifest.count_of(HeldRelic::CarbideBore.code()) > 0,
            Self::PlasmaCutter => manifest.count_of(HeldRelic::PlasmaCutter.code()) > 0,
            Self::PigmentNozzle => manifest.count_of(HeldRelic::PigmentNozzle.code()) > 0,
        }
    }

    /// Advances to the next owned Multi-Tool barrel attachment in deterministic bayonet order.
    pub fn next_owned(self, manifest: &SatchelManifest) -> Self {
        const ORDER: [ToolNozzle; 4] = [
            ToolNozzle::RegolithNozzle,
            ToolNozzle::CarbideBore,
            ToolNozzle::PlasmaCutter,
            ToolNozzle::PigmentNozzle,
        ];
        let start = self.code() as usize;
        for step in 1..=ORDER.len() {
            let candidate = ORDER[(start + step) % ORDER.len()];
            if candidate.owned_in(manifest) {
                return candidate;
            }
        }
        Self::RegolithNozzle
    }

    pub const fn muzzle_glow(self) -> Vec3 {
        match self {
            Self::RegolithNozzle => Vec3::new(0.24, 0.88, 0.98),
            Self::CarbideBore => Vec3::new(0.98, 0.68, 0.18),
            Self::PlasmaCutter => Vec3::new(0.76, 0.44, 1.00),
            Self::PigmentNozzle => Vec3::new(0.86, 0.92, 0.98),
        }
    }

    /// Forward emitter extension beyond the Variant-D front bayonet collar (`gz + 0.146`).
    pub const fn tip_reach(self) -> f32 {
        match self {
            Self::RegolithNozzle => 0.082,
            Self::CarbideBore => 0.122,
            Self::PlasmaCutter => 0.136,
            Self::PigmentNozzle => 0.114,
        }
    }
}
