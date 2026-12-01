use std::f32::consts::PI;
use super::super::AcousticWave;

/// Clean 48 kHz stereo RIFF WAVE encoder with gentle zero-delay left/right hand panning and click-free onset.
#[derive(Clone, Copy, Debug)]
pub(super) struct StereoDigBake {
    sample_rate: u32,
    hand_pan: f32,
    duration_cs: u32,
}

impl StereoDigBake {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(sample_rate: u32, hand_pan: f32, duration_cs: u32) -> Self {
        Self { sample_rate, hand_pan, duration_cs }
    }

    /// Secondary constructor alternating gentle left/right hand pan across consecutive strokes.
    pub(super) const fn alternating(cadence: u32) -> Self {
        let pan = if cadence % 2 == 0 { 0.10 } else { -0.10 };
        Self::new(48_000, pan, 46)
    }

    fn channel_gains(self) -> (f32, f32) {
        let angle = (self.hand_pan.clamp(-0.5, 0.5) + 1.0) * (PI * 0.25);
        let (sin_a, cos_a) = angle.sin_cos();
        (cos_a * 1.18, sin_a * 1.18)
    }

    /// Encodes a clean 16-bit 2-channel 48 kHz stereo RIFF WAVE without phase/comb-filter delays.
    pub(super) fn encode<W: AcousticWave>(self, wave: &W) -> Vec<u8> {
        let rate = self.sample_rate;
        let total_frames = (rate * self.duration_cs) / 100;
        let data_bytes = total_frames * 4;
        let mut wav = Vec::with_capacity(44 + data_bytes as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * 4).to_le_bytes());
        wav.extend_from_slice(&4u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_bytes.to_le_bytes());
        let (gain_l, gain_r) = self.channel_gains();
        let inv_rate = 1.0 / (rate as f32);
        for idx in 0..total_frames {
            let t = (idx as f32) * inv_rate;
            let fade = if t < 0.004 {
                0.5 - 0.5 * (PI * (t / 0.004)).cos()
            } else {
                1.0
            };
            let dry = wave.amplitude_at(t) * fade;
            let out_l = ((dry * gain_l).clamp(-1.0, 1.0) * 30_500.0).round() as i16;
            let out_r = ((dry * gain_r).clamp(-1.0, 1.0) * 30_500.0).round() as i16;
            wav.extend_from_slice(&out_l.to_le_bytes());
            wav.extend_from_slice(&out_r.to_le_bytes());
        }
        wav
    }
}
