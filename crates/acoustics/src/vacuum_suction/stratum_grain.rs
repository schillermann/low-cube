use std::f32::consts::PI;
use super::super::tape::TapeSample;
use super::super::AcousticWave;

/// Planetary block material family governing foreground excavation timbre and intake clunk resonance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StratumTimbre {
    Loam,
    Stone,
    Timber,
    Alloy,
}

impl StratumTimbre {
    /// Cached stereo WAV filenames for the 8 warming crack-stage pulses of this material family.
    pub const fn beam_slots(self) -> &'static [&'static str; 8] {
        const LOAM: [&str; 8] = [
            "low_cube_vac_loam_beam_0.wav", "low_cube_vac_loam_beam_1.wav",
            "low_cube_vac_loam_beam_2.wav", "low_cube_vac_loam_beam_3.wav",
            "low_cube_vac_loam_beam_4.wav", "low_cube_vac_loam_beam_5.wav",
            "low_cube_vac_loam_beam_6.wav", "low_cube_vac_loam_beam_7.wav",
        ];
        const STONE: [&str; 8] = [
            "low_cube_vac_stone_beam_0.wav", "low_cube_vac_stone_beam_1.wav",
            "low_cube_vac_stone_beam_2.wav", "low_cube_vac_stone_beam_3.wav",
            "low_cube_vac_stone_beam_4.wav", "low_cube_vac_stone_beam_5.wav",
            "low_cube_vac_stone_beam_6.wav", "low_cube_vac_stone_beam_7.wav",
        ];
        const TIMBER: [&str; 8] = [
            "low_cube_vac_timber_beam_0.wav", "low_cube_vac_timber_beam_1.wav",
            "low_cube_vac_timber_beam_2.wav", "low_cube_vac_timber_beam_3.wav",
            "low_cube_vac_timber_beam_4.wav", "low_cube_vac_timber_beam_5.wav",
            "low_cube_vac_timber_beam_6.wav", "low_cube_vac_timber_beam_7.wav",
        ];
        const ALLOY: [&str; 8] = [
            "low_cube_vac_alloy_beam_0.wav", "low_cube_vac_alloy_beam_1.wav",
            "low_cube_vac_alloy_beam_2.wav", "low_cube_vac_alloy_beam_3.wav",
            "low_cube_vac_alloy_beam_4.wav", "low_cube_vac_alloy_beam_5.wav",
            "low_cube_vac_alloy_beam_6.wav", "low_cube_vac_alloy_beam_7.wav",
        ];
        match self {
            Self::Loam => &LOAM,
            Self::Stone => &STONE,
            Self::Timber => &TIMBER,
            Self::Alloy => &ALLOY,
        }
    }

    /// Cached stereo WAV filenames for the 8 cleave intake-clunk pulses of this material family.
    pub const fn cleave_slots(self) -> &'static [&'static str; 8] {
        const LOAM: [&str; 8] = [
            "low_cube_vac_loam_cleave_0.wav", "low_cube_vac_loam_cleave_1.wav",
            "low_cube_vac_loam_cleave_2.wav", "low_cube_vac_loam_cleave_3.wav",
            "low_cube_vac_loam_cleave_4.wav", "low_cube_vac_loam_cleave_5.wav",
            "low_cube_vac_loam_cleave_6.wav", "low_cube_vac_loam_cleave_7.wav",
        ];
        const STONE: [&str; 8] = [
            "low_cube_vac_stone_cleave_0.wav", "low_cube_vac_stone_cleave_1.wav",
            "low_cube_vac_stone_cleave_2.wav", "low_cube_vac_stone_cleave_3.wav",
            "low_cube_vac_stone_cleave_4.wav", "low_cube_vac_stone_cleave_5.wav",
            "low_cube_vac_stone_cleave_6.wav", "low_cube_vac_stone_cleave_7.wav",
        ];
        const TIMBER: [&str; 8] = [
            "low_cube_vac_timber_cleave_0.wav", "low_cube_vac_timber_cleave_1.wav",
            "low_cube_vac_timber_cleave_2.wav", "low_cube_vac_timber_cleave_3.wav",
            "low_cube_vac_timber_cleave_4.wav", "low_cube_vac_timber_cleave_5.wav",
            "low_cube_vac_timber_cleave_6.wav", "low_cube_vac_timber_cleave_7.wav",
        ];
        const ALLOY: [&str; 8] = [
            "low_cube_vac_alloy_cleave_0.wav", "low_cube_vac_alloy_cleave_1.wav",
            "low_cube_vac_alloy_cleave_2.wav", "low_cube_vac_alloy_cleave_3.wav",
            "low_cube_vac_alloy_cleave_4.wav", "low_cube_vac_alloy_cleave_5.wav",
            "low_cube_vac_alloy_cleave_6.wav", "low_cube_vac_alloy_cleave_7.wav",
        ];
        match self {
            Self::Loam => &LOAM,
            Self::Stone => &STONE,
            Self::Timber => &TIMBER,
            Self::Alloy => &ALLOY,
        }
    }

    /// Initial downward-thump frequency (Hz) when a cleaved chunk strikes the EVA vacuum chute.
    pub const fn clunk_hz(self) -> f32 {
        match self {
            Self::Loam => 122.0,
            Self::Stone => 154.0,
            Self::Timber => 186.0,
            Self::Alloy => 168.0,
        }
    }

    /// Relative gain of the downward pneumatic chute clunk for this material family.
    pub const fn clunk_gain(self) -> f32 {
        match self {
            Self::Loam => 0.34,
            Self::Stone => 0.42,
            Self::Timber => 0.36,
            Self::Alloy => 0.38,
        }
    }

    /// Deterministic hash seed offset separating per-material granular noise textures.
    pub const fn noise_seed(self) -> u32 {
        match self {
            Self::Loam => 419,
            Self::Stone => 733,
            Self::Timber => 1109,
            Self::Alloy => 1607,
        }
    }
}

