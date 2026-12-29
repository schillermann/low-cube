use glam::Vec3;
use world::{BlockMold, CardinalTurn, MiningEdge, MoldArchetype, SatchelManifest};
use super::{HeldRelic, ToolCondition};

/// Interchangeable industrial `CoreDrill` bit governing which planetary hardness strata yield to excavation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrillBit {
    RegolithBit,
    CarbideBore,
    PlasmaCutter,
}

impl DrillBit {
    pub const fn code(self) -> u8 {
        match self {
            Self::RegolithBit => 0,
            Self::CarbideBore => 1,
            Self::PlasmaCutter => 2,
        }
    }

    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::CarbideBore,
            2 => Self::PlasmaCutter,
            _ => Self::RegolithBit,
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

    pub const fn mining_edge(self) -> MiningEdge {
        match self {
            Self::RegolithBit => MiningEdge::BarePalm,
            Self::CarbideBore => MiningEdge::CopperPick,
            Self::PlasmaCutter => MiningEdge::TitaniumPick,
        }
    }

    pub const fn from_attachment(relic: HeldRelic) -> Option<Self> {
        match relic {
            HeldRelic::CarbideBore => Some(Self::CarbideBore),
            HeldRelic::PlasmaCutter => Some(Self::PlasmaCutter),
            _ => None,
        }
    }

    pub fn owned_in(self, manifest: &SatchelManifest) -> bool {
        match self {
            Self::RegolithBit => true,
            Self::CarbideBore => manifest.count_of(HeldRelic::CarbideBore.code()) > 0,
            Self::PlasmaCutter => manifest.count_of(HeldRelic::PlasmaCutter.code()) > 0,
        }
    }

    /// Advances to the next owned `CoreDrill` bit attachment in deterministic chuck order.
    pub fn next_owned(self, manifest: &SatchelManifest) -> Self {
        const ORDER: [DrillBit; 3] = [
            DrillBit::RegolithBit,
            DrillBit::CarbideBore,
            DrillBit::PlasmaCutter,
        ];
        let start = self.code() as usize;
        for step in 1..=ORDER.len() {
            let candidate = ORDER[(start + step) % ORDER.len()];
            if candidate.owned_in(manifest) {
                return candidate;
            }
        }
        Self::RegolithBit
    }

    pub const fn muzzle_glow(self) -> Vec3 {
        match self {
            Self::RegolithBit => Vec3::new(0.84, 0.72, 0.42),
            Self::CarbideBore => Vec3::new(0.98, 0.68, 0.18),
            Self::PlasmaCutter => Vec3::new(0.96, 0.46, 0.22),
        }
    }

    /// Forward bit reach beyond the `CoreDrill` front chuck collar (`gz + 0.146`).
    pub const fn tip_reach(self) -> f32 {
        match self {
            Self::RegolithBit => 0.082,
            Self::CarbideBore => 0.122,
            Self::PlasmaCutter => 0.136,
        }
    }
}
