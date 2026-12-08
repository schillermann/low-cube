#[cfg(test)]
mod tests;

use std::f32::consts::PI;
use std::sync::OnceLock;
use super::{AcousticWave, SoundStage};

/// Brushless EVA vacuum-impeller turbine waveform with smooth spool-up pitch glide (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct VacuumTurbine {
    sample_rate: u32,
    base_hz: f32,
    duration_sec: f32,
}

impl VacuumTurbine {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32, base_hz: f32, duration_sec: f32) -> Self {
        Self { sample_rate, base_hz, duration_sec }
    }

    /// Secondary constructor calibrated at 48 kHz for the ROTARY-04 EVA suction impeller.
    pub const fn eva_impeller() -> Self {
        Self::new(48_000, 188.0, 0.44)
    }

    fn envelope(self, t: f32) -> f32 {
        let attack = if t < 0.028 {
            0.5 - 0.5 * (PI * (t / 0.028)).cos()
        } else {
            1.0
        };
        let tail_start = self.duration_sec - 0.11;
        let release = if t > tail_start {
            let u = ((t - tail_start) / 0.11).clamp(0.0, 1.0);
            0.5 + 0.5 * (PI * u).cos()
        } else {
            1.0
        };
        attack * release
    }
}

impl AcousticWave for VacuumTurbine {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        if !(0.0..self.duration_sec).contains(&t) {
            return 0.0;
        }
        // Analytical integral of instantaneous frequency f(t) = base_hz * (0.84 + 0.28 * (1 - exp(-6.8 * t)))
        let phase_cycles = self.base_hz * (1.12 * t + (0.28 / 6.8) * ((-6.8 * t).exp() - 1.0));
        let theta = 2.0 * PI * phase_cycles;
        let rotor = 0.52 * theta.sin()
            + 0.28 * (2.0 * theta).sin()
            + 0.13 * (3.0 * theta).sin()
            + 0.07 * (5.0 * theta).cos();
        (self.envelope(t) * rotor * 0.54).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        if SoundStage::active() {
            static TURBINE_CACHE: OnceLock<Vec<u8>> = OnceLock::new();
            let bytes = TURBINE_CACHE.get_or_init(|| self.riff_wave());
            self.play_cached_wav(bytes, "low_cube_vacuum_turbine.wav");
        } else {
            let _ = self.amplitude_at(0.04);
        }
    }
}

/// Acoustic decorator overlaying swirling vortex intake airflow whoosh atop an underlying waveform (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct AirflowVortex<W: AcousticWave> {
    origin: W,
    vortex_hz: f32,
    suction_gain: f32,
    seed: u32,
}

impl<W: AcousticWave> AirflowVortex<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, vortex_hz: f32, suction_gain: f32, seed: u32) -> Self {
        Self { origin, vortex_hz, suction_gain, seed }
    }

    fn white_air(&self, idx: u32) -> f32 {
        let h = idx.wrapping_add(self.seed).wrapping_mul(1664525).wrapping_add(1013904223);
        let w = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (((w ^ (w >> 16)) as i32) as f32) / (i32::MAX as f32)
    }
}

impl<W: AcousticWave> AcousticWave for AirflowVortex<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let base = self.origin.amplitude_at(t);
        if self.suction_gain <= 0.0 || !(0.0..0.44).contains(&t) {
            return base;
        }
        let idx = (t * (self.origin.sample_rate() as f32)) as u32;
        // Band-shaped airflow: smooth two-tap average minus delayed tap removes harsh DC & ultra-high hiss
        let n0 = self.white_air(idx);
        let n1 = self.white_air(idx.wrapping_sub(1));
        let n2 = self.white_air(idx.wrapping_sub(4));
        let shaped = 0.50 * (n0 + n1) - 0.62 * n2;
        let swirl = 0.72 + 0.28 * (2.0 * PI * self.vortex_hz * t).sin();
        let env = (t / 0.44 * PI).sin().powf(0.65);
        (base + shaped * swirl * env * self.suction_gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.04);
        self.origin.thump();
    }
}

/// Acoustic decorator overlaying futuristic ionic-containment turbine whine atop an underlying waveform (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct IonicWhine<W: AcousticWave> {
    origin: W,
    carrier_hz: f32,
    whine_gain: f32,
}

impl<W: AcousticWave> IonicWhine<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, carrier_hz: f32, whine_gain: f32) -> Self {
        Self { origin, carrier_hz, whine_gain }
    }
}

impl<W: AcousticWave> AcousticWave for IonicWhine<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let base = self.origin.amplitude_at(t);
        if self.whine_gain <= 0.0 || !(0.0..0.44).contains(&t) {
            return base;
        }
        // Rising ionic carrier with gentle 19 Hz magnetic flutter
        let sweep = self.carrier_hz * (t + 0.36 * t * t);
        let flutter = 0.14 * (2.0 * PI * 19.0 * t).sin();
        let phase = 2.0 * PI * sweep + flutter;
        let harmonic = 0.68 * phase.sin() + 0.32 * (1.5 * phase).sin();
        let env = (t / 0.44 * PI).sin() * (1.0 - 0.35 * t);
        (base + harmonic * env * self.whine_gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.04);
        self.origin.thump();
    }
}

/// Acoustic decorator overlaying an upward pneumatic intake "vwoop" when a block cleaves into the nozzle (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct SuctionGulp<W: AcousticWave> {
    origin: W,
    onset_sec: f32,
    sweep_hz: f32,
    gulp_gain: f32,
}

impl<W: AcousticWave> SuctionGulp<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, onset_sec: f32, sweep_hz: f32, gulp_gain: f32) -> Self {
        Self { origin, onset_sec, sweep_hz, gulp_gain }
    }
}

impl<W: AcousticWave> AcousticWave for SuctionGulp<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let base = self.origin.amplitude_at(t);
        let span = 0.17;
        if self.gulp_gain <= 0.0 || !(self.onset_sec..self.onset_sec + span).contains(&t) {
            return base;
        }
        let u = (t - self.onset_sec) / span;
        // Rapid upward pneumatic intake sweep (320 Hz -> 320 + sweep_hz)
        let phase = 2.0 * PI * (320.0 * (t - self.onset_sec) + 0.5 * self.sweep_hz * span * u * u);
        let env = (u * PI).sin().powf(0.85) * (-2.6 * u).exp();
        let chime = 0.74 * phase.sin() + 0.26 * (2.0 * phase).sin();
        (base + chime * env * self.gulp_gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.08);
        self.origin.thump();
    }
}
