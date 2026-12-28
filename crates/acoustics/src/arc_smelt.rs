use std::f32::consts::PI;
use std::sync::OnceLock;
use super::{AcousticWave, SoundStage};

const BURST_MILLIS: u32 = 1_550;
const ARC_END_SEC: f32 = 0.96;
const QUENCH_START_SEC: f32 = 0.84;
const QUENCH_END_SEC: f32 = 1.55;

/// Electric arc-furnace smelting hum, plasma crackle, and pressurized quench hiss (`1` private field).
#[derive(Clone, Copy, Debug)]
pub struct ArcSmeltBurst {
    sample_rate: u32,
}

impl ArcSmeltBurst {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32) -> Self {
        Self { sample_rate }
    }

    /// Secondary constructor calibrated at 24 kHz mono for industrial electric arc crucible strikes.
    pub const fn crucible() -> Self {
        Self::new(24_000)
    }

    fn spark_noise(&self, t: f32, salt: u32) -> f32 {
        let idx = ((t.max(0.0) * (self.sample_rate as f32)) as u32).wrapping_add(salt);
        let h = idx.wrapping_mul(1664525).wrapping_add(1013904223);
        let w = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (((w ^ (w >> 16)) as i32) as f32) / (i32::MAX as f32)
    }

    fn arc_hum(&self, t: f32) -> f32 {
        if !(0.0..ARC_END_SEC).contains(&t) {
            return 0.0;
        }
        let attack = (t / 0.035).min(1.0);
        let release = ((ARC_END_SEC - t) / 0.14).clamp(0.0, 1.0);
        let env = attack * release;
        let pulse = 0.82 + 0.18 * (2.0 * PI * 19.0 * t).sin();
        let hum = 0.48 * (2.0 * PI * 120.0 * t).sin()
            + 0.28 * (2.0 * PI * 240.0 * t).sin()
            + 0.15 * (2.0 * PI * 360.0 * t).cos()
            + 0.09 * (2.0 * PI * 600.0 * t).sin();
        let dt = 1.0 / (self.sample_rate as f32);
        let raw = self.spark_noise(t, 97) - 0.65 * self.spark_noise(t - dt, 97);
        let crackle = raw.powi(3) * 0.72 + raw * 0.16;
        env * (0.58 * pulse * hum + crackle)
    }

    fn quench_hiss(&self, t: f32) -> f32 {
        if !(QUENCH_START_SEC..QUENCH_END_SEC).contains(&t) {
            return 0.0;
        }
        let local = t - QUENCH_START_SEC;
        let span = QUENCH_END_SEC - QUENCH_START_SEC;
        let attack = (local / 0.045).min(1.0);
        let decay = (-4.4 * local).exp() * ((span - local) / 0.08).clamp(0.0, 1.0);
        let dt = 1.0 / (self.sample_rate as f32);
        let steam = self.spark_noise(t, 409) - 0.82 * self.spark_noise(t - dt, 409);
        let metallic_ping = (-16.0 * local).exp()
            * (0.14 * (2.0 * PI * 1180.0 * local).sin()
                + 0.08 * (2.0 * PI * 2240.0 * local).sin());
        attack * decay * (steam * 0.44) + metallic_ping
    }
}

impl AcousticWave for ArcSmeltBurst {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        (self.arc_hum(t) + self.quench_hiss(t)).clamp(-1.0, 1.0)
    }

    fn riff_wave(&self) -> Vec<u8> {
        let rate = self.sample_rate;
        let total_samples = (rate * BURST_MILLIS) / 1_000;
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
            let pcm = (amp * 30500.0).round() as i16;
            wav.extend_from_slice(&pcm.to_le_bytes());
        }
        wav
    }

    fn thump(&self) {
        if SoundStage::active() {
            static ARC_CACHE: OnceLock<Vec<u8>> = OnceLock::new();
            let bytes = ARC_CACHE.get_or_init(|| self.riff_wave());
            self.play_cached_wav(bytes, "low_cube_arc_smelt.wav");
        } else {
            let _ = self.amplitude_at(0.12);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ArcSmeltBurst;
    use crate::AcousticWave;

    #[test]
    fn arc_smelt_burst_emits_electric_hum_then_cooling_quench_hiss() {
        let wave = ArcSmeltBurst::crucible();
        let mut arc_peak = 0.0_f32;
        let mut hiss_peak = 0.0_f32;
        for step in 0..200 {
            let t_arc = 0.08 + (step as f32) * 0.002;
            let t_hiss = 0.98 + (step as f32) * 0.002;
            arc_peak = arc_peak.max(wave.amplitude_at(t_arc).abs());
            hiss_peak = hiss_peak.max(wave.amplitude_at(t_hiss).abs());
        }
        assert!(arc_peak > 0.20, "Electric arc strike must produce strong hum + crackle, got {arc_peak:.3}");
        assert!(hiss_peak > 0.04, "Cooling phase must produce quench hiss, got {hiss_peak:.3}");
        assert_eq!(wave.amplitude_at(1.65), 0.0, "ArcSmeltBurst must settle cleanly to silence");

        let wav = wave.riff_wave();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert!(wav.len() > 70_000, "1.55s 24kHz PCM WAV must contain full arc + quench envelope");
    }
}
