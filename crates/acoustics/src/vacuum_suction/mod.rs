mod stratum_grain;
#[cfg(test)]
mod tests;

use std::f32::consts::PI;
use std::sync::OnceLock;
pub use self::stratum_grain::{StratumGrain, StratumTimbre};
use super::{AcousticWave, SoundStage};

/// Subtle low-end brushless EVA vacuum-impeller undertone (`3` fields).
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

    /// Secondary constructor calibrated at 48 kHz for a muted, warm EVA suction motor undertone.
    pub const fn eva_impeller() -> Self {
        Self::new(48_000, 112.0, 0.30)
    }

    fn envelope(self, t: f32) -> f32 {
        let attack = if t < 0.020 {
            0.5 - 0.5 * (PI * (t / 0.020)).cos()
        } else {
            1.0
        };
        let tail_start = self.duration_sec - 0.095;
        let release = if t > tail_start {
            let u = ((t - tail_start) / 0.095).clamp(0.0, 1.0);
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
        // Analytical integral of gentle spool-up f(t) = base_hz * (0.92 + 0.12 * (1 - exp(-8.5 * t)))
        let phase_cycles = self.base_hz * (1.04 * t + (0.12 / 8.5) * ((-8.5 * t).exp() - 1.0));
        let theta = 2.0 * PI * phase_cycles;
        let rotor = 0.72 * theta.sin() + 0.22 * (2.0 * theta).sin() + 0.06 * (3.0 * theta).cos();
        (self.envelope(t) * rotor * 0.17).clamp(-1.0, 1.0)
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

/// Acoustic decorator overlaying warm, low-pass filtered vacuum-hose airflow hush atop an underlying waveform (`4` fields).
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
        if self.suction_gain <= 0.0 || !(0.0..0.30).contains(&t) {
            return base;
        }
        let idx = (t * (self.origin.sample_rate() as f32)) as u32;
        // 6-tap warm low-pass hose airflow minus delayed tap removes both harsh hiss and DC rumble
        let smooth = 0.22 * self.white_air(idx)
            + 0.24 * self.white_air(idx.wrapping_sub(1))
            + 0.22 * self.white_air(idx.wrapping_sub(2))
            + 0.16 * self.white_air(idx.wrapping_sub(3))
            + 0.10 * self.white_air(idx.wrapping_sub(4))
            + 0.06 * self.white_air(idx.wrapping_sub(5));
        let shaped = smooth - 0.38 * self.white_air(idx.wrapping_sub(11));
        let breath = 0.86 + 0.14 * (2.0 * PI * self.vortex_hz * t).sin();
        let env = (t / 0.30 * PI).sin().powf(0.65);
        (base + shaped * breath * env * self.suction_gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.04);
        self.origin.thump();
    }
}

/// Acoustic decorator overlaying a muted downward pneumatic chute thump when a cleaved block enters the nozzle (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct IntakeClunk<W: AcousticWave> {
    origin: W,
    onset_sec: f32,
    drop_hz: f32,
    clunk_gain: f32,
}

impl<W: AcousticWave> IntakeClunk<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, onset_sec: f32, drop_hz: f32, clunk_gain: f32) -> Self {
        Self { origin, onset_sec, drop_hz, clunk_gain }
    }
}

impl<W: AcousticWave> AcousticWave for IntakeClunk<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let base = self.origin.amplitude_at(t);
        let span = 0.11;
        if self.clunk_gain <= 0.0 || !(self.onset_sec..self.onset_sec + span).contains(&t) {
            return base;
        }
        let local_t = t - self.onset_sec;
        let u = local_t / span;
        // Analytical integral of downward pneumatic drop f(u) = drop_hz * (1.0 - 0.46 * u)
        let phase = 2.0 * PI * self.drop_hz * (local_t - 0.23 * span * u * u);
        let env = (u * PI).sin().powf(0.45) * (-4.8 * u).exp();
        let thump = 0.78 * phase.sin() + 0.22 * (0.5 * phase).sin();
        (base + thump * env * self.clunk_gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.06);
        self.origin.thump();
    }
}
