use std::f32::consts::PI;
use std::sync::OnceLock;
use super::{AcousticWave, SoundStage};

/// Tactile physical surface timbre for 1-click mechanical hand-placement of natural blocks (`0` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceTimbre {
    TimberKnock,
    StoneThud,
    EarthPack,
}

/// Dry, mechanical hand-placement acoustic wave for timber, stone, and earth blocks — zero sci-fi hum (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct MaterialSettle {
    sample_rate: u32,
    timbre: PlaceTimbre,
}

impl MaterialSettle {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32, timbre: PlaceTimbre) -> Self {
        Self { sample_rate, timbre }
    }

    pub const fn timber_knock() -> Self { Self::new(24_000, PlaceTimbre::TimberKnock) }
    pub const fn stone_thud() -> Self { Self::new(24_000, PlaceTimbre::StoneThud) }
    pub const fn earth_pack() -> Self { Self::new(24_000, PlaceTimbre::EarthPack) }

    fn grit(&self, t: f32, salt: u32) -> f32 {
        let idx = ((t.max(0.0) * (self.sample_rate as f32)) as u32).wrapping_add(salt);
        let h = idx.wrapping_mul(1664525).wrapping_add(1013904223);
        let w = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (((w ^ (w >> 16)) as i32) as f32) / (i32::MAX as f32)
    }
}

impl AcousticWave for MaterialSettle {
    fn sample_rate(&self) -> u32 { self.sample_rate }

    fn amplitude_at(&self, t: f32) -> f32 {
        if !(0.0..0.18).contains(&t) {
            return 0.0;
        }
        let dt = 1.0 / (self.sample_rate as f32);
        let noise = self.grit(t, 31) - 0.6 * self.grit(t - dt, 31);
        match self.timbre {
            PlaceTimbre::TimberKnock => {
                let body = (-28.0 * t).exp()
                    * (0.58 * (2.0 * PI * 185.0 * t).sin() + 0.34 * (2.0 * PI * 430.0 * t).sin());
                let tap = (-55.0 * t).exp() * noise * 0.24;
                (body + tap).clamp(-1.0, 1.0)
            }
            PlaceTimbre::StoneThud => {
                let thud = (-32.0 * t).exp() * (0.50 * (2.0 * PI * 115.0 * t).sin() + 0.26 * (2.0 * PI * 310.0 * t).sin());
                let clack = (-44.0 * t).exp() * noise * 0.46;
                (thud + clack).clamp(-1.0, 1.0)
            }
            PlaceTimbre::EarthPack => {
                let pack = (-24.0 * t).exp() * 0.56 * (2.0 * PI * 74.0 * t).sin();
                let loam = (-30.0 * t).exp() * (self.grit(t, 73) * 0.32);
                (pack + loam).clamp(-1.0, 1.0)
            }
        }
    }

    fn thump(&self) {
        if !SoundStage::active() {
            let _ = self.amplitude_at(0.02);
            return;
        }
        match self.timbre {
            PlaceTimbre::TimberKnock => {
                static CACHE: OnceLock<Vec<u8>> = OnceLock::new();
                self.play_cached_wav(CACHE.get_or_init(|| self.riff_wave()), "low_cube_timber_place.wav");
            }
            PlaceTimbre::StoneThud => {
                static CACHE: OnceLock<Vec<u8>> = OnceLock::new();
                self.play_cached_wav(CACHE.get_or_init(|| self.riff_wave()), "low_cube_stone_place.wav");
            }
            PlaceTimbre::EarthPack => {
                static CACHE: OnceLock<Vec<u8>> = OnceLock::new();
                self.play_cached_wav(CACHE.get_or_init(|| self.riff_wave()), "low_cube_earth_place.wav");
            }
        }
    }
}

/// High-current electric welding arc crackle & plasma sizzle emitted by the standalone Expanse `WeldTorch` (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct WeldArcCrackle {
    sample_rate: u32,
}

impl WeldArcCrackle {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32) -> Self { Self { sample_rate } }
    pub const fn torch() -> Self { Self::new(24_000) }

    fn spark(&self, t: f32) -> f32 {
        let idx = ((t.max(0.0) * (self.sample_rate as f32)) as u32).wrapping_add(211);
        let h = idx.wrapping_mul(1664525).wrapping_add(1013904223);
        let w = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (((w ^ (w >> 16)) as i32) as f32) / (i32::MAX as f32)
    }
}

impl AcousticWave for WeldArcCrackle {
    fn sample_rate(&self) -> u32 { self.sample_rate }

    fn amplitude_at(&self, t: f32) -> f32 {
        if !(0.0..0.32).contains(&t) {
            return 0.0;
        }
        let dt = 1.0 / (self.sample_rate as f32);
        let env = (t / 0.02).min(1.0) * ((0.32 - t) / 0.06).clamp(0.0, 1.0);
        let raw = self.spark(t) - 0.72 * self.spark(t - dt);
        let pop = raw.powi(3) * 0.85 + raw * 0.22;
        let buzz = 0.24 * (2.0 * PI * 120.0 * t).sin() + 0.14 * (2.0 * PI * 240.0 * t).sin();
        (env * (buzz + pop)).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        if SoundStage::active() {
            static CACHE: OnceLock<Vec<u8>> = OnceLock::new();
            self.play_cached_wav(CACHE.get_or_init(|| self.riff_wave()), "low_cube_weld_arc.wav");
        } else {
            let _ = self.amplitude_at(0.05);
        }
    }
}

