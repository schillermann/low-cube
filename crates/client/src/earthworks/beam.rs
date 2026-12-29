use acoustics::{AcousticWave, CadencedWave, StratumTimbre};
use world::BlockMedium;
use crate::attire::{DrillBit, HeldRelic};

const EVA_SOFT_TICKS: u32 = 144;

/// Outcome of advancing a continuous EVA Multi-Tool excavation beam by one simulation tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeamAdvance {
    Blocked,
    Warming {
        ticks: u32,
        stage: u8,
        stage_crossed: bool,
    },
    Cleaved,
}

/// Narrow polymorphic contract for tick-driven EVA Multi-Tool excavation composed via decorators.
pub trait ExcavationBeam {
    fn required_ticks(&self, medium: BlockMedium) -> u32;
    fn advance_tick(&self, active: HeldRelic, medium: BlockMedium, elapsed_ticks: u32) -> BeamAdvance;
}

/// Core continuous EVA Multi-Tool emitter beam advancing one tick at a time (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct CoreDrillBeam {
    soft_ticks: u32,
}

impl CoreDrillBeam {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(soft_ticks: u32) -> Self {
        Self { soft_ticks }
    }

    /// Secondary constructor for the nominal 120 Hz EVA Multi-Tool emitter (`144` ticks = `1.20 s` on soft soil).
    pub const fn eva_emitter() -> Self {
        Self::new(EVA_SOFT_TICKS)
    }

    const fn crack_stage(self, elapsed_ticks: u32) -> u8 {
        let req = if self.soft_ticks == 0 { 1 } else { self.soft_ticks };
        if elapsed_ticks == 0 {
            return 0;
        }
        let stage = (elapsed_ticks.saturating_sub(1) * 3) / req + 1;
        if stage > 3 { 3 } else { stage as u8 }
    }
}

impl ExcavationBeam for CoreDrillBeam {
    fn required_ticks(&self, _medium: BlockMedium) -> u32 {
        self.soft_ticks
    }

    fn advance_tick(&self, _active: HeldRelic, _medium: BlockMedium, elapsed_ticks: u32) -> BeamAdvance {
        let req = if self.soft_ticks == 0 { 1 } else { self.soft_ticks };
        let next = elapsed_ticks.saturating_add(1);
        if next >= req {
            BeamAdvance::Cleaved
        } else {
            let prev_stage = self.crack_stage(elapsed_ticks);
            let stage = self.crack_stage(next);
            BeamAdvance::Warming {
                ticks: next,
                stage,
                stage_crossed: stage > prev_stage,
            }
        }
    }
}

/// `ExcavationBeam` decorator scaling required ticks by planetary stratum hardness (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct StratumHardnessBeam<B> {
    origin: B,
}

impl<B> StratumHardnessBeam<B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: B) -> Self {
        Self { origin }
    }
}

impl<B: ExcavationBeam> ExcavationBeam for StratumHardnessBeam<B> {
    fn required_ticks(&self, medium: BlockMedium) -> u32 {
        let soft = self.origin.required_ticks(medium);
        match medium {
            BlockMedium::CrustRock
            | BlockMedium::GoldOre
            | BlockMedium::VitrifiedBasalt
            | BlockMedium::TitaniumHull => soft.saturating_mul(2),
            BlockMedium::QuarriedStone
            | BlockMedium::CopperOre
            | BlockMedium::IronOre
            | BlockMedium::AlloyHull
            | BlockMedium::CarbonSilicate => soft.saturating_mul(3) / 2,
            _ => soft,
        }
    }

    fn advance_tick(&self, active: HeldRelic, medium: BlockMedium, elapsed_ticks: u32) -> BeamAdvance {
        CoreDrillBeam::new(self.required_ticks(medium)).advance_tick(active, medium, elapsed_ticks)
    }
}

/// `ExcavationBeam` decorator enforcing exclusive EVA Multi-Tool excavation and rejecting bare hands (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct ToolGatedBeam<B> {
    origin: B,
}

impl<B> ToolGatedBeam<B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: B) -> Self {
        Self { origin }
    }
}

