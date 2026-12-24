use super::jetpack_vent::{JetpackDemand, SuitVentTrack};
use super::outbox::SoundOutbox;
use super::rain_patter::{ShowerDemand, ShowerTrack};
use super::tape::TapeSample;
use super::voice::{BurstVoice, LoopTrack};
use super::SoundStage;

const MAX_BURST_VOICES: usize = 10;
const LEASE_CHUNKS: u8 = 7;

/// Live 120 Hz spacecraft thruster loop command uniting Epstein, chemical bell, and stereo RCS levels.
#[derive(Clone, Copy, Debug)]
pub struct HullDriveDemand {
    epstein_throttle: f32,
    bell_throttle: f32,
    rcs_throttle: f32,
    rcs_pan: f32,
}

impl HullDriveDemand {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        epstein_throttle: f32,
        bell_throttle: f32,
        rcs_throttle: f32,
        rcs_pan: f32,
    ) -> Self {
        Self {
            epstein_throttle,
            bell_throttle,
            rcs_throttle,
            rcs_pan,
        }
    }

    pub const fn silent() -> Self {
        Self::new(0.0, 0.0, 0.0, 0.0)
    }

    pub fn lit(self) -> bool {
        self.epstein_throttle > 0.02 || self.bell_throttle > 0.02 || self.rcs_throttle > 0.02
    }

    pub fn publish(self) {
        SoundOutbox::new(SoundStage::active()).submit_drive(self);
    }

    pub(super) fn apply_to(self, loops: &mut [LoopTrack; 3]) {
        let ep_gain = if self.epstein_throttle > 0.02 {
            let nominal = 0.28 + 0.38 * self.epstein_throttle.clamp(0.0, 1.0);
            let overdrive = 0.44 * (self.epstein_throttle - 1.0).clamp(0.0, 0.6);
            (nominal + overdrive).clamp(0.0, 0.90)
        } else {
            0.0
        };
        let ep_rate = 0.96
            + 0.08 * self.epstein_throttle.clamp(0.0, 1.0)
            + 0.24 * (self.epstein_throttle - 1.0).clamp(0.0, 0.6);
        loops[0].command(ep_gain, ep_rate, 0.0);

        let bell_gain = if self.bell_throttle > 0.02 {
            (0.26 + 0.40 * self.bell_throttle).clamp(0.0, 0.66)
        } else {
            0.0
        };
        let bell_rate = 0.97 + 0.07 * self.bell_throttle.clamp(0.0, 1.0);
        loops[1].command(bell_gain, bell_rate, 0.0);

        let rcs_gain = if self.rcs_throttle > 0.02 {
            (0.24 + 0.30 * self.rcs_throttle).clamp(0.0, 0.54)
        } else {
            0.0
        };
        loops[2].command(rcs_gain, 0.92, self.rcs_pan);
    }
}

/// Encapsulated spacecraft propulsion loops (Epstein, chemical bell, stereo RCS) with dead-man lease (`2` fields).
struct HullTracks {
    loops: [LoopTrack; 3],
    lease: u8,
}

impl HullTracks {
    const fn new(loops: [LoopTrack; 3], lease: u8) -> Self { Self { loops, lease } }

    fn studio() -> Self {
        Self::new(
            [
                LoopTrack::idle(TapeSample::epstein_loop()),
                LoopTrack::idle(TapeSample::bell_loop()),
                LoopTrack::idle(TapeSample::rcs_loop()),
            ],
            0,
        )
    }

    fn update(&mut self, demand: HullDriveDemand) {
        demand.apply_to(&mut self.loops);
        self.lease = if demand.lit() { LEASE_CHUNKS } else { 0 };
    }

    fn audible(&self) -> bool { self.loops.iter().any(LoopTrack::audible) }

    fn step_lease(&mut self) {
        if self.lease > 0 {
            self.lease -= 1;
            if self.lease == 0 {
                for track in &mut self.loops { track.fade_out(); }
            }
        }
    }

    fn mix_frame(&mut self, pair: (f32, f32)) -> (f32, f32) {
        let a = self.loops[0].mix_frame(pair, false);
        let b = self.loops[1].mix_frame(a, false);
        self.loops[2].mix_frame(b, true)
    }
}

/// Polyphonic stereo mixing deck uniting hull loops, EVA jetpack vent, shower loops, and burst voices (`4` fields).
pub(super) struct SoundDeck {
    hull: HullTracks,
    suit_vent: SuitVentTrack,
    shower: ShowerTrack,
    bursts: Vec<BurstVoice>,
}

