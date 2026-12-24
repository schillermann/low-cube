use std::sync::atomic::{AtomicBool, Ordering};
use super::outbox::SoundOutbox;
use super::tape::TapeSample;
use super::voice::LoopTrack;
use super::{MonoSource, SoundStage};

const JETPACK_PITCH_SCALE: f32 = 1.24;
const JETPACK_LEASE_CHUNKS: u8 = 7;

static JETPACK_LIT: AtomicBool = AtomicBool::new(false);

/// Exact-periodic broadband compressed-nitrogen nozzle hiss with zero tonal sine carriers (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct NitrogenPlume {
    seed: u32,
    period_sec: f32,
}

impl NitrogenPlume {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(seed: u32, period_sec: f32) -> Self {
        Self { seed, period_sec }
    }

    /// Secondary constructor matched to one seamless cycle of the backpack cold-gas loop.
    pub const fn cold_gas(period_sec: f32) -> Self {
        Self::new(0x517C_C1B7, period_sec)
    }

    fn lattice(self, salt: u32, idx: u32) -> f32 {
        let mut h = self
            .seed
            .wrapping_add(salt)
            .wrapping_add(idx.wrapping_mul(0x9E37_79B9));
        h ^= h >> 16;
        h = h.wrapping_mul(0x7FEB_352D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846C_A68B);
        h ^= h >> 16;
        ((h >> 8) as f32 / 8_388_607.5) - 1.0
    }

    fn band(self, t: f32, rate_hz: f32, salt: u32) -> f32 {
        let cells = ((self.period_sec * rate_hz).round() as u32).max(1);
        let phase = (t / self.period_sec).rem_euclid(1.0) * (cells as f32);
        let base = phase.floor();
        let f = phase - base;
        let u = f * f * (3.0 - 2.0 * f);
        let i0 = (base as u32) % cells;
        let i1 = (i0 + 1) % cells;
        let a = self.lattice(salt, i0);
        let b = self.lattice(salt, i1);
        a + (b - a) * u
    }

    fn raw_wash(self, t: f32) -> f32 {
        0.28 * self.band(t, 2_000.0, 0x1357_9BDF)
            + 0.34 * self.band(t, 4_600.0, 0x2468_ACE0)
            + 0.24 * self.band(t, 8_800.0, 0xA511_E9B3)
            + 0.14 * self.band(t, 14_000.0, 0x63D8_3595)
    }
}

impl MonoSource for NitrogenPlume {
    fn dry_sample(&self, seconds: f32) -> f32 {
        // 0.14 ms 1st-order difference removes low mud while shaping airy 1.2-5.5 kHz nitrogen jet flow
        let diff = self.raw_wash(seconds) - self.raw_wash(seconds - 0.00014);
        (0.92 * diff).clamp(-1.0, 1.0)
    }
}

/// Seamless EVA backpack cold-gas stream blending real NASA RCS manifold flow with pneumatic hiss (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SuitNozzleStream {
    body: TapeSample,
    plume: NitrogenPlume,
    pitch_scale: f32,
    hiss_mix: f32,
}

impl SuitNozzleStream {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        body: TapeSample,
        plume: NitrogenPlume,
        pitch_scale: f32,
        hiss_mix: f32,
    ) -> Self {
        Self { body, plume, pitch_scale, hiss_mix }
    }

    pub(crate) fn cold_gas() -> Self {
        let body = TapeSample::rcs_loop();
        let period_sec = Self::cycle_seconds(body, JETPACK_PITCH_SCALE);
        Self::new(body, NitrogenPlume::cold_gas(period_sec), JETPACK_PITCH_SCALE, 0.50)
    }

    fn cycle_seconds(body: TapeSample, pitch_scale: f32) -> f32 {
        let frames = ((body.frame_count() as f32) / pitch_scale).round().max(1.0);
        frames / (body.rate() as f32)
    }

    pub(crate) fn loop_frames(&self, rate: u32) -> usize {
        let sec = Self::cycle_seconds(self.body, self.pitch_scale);
        (sec * (rate as f32)).round().max(1.0) as usize
    }
}

impl MonoSource for SuitNozzleStream {
    fn dry_sample(&self, seconds: f32) -> f32 {
        let cursor = f64::from(seconds) * f64::from(self.body.rate()) * f64::from(self.pitch_scale);
        let (manifold, _) = self.body.sample_looped(cursor);
        let hiss = self.plume.dry_sample(seconds);
        (0.76 * manifold + self.hiss_mix * hiss).tanh()
    }
}

/// Live 120 Hz EVA cold-gas jetpack demand driving continuous backpack nozzle flow (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct JetpackDemand {
    throttle: f32,
    boosted: bool,
}

impl JetpackDemand {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(throttle: f32, boosted: bool) -> Self {
        Self { throttle, boosted }
    }

    /// Secondary constructor for closed jetpack solenoid valves.
    pub const fn silent() -> Self {
        Self::new(0.0, false)
    }

