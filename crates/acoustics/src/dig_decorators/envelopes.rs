use super::super::vacuum_suction::{AirflowVortex, IntakeClunk, StratumGrain, StratumTimbre, VacuumTurbine};
use super::super::{AcousticWave, PalmScrape};
use super::{BrightenedWave, InflectedWave};

/// Domain envelope concealing the brightened bare-hand soil scrape stack (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct PalmBed {
    origin: BrightenedWave<InflectedWave<PalmScrape>>,
}

impl PalmBed {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: BrightenedWave<InflectedWave<PalmScrape>>) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling the crisp brightened bare-hand stroke for `cadence`.
    pub(super) const fn stroke(cadence: usize) -> Self {
        let raised = InflectedWave::new(PalmScrape::stroke(cadence), 1.58, 1.0);
        Self::new(BrightenedWave::new(raised, 0.86, 2.85))
    }
}

impl AcousticWave for PalmBed {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        self.origin.amplitude_at(t)
    }

    fn thump(&self) {
        self.origin.thump();
    }
}

/// Domain envelope concealing the EVA vacuum airflow and stratum grain stack (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct SuctionBed {
    origin: StratumGrain<AirflowVortex<VacuumTurbine>>,
}

impl SuctionBed {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: StratumGrain<AirflowVortex<VacuumTurbine>>) -> Self {
        Self { origin }
    }

    /// Secondary constructor layering material grain atop the EVA vacuum turbine airflow.
    pub(super) const fn beam(timbre: StratumTimbre, cadence: u32) -> Self {
        let vortex = AirflowVortex::new(VacuumTurbine::eva_impeller(), 7.5, 0.24, timbre.noise_seed());
        Self::new(StratumGrain::new(vortex, timbre, 0.62, cadence))
    }

    /// Secondary constructor layering cleave-stage grain atop the pneumatic intake airflow.
    const fn cleave(timbre: StratumTimbre, cadence: u32) -> Self {
        let vortex = AirflowVortex::new(VacuumTurbine::eva_impeller(), 8.0, 0.26, timbre.noise_seed() + 97);
        Self::new(StratumGrain::new(vortex, timbre, 0.66, cadence))
    }
}

impl AcousticWave for SuctionBed {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        self.origin.amplitude_at(t)
    }

    fn thump(&self) {
        self.origin.thump();
    }
}

/// Domain envelope concealing the pneumatic chute intake clunk atop `SuctionBed` (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct SuctionChute {
    origin: IntakeClunk<SuctionBed>,
}

impl SuctionChute {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: IntakeClunk<SuctionBed>) -> Self {
        Self { origin }
    }

    /// Secondary constructor adding a muted downward pneumatic chute clunk when a block cleaves.
    pub(super) const fn gulp(timbre: StratumTimbre, cadence: u32) -> Self {
        let grain = SuctionBed::cleave(timbre, cadence);
        Self::new(IntakeClunk::new(grain, 0.03, timbre.clunk_hz(), timbre.clunk_gain()))
    }
}

impl AcousticWave for SuctionChute {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        self.origin.amplitude_at(t)
    }

    fn thump(&self) {
        self.origin.thump();
    }
}
