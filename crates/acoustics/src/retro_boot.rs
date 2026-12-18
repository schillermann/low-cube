use std::f32::consts::PI;
use std::sync::OnceLock;
use super::{AcousticWave, SoundStage};

const STARTUP_SECONDS: f32 = 1.85;
const SHUTDOWN_SECONDS: f32 = 0.95;

/// Polymorphic retro-PC rocket engine power transition cadence (`Startup` or `Shutdown`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootCadence {
    Startup,
    Shutdown,
}

impl BootCadence {
    const fn duration_seconds(self) -> f32 {
        match self {
            Self::Startup => STARTUP_SECONDS,
            Self::Shutdown => SHUTDOWN_SECONDS,
        }
    }

    const fn cache_name(self) -> &'static str {
        match self {
            Self::Startup => "low_cube_retro_pc_boot_v1.wav",
            Self::Shutdown => "low_cube_retro_pc_shutdown_v1.wav",
        }
    }
}

/// Synthesized 1980s/90s retro-PC power-on (rocker clack, fan/HDD spinup, floppy seek, BIOS POST beep)
/// and power-down acoustic waveform (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct RetroPcBoot {
    sample_rate: u32,
    cadence: BootCadence,
}

impl RetroPcBoot {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32, cadence: BootCadence) -> Self {
        Self { sample_rate, cadence }
    }

    /// Secondary constructor synthesizing the full retro-PC startup sequence at 24 kHz mono.
    pub const fn startup() -> Self {
        Self::new(24_000, BootCadence::Startup)
    }

    /// Secondary constructor synthesizing the retro-PC power-down spin-down at 24 kHz mono.
    pub const fn shutdown() -> Self {
        Self::new(24_000, BootCadence::Shutdown)
    }

    fn white_noise(&self, t: f32) -> f32 {
        let idx = ((t.max(0.0) * (self.sample_rate as f32)) as u32).wrapping_add(17);
        let h = idx.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        let w = ((h >> ((h >> 28).wrapping_add(4))) ^ h).wrapping_mul(277_803_737);
        (((w ^ (w >> 16)) as i32) as f32) / (i32::MAX as f32)
    }

    fn pc_speaker_tone(&self, t: f32, start: f32, end: f32, freq_hz: f32, gain: f32) -> f32 {
        let _ = self.sample_rate;
        if t < start || t >= end {
            return 0.0;
        }
        let dt = t - start;
        let dur = end - start;
        let edge = 0.004;
        let env = (dt / edge).min(1.0) * ((dur - dt) / edge).min(1.0);
        let p = 2.0 * PI * freq_hz * dt;
        let square = 0.72 * p.sin() + 0.22 * (3.0 * p).sin() + 0.09 * (5.0 * p).sin();
        gain * env * square
    }

    fn relay_click(&self, t: f32, at: f32, gain: f32) -> f32 {
        let dt = t - at;
        if !(0.0..0.022).contains(&dt) {
            return 0.0;
        }
        let n = self.white_noise(t);
        let prev = self.white_noise((t - 1.0 / (self.sample_rate as f32)).max(0.0));
        let snap = (-210.0 * dt).exp() * (n - 0.55 * prev) * 0.75;
        let body = (-135.0 * dt).exp() * (2.0 * PI * (240.0 * dt + 9.0 * (1.0 - (-120.0 * dt).exp()))).cos() * 0.55;
        gain * (snap + body)
    }

    fn floppy_seek_burst(&self, t: f32, start: f32, end: f32, step_hz: f32) -> f32 {
        if t < start || t >= end {
            return 0.0;
        }
        let dt = t - start;
        let dur = end - start;
        let env = (dt / 0.008).min(1.0) * ((dur - dt) / 0.012).min(1.0);
        let p = 2.0 * PI * step_hz * dt;
        let buzz = 0.55 * p.sin() + 0.30 * (2.0 * p).sin() + 0.15 * (3.0 * p).sin();
        let grit = self.white_noise(t) * 0.14;
        0.22 * env * (buzz + grit)
    }

    fn startup_sample(&self, t: f32) -> f32 {
        if !(0.0..STARTUP_SECONDS).contains(&t) {
            return 0.0;
        }
        let switch_clack = self.relay_click(t, 0.002, 0.85) + self.relay_click(t, 0.026, 0.42);
        let spin_t = (t - 0.04).max(0.0);
        let spin_env = (spin_t / 0.25).min(1.0) * ((STARTUP_SECONDS - t) / 0.18).clamp(0.0, 1.0);
        // Integral of f(u) = 95 + 315 * (1 - exp(-1.8 * u)) for smooth phase-continuous spin-up
        let phase_base = 2.0 * PI * (410.0 * spin_t - (315.0 / 1.8) * (1.0 - (-1.8 * spin_t).exp()));
        let whine = spin_env * (0.16 * phase_base.sin() + 0.07 * (2.0 * phase_base).sin());
        let air = spin_env
            * 0.055
            * (self.white_noise(t) + self.white_noise((t - 1.0 / (self.sample_rate as f32)).max(0.0)))
            * 0.5;
        let seek = self.floppy_seek_burst(t, 0.32, 0.43, 86.0)
            + self.floppy_seek_burst(t, 0.49, 0.58, 104.0)
            + self.floppy_seek_burst(t, 0.64, 0.72, 92.0);
        let ram_ticks = self.relay_click(t, 0.85, 0.22)
            + self.relay_click(t, 0.98, 0.22)
            + self.relay_click(t, 1.11, 0.26);
        let post_beep = self.pc_speaker_tone(t, 1.30, 1.52, 920.0, 0.48);
        (switch_clack + whine + air + seek + ram_ticks + post_beep).clamp(-1.0, 1.0)
    }

    fn shutdown_sample(&self, t: f32) -> f32 {
        if !(0.0..SHUTDOWN_SECONDS).contains(&t) {
            return 0.0;
        }
        let chirp_hi = self.pc_speaker_tone(t, 0.005, 0.075, 880.0, 0.36);
        let chirp_lo = self.pc_speaker_tone(t, 0.082, 0.165, 587.0, 0.34);
        let spin_t = (t - 0.04).max(0.0);
        let spin_env = (spin_t / 0.04).min(1.0) * ((0.86 - t) / 0.24).clamp(0.0, 1.0);
        // Integral of f(u) = 62 + 348 * exp(-2.4 * u) for smooth phase-continuous spin-down
        let phase_base = 2.0 * PI * (62.0 * spin_t + (348.0 / 2.4) * (1.0 - (-2.4 * spin_t).exp()));
        let whine = spin_env * (0.20 * phase_base.sin() + 0.08 * (2.0 * phase_base).sin());
        let air = spin_env * 0.045 * self.white_noise(t);
        let relay_off = self.relay_click(t, 0.84, 0.55);
        (chirp_hi + chirp_lo + whine + air + relay_off).clamp(-1.0, 1.0)
    }
}