/// Acoustic decorator layering material-focused excavation texture atop a subtle EVA vacuum undertone (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct StratumGrain<W: AcousticWave> {
    origin: W,
    timbre: StratumTimbre,
    grain_gain: f32,
    variant: u32,
}

impl<W: AcousticWave> StratumGrain<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, timbre: StratumTimbre, grain_gain: f32, variant: u32) -> Self {
        Self { origin, timbre, grain_gain, variant }
    }

    fn grit_noise(&self, idx: u32) -> f32 {
        let salt = self.timbre.noise_seed().wrapping_add(self.variant.wrapping_mul(977));
        let h = idx.wrapping_add(salt).wrapping_mul(1664525).wrapping_add(1013904223);
        let w = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (((w ^ (w >> 16)) as i32) as f32) / (i32::MAX as f32)
    }

    fn loam_texture(&self, t: f32) -> f32 {
        let crumble = TapeSample::soil_crumble();
        let palm = TapeSample::palm_dig(self.variant as usize);
        let offset = ((self.variant % 8) as f32) * 0.017;
        let tc = offset + t * 1.18;
        let dt = 1.0 / (crumble.rate() as f32);
        let dry_clods = (crumble.sample_at_sec(tc) - 0.58 * crumble.sample_at_sec(tc - dt)) * 1.65;
        let warm_scoop = palm.sample_at_sec(t * 1.12) * 0.72;
        let env = (t / 0.28 * PI).sin().powf(0.65);
        (dry_clods * 0.68 + warm_scoop * 0.32) * env
    }

    fn stone_texture(&self, t: f32, rate: f32) -> f32 {
        let idx = (t * rate) as u32;
        let crisp = self.grit_noise(idx) - 0.68 * self.grit_noise(idx.wrapping_sub(1));
        let crack_a = (-64.0 * (t - 0.018).max(0.0)).exp() * if t >= 0.018 { 1.0 } else { 0.0 };
        let crack_b = (-58.0 * (t - 0.092).max(0.0)).exp() * if t >= 0.092 { 0.78 } else { 0.0 };
        let crack_c = (-52.0 * (t - 0.168).max(0.0)).exp() * if t >= 0.168 { 0.54 } else { 0.0 };
        let body = (-38.0 * t).exp() * (0.48 * (2.0 * PI * 215.0 * t).sin() + 0.28 * (2.0 * PI * 365.0 * t).sin());
        let env = (t / 0.28 * PI).sin().powf(0.55);
        (crisp * (0.34 * env + 0.68 * (crack_a + crack_b + crack_c)) + body * 0.28).clamp(-1.0, 1.0)
    }

    fn timber_texture(&self, t: f32, rate: f32) -> f32 {
        let idx = (t * rate) as u32;
        let fiber = 0.5 * (self.grit_noise(idx) - self.grit_noise(idx.wrapping_sub(2)));
        let snap_a = (-54.0 * (t - 0.024).max(0.0)).exp() * if t >= 0.024 { 1.0 } else { 0.0 };
        let snap_b = (-48.0 * (t - 0.118).max(0.0)).exp() * if t >= 0.118 { 0.72 } else { 0.0 };
        let hollow = (-36.0 * t).exp()
            * (0.58 * (2.0 * PI * 268.0 * t).sin() + 0.34 * (2.0 * PI * 425.0 * t).sin());
        let env = (t / 0.28 * PI).sin().powf(0.60);
        (fiber * (0.28 * env + 0.62 * (snap_a + snap_b)) + hollow * 0.42).clamp(-1.0, 1.0)
    }

    fn alloy_texture(&self, t: f32, rate: f32) -> f32 {
        let idx = (t * rate) as u32;
        let shear = self.grit_noise(idx) - 0.74 * self.grit_noise(idx.wrapping_sub(1));
        let tap_a = (-52.0 * (t - 0.015).max(0.0)).exp() * if t >= 0.015 { 1.0 } else { 0.0 };
        let tap_b = (-58.0 * (t - 0.105).max(0.0)).exp() * if t >= 0.105 { 0.68 } else { 0.0 };
        let damped_ring = (tap_a + tap_b)
            * (0.54 * (2.0 * PI * 490.0 * t).sin() + 0.32 * (2.0 * PI * 790.0 * t).sin());
        let env = (t / 0.28 * PI).sin().powf(0.60);
        (shear * 0.36 * env + damped_ring * 0.34).clamp(-1.0, 1.0)
    }
}

impl<W: AcousticWave> AcousticWave for StratumGrain<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let base = self.origin.amplitude_at(t);
        if self.grain_gain <= 0.0 || !(0.0..0.28).contains(&t) {
            return base;
        }
        let rate = self.origin.sample_rate() as f32;
        let texture = match self.timbre {
            StratumTimbre::Loam => self.loam_texture(t),
            StratumTimbre::Stone => self.stone_texture(t, rate),
            StratumTimbre::Timber => self.timber_texture(t, rate),
            StratumTimbre::Alloy => self.alloy_texture(t, rate),
        };
        (base + texture * self.grain_gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.04);
        self.origin.thump();
    }
}
