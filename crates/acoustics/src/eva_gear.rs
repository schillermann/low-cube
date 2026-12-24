use std::f32::consts::PI;
use std::sync::OnceLock;
use super::jetpack_vent::NitrogenPlume;
use super::tape::TapeSample;
use super::{AcousticWave, MonoSource, SoundStage};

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

#[derive(Clone, Copy, Debug)]
enum PuffKind {
    BoostBurst,
    ValveOpen(u8),
    ValveShutoff,
}

impl PuffKind {
    const VALVE_PITCHES: [f32; 6] = [1.22, 1.29, 1.19, 1.32, 1.25, 1.17];
    const VALVE_SEEDS: [u32; 6] = [
        0x517C_C1B7,
        0x9E37_79B9,
        0x85EB_CA6B,
        0xC2B2_AE35,
        0x27D4_EB2F,
        0x1656_67B1,
    ];

    const fn profile(self) -> (f32, f32, f32) {
        match self {
            Self::BoostBurst => (0.56, 0.24, 10.5),
            Self::ValveOpen(_) => (0.44, 0.19, 14.0),
            Self::ValveShutoff => (0.08, 0.075, 32.0),
        }
    }
}

/// Pressurized nitrogen cold-gas jetpack pulse backed by real NASA RCS recordings and pneumatic hiss (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ColdGasPuff {
    tape: TapeSample,
    plume: NitrogenPlume,
    pitch_scale: f32,
    kind: PuffKind,
}

impl ColdGasPuff {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_kind(tape: TapeSample, plume: NitrogenPlume, pitch_scale: f32, kind: PuffKind) -> Self {
        Self { tape, plume, pitch_scale, kind }
    }

    /// Secondary constructor for a full planetary/boost cold-gas nitrogen pulse at 24 kHz.
    pub const fn studio() -> Self {
        Self::with_kind(
            TapeSample::rcs_burst(),
            NitrogenPlume::cold_gas(0.55),
            1.24,
            PuffKind::BoostBurst,
        )
    }

    /// Secondary constructor for an EVA solenoid valve-open burst with organic cadence inflection.
    pub const fn valve_open(cadence: u32) -> Self {
        let slot = (cadence as usize) % PuffKind::VALVE_PITCHES.len();
        Self::with_kind(
            TapeSample::rcs_burst(),
            NitrogenPlume::new(PuffKind::VALVE_SEEDS[slot], 0.55),
            PuffKind::VALVE_PITCHES[slot],
            PuffKind::ValveOpen(slot as u8),
        )
    }

    /// Secondary constructor for a tactile mechanical solenoid valve-close thump on thruster release.
    pub const fn shutoff() -> Self {
        Self::with_kind(
            TapeSample::rcs_shutoff(),
            NitrogenPlume::cold_gas(0.55),
            1.28,
            PuffKind::ValveShutoff,
        )
    }
}

impl AcousticWave for ColdGasPuff {
    fn sample_rate(&self) -> u32 {
        self.tape.rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let (hiss_gain, span_sec, decay_rate) = self.kind.profile();
        if !(0.0..span_sec).contains(&t) {
            return 0.0;
        }
        let body = self.tape.sample_at_sec(t * self.pitch_scale);
        let attack = (t / 0.008).min(1.0);
        let tail = ((span_sec - t) / 0.025).clamp(0.0, 1.0);
        let hiss_env = attack * tail * (-decay_rate * t).exp();
        let hiss = hiss_env * hiss_gain * self.plume.dry_sample(t);
        (0.74 * body + hiss).tanh()
    }

    fn thump(&self) {
        if !SoundStage::active() {
            return;
        }
        match self.kind {
            PuffKind::BoostBurst => {
                static PUFF_WAV: OnceLock<Vec<u8>> = OnceLock::new();
                let bytes = PUFF_WAV.get_or_init(|| self.riff_wave());
                self.play_cached_wav(bytes, "low_cube_cold_gas_puff.wav");
            }
            PuffKind::ValveOpen(slot) => {
                static VALVE_WAVS: OnceLock<[Vec<u8>; 6]> = OnceLock::new();
                let bank = VALVE_WAVS.get_or_init(|| {
                    std::array::from_fn(|idx| Self::valve_open(idx as u32).riff_wave())
                });
                self.play_cached_wav(&bank[(slot as usize) % 6], "low_cube_cold_gas_valve.wav");
            }
            PuffKind::ValveShutoff => {
                static SHUTOFF_WAV: OnceLock<Vec<u8>> = OnceLock::new();
                let bytes = SHUTOFF_WAV.get_or_init(|| self.riff_wave());
                self.play_cached_wav(bytes, "low_cube_cold_gas_shutoff.wav");
            }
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
        let valve = ColdGasPuff::valve_open(2);
        let shutoff = ColdGasPuff::shutoff();

        let (e_wav, r_wav, p_wav) = (engage.riff_wave(), release.riff_wave(), puff.riff_wave());
        let (v_wav, s_wav) = (valve.riff_wave(), shutoff.riff_wave());
        assert_eq!(&e_wav[0..4], b"RIFF");
        assert_eq!(&r_wav[0..4], b"RIFF");
        assert_eq!(&p_wav[0..4], b"RIFF");
        assert_eq!(&v_wav[0..4], b"RIFF");
        assert_eq!(&s_wav[0..4], b"RIFF");
        assert_ne!(e_wav, r_wav, "Engage and release Mag-Boot clacks must have distinct timbre");
        assert_ne!(p_wav, s_wav, "Cold-gas burst and solenoid shutoff must have distinct timbre");
        assert_ne!(
            ColdGasPuff::valve_open(0).riff_wave(),
            ColdGasPuff::valve_open(1).riff_wave(),
            "Consecutive EVA valve bursts must vary organically"
        );
        assert!(engage.amplitude_at(0.008).abs() > 0.10, "Engage clack must have clear initial transient");
        assert!(puff.amplitude_at(0.040).abs() > 0.05, "Cold-gas puff must sustain airy jet hiss");
        assert_eq!(puff.amplitude_at(0.30), 0.0, "Cold-gas puff must decay cleanly to silence");
        assert_eq!(shutoff.amplitude_at(0.10), 0.0, "Solenoid shutoff must finish crisply under 100 ms");
    }
}