impl AcousticWave for RetroPcBoot {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        match self.cadence {
            BootCadence::Startup => self.startup_sample(t),
            BootCadence::Shutdown => self.shutdown_sample(t),
        }
    }

    fn riff_wave(&self) -> Vec<u8> {
        let rate = self.sample_rate();
        let total_samples = ((rate as f32) * self.cadence.duration_seconds()).round() as u32;
        let data_bytes = total_samples * 2;
        let mut wav = Vec::with_capacity(44 + data_bytes as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_bytes.to_le_bytes());
        let inv_rate = 1.0 / (rate as f32);
        for idx in 0..total_samples {
            let amp = self.amplitude_at((idx as f32) * inv_rate);
            let pcm = (amp * 31500.0).round() as i16;
            wav.extend_from_slice(&pcm.to_le_bytes());
        }
        wav
    }

    fn thump(&self) {
        if SoundStage::active() {
            match self.cadence {
                BootCadence::Startup => {
                    static STARTUP_CACHE: OnceLock<Vec<u8>> = OnceLock::new();
                    let bytes = STARTUP_CACHE.get_or_init(|| self.riff_wave());
                    self.play_cached_wav(bytes, self.cadence.cache_name());
                }
                BootCadence::Shutdown => {
                    static SHUTDOWN_CACHE: OnceLock<Vec<u8>> = OnceLock::new();
                    let bytes = SHUTDOWN_CACHE.get_or_init(|| self.riff_wave());
                    self.play_cached_wav(bytes, self.cadence.cache_name());
                }
            }
        } else {
            let _ = self.amplitude_at(0.01);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window_peak(wave: &RetroPcBoot, start: f32, end: f32) -> f32 {
        let mut peak = 0.0_f32;
        let steps = 240;
        for i in 0..=steps {
            let t = start + (end - start) * (i as f32 / steps as f32);
            let a = wave.amplitude_at(t);
            assert!(a.is_finite() && a.abs() <= 1.0);
            peak = peak.max(a.abs());
        }
        peak
    }

    #[test]
    fn startup_emits_power_switch_spindle_floppy_seek_and_bios_post_beep() {
        let boot = RetroPcBoot::startup();
        assert!(window_peak(&boot, 0.0, 0.04) > 0.25, "Power switch clack must be audible");
        assert!(window_peak(&boot, 0.33, 0.42) > 0.15, "Floppy seek chatter must be audible");
        assert!(window_peak(&boot, 1.32, 1.50) > 0.35, "BIOS POST single beep must be prominent");
        assert_eq!(boot.amplitude_at(2.0), 0.0);

        let wav = boot.riff_wave();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert!(wav.len() > 80_000, "Startup WAV must cover full 1.85s sequence");
    }

    #[test]
    fn shutdown_emits_descending_chirp_spindown_and_relay_click() {
        let down = RetroPcBoot::shutdown();
        assert!(window_peak(&down, 0.01, 0.15) > 0.25, "Power-down chirp must be audible");
        assert!(window_peak(&down, 0.30, 0.60) > 0.10, "Fan/spindle spin-down must be audible");
        assert!(window_peak(&down, 0.84, 0.88) > 0.15, "Final relay click must be audible");
        assert_eq!(down.amplitude_at(1.2), 0.0);

        let wav = down.riff_wave();
        assert_eq!(&wav[0..4], b"RIFF");
        assert!(wav.len() > 40_000 && wav.len() < 60_000);
    }
}