/// Heavy metallic mag-clamp *KLONK* emitted when an Expanse `WeldTorch` locks a skeleton solid (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct MagClampClonk {
    sample_rate: u32,
}

impl MagClampClonk {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32) -> Self { Self { sample_rate } }
    pub const fn hull_lock() -> Self { Self::new(24_000) }
}

impl AcousticWave for MagClampClonk {
    fn sample_rate(&self) -> u32 { self.sample_rate }

    fn amplitude_at(&self, t: f32) -> f32 {
        if !(0.0..0.24).contains(&t) {
            return 0.0;
        }
        let thump = (-22.0 * t).exp() * 0.56 * (2.0 * PI * 145.0 * t).sin();
        let ring = (-18.0 * t).exp()
            * (0.34 * (2.0 * PI * 520.0 * t).sin() + 0.22 * (2.0 * PI * 1190.0 * t).sin());
        let latch = if (0.04..0.11).contains(&t) {
            let u = t - 0.04;
            (-42.0 * u).exp() * 0.36 * (2.0 * PI * 860.0 * u).sin()
        } else {
            0.0
        };
        (thump + ring + latch).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        if SoundStage::active() {
            static CACHE: OnceLock<Vec<u8>> = OnceLock::new();
            self.play_cached_wav(CACHE.get_or_init(|| self.riff_wave()), "low_cube_mag_clamp.wav");
        } else {
            let _ = self.amplitude_at(0.03);
        }
    }
}

/// Pneumatic cartridge-eject hiss emitted by `ChromaSynth` when sealing a pigment canister or spraying a docked hull (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct CartridgeVentHiss {
    sample_rate: u32,
}

impl CartridgeVentHiss {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sample_rate: u32) -> Self { Self { sample_rate } }
    pub const fn eject() -> Self { Self::new(24_000) }

    fn hiss_grain(&self, t: f32) -> f32 {
        let mut x = ((t * 14_000.0) as u32).wrapping_mul(747_796_405).wrapping_add(0x51A7);
        x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
        ((x ^ (x >> 22)) as f32 / (u32::MAX as f32)) * 2.0 - 1.0
    }
}

impl AcousticWave for CartridgeVentHiss {
    fn sample_rate(&self) -> u32 { self.sample_rate }

    fn amplitude_at(&self, t: f32) -> f32 {
        if !(0.0..0.32).contains(&t) {
            return 0.0;
        }
        let latch = if t < 0.03 {
            (-90.0 * t).exp() * 0.42 * (2.0 * PI * 1_420.0 * t).sin()
        } else {
            0.0
        };
        let env = (t / 0.025).min(1.0) * (-7.2 * t).exp();
        let n = self.hiss_grain(t);
        let hiss = env * 0.44 * (0.65 * n + 0.35 * (2.0 * PI * 3_150.0 * t).sin() * n);
        (latch + hiss).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        if SoundStage::active() {
            static CACHE: OnceLock<Vec<u8>> = OnceLock::new();
            self.play_cached_wav(CACHE.get_or_init(|| self.riff_wave()), "low_cube_cartridge_vent.wav");
        } else {
            let _ = self.amplitude_at(0.05);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CartridgeVentHiss, MagClampClonk, MaterialSettle, WeldArcCrackle};
    use crate::AcousticWave;

    #[test]
    fn construction_waves_emit_distinct_mechanical_and_weld_envelopes() {
        for wave in [MaterialSettle::timber_knock(), MaterialSettle::stone_thud(), MaterialSettle::earth_pack()] {
            let peak = (0..60).map(|i| wave.amplitude_at(0.005 + (i as f32) * 0.002).abs()).fold(0.0_f32, f32::max);
            assert!(peak > 0.15, "Mechanical hand-placement sound must be audible, got {peak:.3}");
            assert_eq!(wave.amplitude_at(0.25), 0.0);
        }
        let arc = WeldArcCrackle::torch();
        let arc_peak = (0..80).map(|i| arc.amplitude_at(0.03 + (i as f32) * 0.003).abs()).fold(0.0_f32, f32::max);
        assert!(arc_peak > 0.18);
        assert_eq!(arc.amplitude_at(0.40), 0.0);

        let clonk = MagClampClonk::hull_lock();
        let clonk_peak = (0..60).map(|i| clonk.amplitude_at(0.005 + (i as f32) * 0.003).abs()).fold(0.0_f32, f32::max);
        assert!(clonk_peak > 0.25);
        assert_eq!(clonk.amplitude_at(0.30), 0.0);

        let vent = CartridgeVentHiss::eject();
        let vent_peak = (0..80).map(|i| vent.amplitude_at(0.004 + (i as f32) * 0.003).abs()).fold(0.0_f32, f32::max);
        assert!(vent_peak > 0.15, "ChromaSynth cartridge vent hiss must be audible, got {vent_peak:.3}");
        assert_eq!(vent.amplitude_at(0.36), 0.0);
    }
}