    /// Secondary constructor for active EVA cold-gas thrust at nominal or boost manifold pressure.
    pub const fn firing(boosted: bool) -> Self {
        Self::new(if boosted { 1.0 } else { 0.72 }, boosted)
    }

    pub fn audible(self) -> bool {
        self.throttle > 0.02
    }

    pub fn publish(self) {
        if self.audible() {
            if SoundStage::active() {
                JETPACK_LIT.store(true, Ordering::Relaxed);
                SoundOutbox::new(true).submit_jetpack(self);
            }
        } else if SoundStage::active() && JETPACK_LIT.swap(false, Ordering::Relaxed) {
            SoundOutbox::new(true).submit_jetpack(Self::silent());
        }
    }

    pub(crate) fn apply_to(self, track: &mut LoopTrack) {
        if !self.audible() {
            track.fade_out();
            return;
        }
        let level = self.throttle.clamp(0.0, 1.0);
        let (gain, rate) = if self.boosted {
            ((0.40 + 0.28 * level).clamp(0.0, 0.68), 1.10 + 0.06 * level)
        } else {
            ((0.28 + 0.22 * level).clamp(0.0, 0.50), 0.96 + 0.06 * level)
        };
        track.command(gain, rate, 0.0);
    }
}

/// Encapsulated EVA cold-gas backpack loop with fast solenoid valve slew and dead-man lease (`2` fields).
pub(super) struct SuitVentTrack {
    vent_loop: LoopTrack,
    lease: u8,
}

impl SuitVentTrack {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(vent_loop: LoopTrack, lease: u8) -> Self {
        Self { vent_loop, lease }
    }

    pub(super) fn studio() -> Self {
        Self::new(LoopTrack::idle(TapeSample::jetpack_loop()), 0)
    }

    pub(super) fn update(&mut self, demand: JetpackDemand) {
        demand.apply_to(&mut self.vent_loop);
        self.lease = if demand.audible() { JETPACK_LEASE_CHUNKS } else { 0 };
    }

    pub(super) fn audible(&self) -> bool {
        self.vent_loop.audible()
    }

    pub(super) fn step_lease(&mut self) {
        if self.lease > 0 {
            self.lease -= 1;
            if self.lease == 0 {
                self.vent_loop.fade_out();
            }
        }
    }

    pub(super) fn mix_frame(&mut self, pair: (f32, f32)) -> (f32, f32) {
        self.vent_loop.mix_frame(pair, true)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;
    use super::{JetpackDemand, NitrogenPlume};
    use crate::deck::SoundDeck;
    use crate::MonoSource;

    #[test]
    fn jetpack_loop_streams_boosts_and_fades_cleanly_on_lease_expiry() {
        let rms = |boosted: bool| {
            let mut deck = SoundDeck::studio();
            let mut chunk = [0i16; 1920];
            let mut energy = 0.0_f64;
            for _ in 0..8 {
                deck.update_jetpack(JetpackDemand::firing(boosted));
                deck.mix_stereo_into(&mut chunk);
                for &s in &chunk {
                    assert!(s.unsigned_abs() <= 31500);
                    energy += f64::from(s) * f64::from(s);
                }
            }
            assert!(deck.active());
            for _ in 0..60 {
                deck.mix_stereo_into(&mut chunk);
            }
            let tail = chunk.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
            assert_eq!(tail, 0, "Expired jetpack lease must fade cleanly to silence");
            assert!(!deck.active());
            energy
        };
        let nominal = rms(false);
        let boost = rms(true);
        assert!(nominal > 1.0e8, "Nominal EVA cold-gas loop must emit audible energy");
        assert!(boost > nominal * 1.25, "Boosted cold-gas thrust must sound louder than nominal");
    }

    #[test]
    fn nitrogen_plume_is_broadband_compressed_gas_without_tonal_beeping() {
        let plume = NitrogenPlume::cold_gas(1.13);
        let n = 512usize;
        let samples: Vec<f32> = (0..n).map(|i| plume.dry_sample((i as f32) / 24_000.0)).collect();
        let mut total = 0.0_f32;
        let mut peak_bin = 0.0_f32;
        for k in 1..(n / 2) {
            let mut re = 0.0_f32;
            let mut im = 0.0_f32;
            for (m, &x) in samples.iter().enumerate() {
                let angle = TAU * (k as f32) * (m as f32) / (n as f32);
                re += x * angle.cos();
                im += x * angle.sin();
            }
            let e = re * re + im * im;
            total += e;
            peak_bin = peak_bin.max(e);
        }
        assert!(total > 0.0, "Nitrogen plume must have non-zero acoustic energy");
        assert!(
            peak_bin / total < 0.10,
            "Compressed-nitrogen jet must remain broadband with no tonal beep (max bin = {:.1}%)",
            100.0 * peak_bin / total
        );
    }
}