impl SoundDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        hull: HullTracks,
        suit_vent: SuitVentTrack,
        shower: ShowerTrack,
        bursts: Vec<BurstVoice>,
    ) -> Self {
        Self { hull, suit_vent, shower, bursts }
    }

    pub(super) fn studio() -> Self {
        Self::new(
            HullTracks::studio(),
            SuitVentTrack::studio(),
            ShowerTrack::studio(),
            Vec::with_capacity(MAX_BURST_VOICES),
        )
    }

    pub(super) fn update_drive(&mut self, demand: HullDriveDemand) { self.hull.update(demand); }
    pub(super) fn update_jetpack(&mut self, demand: JetpackDemand) { self.suit_vent.update(demand); }
    pub(super) fn update_shower(&mut self, demand: ShowerDemand) { self.shower.update(demand); }

    pub(super) fn push_burst(&mut self, voice: BurstVoice) {
        if self.bursts.len() >= MAX_BURST_VOICES {
            self.bursts.remove(0);
        }
        self.bursts.push(voice);
    }

    pub(super) fn active(&self) -> bool {
        !self.bursts.is_empty()
            || self.hull.audible()
            || self.suit_vent.audible()
            || self.shower.audible()
    }

    pub(super) fn mix_stereo_into(&mut self, out_interleaved: &mut [i16]) {
        self.hull.step_lease();
        self.suit_vent.step_lease();
        self.shower.step_lease();
        for frame in out_interleaved.chunks_exact_mut(2) {
            let acc = self.hull.mix_frame((0.0_f32, 0.0_f32));
            let acc = self.suit_vent.mix_frame(acc);
            let mut acc = self.shower.mix_frame(acc);
            let mut idx = 0;
            while idx < self.bursts.len() {
                if let Some(next_acc) = self.bursts[idx].mix_frame(acc) {
                    acc = next_acc;
                    idx += 1;
                } else {
                    self.bursts.swap_remove(idx);
                }
            }
            // True C^infinity soft-knee limiter bounded strictly within (-1.0, 1.0)
            frame[0] = (acc.0.tanh() * 31500.0).round() as i16;
            frame[1] = (acc.1.tanh() * 31500.0).round() as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_real_nasa_loops_stream_continuously_mix_polyphonically_and_fade_on_lease_expiry() {
        let mut deck = SoundDeck::studio();
        let mut chunk = [0i16; 1920];

        assert!(!deck.active());
        deck.update_drive(HullDriveDemand::new(1.0, 0.0, 0.85, -0.55));
        deck.push_burst(BurstVoice::from_tape(TapeSample::epstein_ignite(), 1.0, (0.40, 0.40)));
        assert!(deck.active());

        let mut left_sq = 0.0_f64;
        let mut right_sq = 0.0_f64;
        for _ in 0..4 {
            deck.update_drive(HullDriveDemand::new(1.0, 0.0, 0.85, -0.55));
            deck.mix_stereo_into(&mut chunk);
            for pair in chunk.chunks_exact(2) {
                left_sq += f64::from(pair[0]) * f64::from(pair[0]);
                right_sq += f64::from(pair[1]) * f64::from(pair[1]);
                assert!(pair[0].unsigned_abs() <= 31500 && pair[1].unsigned_abs() <= 31500);
            }
        }
        assert!(left_sq > right_sq * 1.08, "Port RCS + Epstein stream must lean toward left channel");

        for _ in 0..80 {
            deck.mix_stereo_into(&mut chunk);
        }
        let tail_peak = chunk.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert_eq!(tail_peak, 0, "Expired HullDriveDemand lease must fade continuous thruster loops cleanly to zero");
        assert!(!deck.active());
    }

    #[test]
    fn test_rapid_rcs_stereo_pan_reversals_glide_without_zipper_step_clicks() {
        let mut deck = SoundDeck::studio();
        let mut chunk_a = [0i16; 1920];
        let mut chunk_b = [0i16; 1920];

        deck.update_drive(HullDriveDemand::new(0.0, 0.0, 0.90, -0.75));
        for _ in 0..4 {
            deck.update_drive(HullDriveDemand::new(0.0, 0.0, 0.90, -0.75));
            deck.mix_stereo_into(&mut chunk_a);
        }
        deck.update_drive(HullDriveDemand::new(0.0, 0.0, 0.90, 0.75));
        deck.mix_stereo_into(&mut chunk_b);

        let seam_l = (i32::from(chunk_b[0]) - i32::from(chunk_a[1918])).abs();
        let seam_r = (i32::from(chunk_b[1]) - i32::from(chunk_a[1919])).abs();
        assert!(
            seam_l < 4500 && seam_r < 4500,
            "Abrupt RCS pan flip must glide sample-accurately without step click: dL={seam_l}, dR={seam_r}"
        );
    }

    #[test]
    fn test_epstein_overdrive_raises_acoustic_energy_above_nominal_without_clipping() {
        let sample_rms = |throttle: f32| {
            let mut deck = SoundDeck::studio();
            let mut chunk = [0i16; 1920];
            let mut energy = 0.0_f64;
            for _ in 0..8 {
                deck.update_drive(HullDriveDemand::new(throttle, 0.0, 0.0, 0.0));
                deck.mix_stereo_into(&mut chunk);
                for &s in &chunk {
                    assert!(s.unsigned_abs() <= 31500);
                    energy += f64::from(s) * f64::from(s);
                }
            }
            energy
        };
        let nominal = sample_rms(1.0);
        let overdrive = sample_rms(1.5);
        assert!(overdrive > nominal * 1.35, "150% overdrive must sound audibly louder than 100% nominal");
    }
}
