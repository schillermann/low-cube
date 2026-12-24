use std::f32::consts::PI;
use std::sync::OnceLock;
use super::{AcousticWave, SoundStage};

/// Muted magnetic solenoid clack and deck resonance emitted when Mag-Boots latch or release (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct MagBootClack {
    sample_rate: u32,
    engaging: bool,
}

impl MagBootClack {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32, engaging: bool) -> Self {
        Self { sample_rate, engaging }
    }

    /// Secondary constructor for a heavy titanium sole locking onto a metallic deck or hull.
    pub const fn engage() -> Self {
        Self::new(16000, true)
    }

    /// Secondary constructor for a crisper solenoid release click when disarming Mag-Boots.
    pub const fn release() -> Self {
        Self::new(16000, false)
    }
}

impl AcousticWave for MagBootClack {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        if !(0.0..0.18).contains(&t) {
            return 0.0;
        }
        if self.engaging {
            let click_env = (-72.0 * t).exp();
            let click = click_env * (2.0 * PI * (1750.0 * t - 4200.0 * t * t)).sin();
            let thump_env = (-22.0 * t).exp() * (t * 85.0).min(1.0);
            let thump = thump_env * (2.0 * PI * (128.0 * t - 190.0 * t * t)).sin();
            (0.42 * click + 0.54 * thump).clamp(-1.0, 1.0)
        } else {
            let click_env = (-85.0 * t).exp();
            let click = click_env * (2.0 * PI * (1180.0 * t + 640.0 * t * t)).sin();
            let hum_env = (-38.0 * t).exp();
            let hum = hum_env * (2.0 * PI * 240.0 * t).sin();
            (0.36 * click + 0.24 * hum).clamp(-1.0, 1.0)
        }
    }

    fn thump(&self) {
        if !SoundStage::active() {
            return;
        }
        if self.engaging {
            static ENGAGE_WAV: OnceLock<Vec<u8>> = OnceLock::new();
            let bytes = ENGAGE_WAV.get_or_init(|| self.riff_wave());
            self.play_cached_wav(bytes, "low_cube_mag_boot_engage.wav");
        } else {
            static RELEASE_WAV: OnceLock<Vec<u8>> = OnceLock::new();
            let bytes = RELEASE_WAV.get_or_init(|| self.riff_wave());
            self.play_cached_wav(bytes, "low_cube_mag_boot_release.wav");
        }
    }
}

/// Pressurized nitrogen cold-gas jetpack pulse burst emitted during EVA thrusting (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct ColdGasPuff {
    sample_rate: u32,
}

impl ColdGasPuff {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32) -> Self {
        Self { sample_rate }
    }

    /// Secondary constructor calibrated at 16 kHz mono for crisp EVA thruster bursts.
    pub const fn studio() -> Self {
        Self::new(16000)
    }

    fn gas_grain(t: f32) -> f32 {
        let idx = (t * 16000.0) as u32;
        let hashed = idx
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223)
            .rotate_left(13);
        let raw = ((hashed & 0xFFFF) as f32 / 32767.5) - 1.0;
        let carrier = (2.0 * PI * (680.0 * t + 1150.0 * t * t)).sin();
        0.72 * raw + 0.28 * carrier
    }
}

impl AcousticWave for ColdGasPuff {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        if !(0.0..0.24).contains(&t) {
            return 0.0;
        }
        let attack = (t / 0.016).min(1.0);
        let decay = (-11.5 * t).exp();
        let valve_pop = (-95.0 * t).exp() * (2.0 * PI * 320.0 * t).sin();
        let hiss = attack * decay * Self::gas_grain(t);
        (0.46 * hiss + 0.26 * valve_pop).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        if SoundStage::active() {
            static PUFF_WAV: OnceLock<Vec<u8>> = OnceLock::new();
            let bytes = PUFF_WAV.get_or_init(|| self.riff_wave());
            self.play_cached_wav(bytes, "low_cube_cold_gas_puff.wav");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ColdGasPuff, MagBootClack};
    use crate::AcousticWave;

    #[test]
    fn mag_boot_clack_and_cold_gas_puff_synthesize_distinct_bounded_riff_waves() {
        let engage = MagBootClack::engage();
        let release = MagBootClack::release();
        let puff = ColdGasPuff::studio();

        let (e_wav, r_wav, p_wav) = (engage.riff_wave(), release.riff_wave(), puff.riff_wave());
        assert_eq!(&e_wav[0..4], b"RIFF");
        assert_eq!(&r_wav[0..4], b"RIFF");
        assert_eq!(&p_wav[0..4], b"RIFF");
        assert_ne!(e_wav, r_wav, "Engage and release Mag-Boot clacks must have distinct timbre");
        assert!(engage.amplitude_at(0.008).abs() > 0.10, "Engage clack must have clear initial transient");
        assert!(puff.amplitude_at(0.040).abs() > 0.05, "Cold-gas puff must sustain airy jet hiss");
        assert_eq!(puff.amplitude_at(0.30), 0.0, "Cold-gas puff must decay cleanly to silence");
    }
}