impl<B: ExcavationBeam> ExcavationBeam for ToolGatedBeam<B> {
    fn required_ticks(&self, medium: BlockMedium) -> u32 {
        self.origin.required_ticks(medium)
    }

    fn advance_tick(&self, active: HeldRelic, medium: BlockMedium, elapsed_ticks: u32) -> BeamAdvance {
        if !active.rig_tool() {
            return BeamAdvance::Blocked;
        }
        self.origin.advance_tick(active, medium, elapsed_ticks)
    }
}

/// `ExcavationBeam` decorator gating planetary strata against the mounted `CoreDrill` bit (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct NozzleGatedBeam<B> {
    origin: B,
    bit: DrillBit,
}

impl<B> NozzleGatedBeam<B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: B, bit: DrillBit) -> Self {
        Self { origin, bit }
    }
}

impl<B: ExcavationBeam> ExcavationBeam for NozzleGatedBeam<B> {
    fn required_ticks(&self, medium: BlockMedium) -> u32 {
        let base = self.origin.required_ticks(medium);
        match (self.bit, medium) {
            (
                DrillBit::CarbideBore | DrillBit::PlasmaCutter,
                BlockMedium::QuarriedStone | BlockMedium::CopperOre | BlockMedium::IronOre,
            ) => base / 2,
            (DrillBit::PlasmaCutter, BlockMedium::CrustRock | BlockMedium::VitrifiedBasalt) => {
                base.saturating_mul(3) / 4
            }
            _ => base,
        }
    }

    fn advance_tick(&self, active: HeldRelic, medium: BlockMedium, elapsed_ticks: u32) -> BeamAdvance {
        if !medium.yields_to(self.bit.mining_edge()) {
            return BeamAdvance::Blocked;
        }
        CoreDrillBeam::new(self.required_ticks(medium)).advance_tick(active, medium, elapsed_ticks)
    }
}

/// Acoustic material classification mapping a world `BlockMedium` to its EVA vacuum timbre (`1` field).
#[derive(Clone, Copy, Debug)]
struct MediumTimbre {
    medium: BlockMedium,
}

impl MediumTimbre {
    const fn new(medium: BlockMedium) -> Self {
        Self { medium }
    }

    const fn stratum(self) -> StratumTimbre {
        match self.medium {
            BlockMedium::TurfEarth | BlockMedium::Sand => StratumTimbre::Loam,
            BlockMedium::CrustRock
            | BlockMedium::QuarriedStone
            | BlockMedium::VitrifiedBasalt
            | BlockMedium::CarbonSilicate
            | BlockMedium::SpawnStone
            | BlockMedium::OriginStone => StratumTimbre::Stone,
            BlockMedium::RawTimber | BlockMedium::PlanedPlanks => StratumTimbre::Timber,
            _ => StratumTimbre::Alloy,
        }
    }
}

/// `ExcavationBeam` decorator emitting cadenced EVA Multi-Tool acoustic pulses on stage transitions (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct ResonantBeam<B> {
    origin: B,
    cadence: u32,
}

impl<B> ResonantBeam<B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: B, cadence: u32) -> Self {
        Self { origin, cadence }
    }
}

impl<B: ExcavationBeam> ExcavationBeam for ResonantBeam<B> {
    fn required_ticks(&self, medium: BlockMedium) -> u32 {
        self.origin.required_ticks(medium)
    }

    fn advance_tick(&self, active: HeldRelic, medium: BlockMedium, elapsed_ticks: u32) -> BeamAdvance {
        let outcome = self.origin.advance_tick(active, medium, elapsed_ticks);
        let timbre = MediumTimbre::new(medium).stratum();
        match outcome {
            BeamAdvance::Warming { stage_crossed: true, .. } => {
                CadencedWave::suction_beam_for(timbre, self.cadence).thump();
            }
            BeamAdvance::Cleaved => {
                CadencedWave::suction_gulp_for(timbre, self.cadence).thump();
            }
            _ => {}
        }
        outcome
    }
}
