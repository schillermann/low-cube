mod stereo;
mod trace;
#[cfg(test)]
mod tests;

use std::f32::consts::PI;
use std::sync::{Mutex, OnceLock};
use self::stereo::StereoDigBake;
pub use self::trace::DigWaveTrace;
use super::tape::TapeSample;
use super::vacuum_suction::{AirflowVortex, IntakeClunk, StratumGrain, StratumTimbre, VacuumTurbine};
use super::{AcousticWave, PalmScrape, SoundStage};

const DIG_VARIATIONS: usize = 8;

/// Acoustic decorator warping pitch, modal frequencies, and stroke duration of an underlying waveform.
#[derive(Clone, Copy, Debug)]
pub struct InflectedWave<W: AcousticWave> {
    origin: W,
    pitch_ratio: f32,
    gain: f32,
}

impl<W: AcousticWave> InflectedWave<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, pitch_ratio: f32, gain: f32) -> Self {
        Self { origin, pitch_ratio, gain }
    }
}

impl<W: AcousticWave> AcousticWave for InflectedWave<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        (self.origin.amplitude_at(t * self.pitch_ratio) * self.gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.02);
        self.origin.thump();
    }
}

/// Acoustic decorator attenuating muddy low-frequency rumble to brighten an underlying waveform.
#[derive(Clone, Copy, Debug)]
pub struct BrightenedWave<W: AcousticWave> {
    origin: W,
    alpha: f32,
    gain: f32,
}

impl<W: AcousticWave> BrightenedWave<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, alpha: f32, gain: f32) -> Self {
        Self { origin, alpha, gain }
    }
}

impl<W: AcousticWave> AcousticWave for BrightenedWave<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let dt = 1.0 / (self.origin.sample_rate() as f32);
        let crisp = self.origin.amplitude_at(t) - self.alpha * self.origin.amplitude_at(t - dt);
        (crisp * self.gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.02);
        self.origin.thump();
    }
}

/// Acoustic decorator overlaying delayed soil-clod and pebble crumble particles atop an underlying waveform.
#[derive(Clone, Copy, Debug)]
pub struct CrumbledWave<W: AcousticWave> {
    origin: W,
    delay_sec: f32,
    crumb_gain: f32,
    grain_seed: u32,
}

impl<W: AcousticWave> CrumbledWave<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W, delay_sec: f32, crumb_gain: f32, grain_seed: u32) -> Self {
        Self { origin, delay_sec, crumb_gain, grain_seed }
    }

    fn clod_sample(&self, local_t: f32) -> f32 {
        let tape = TapeSample::soil_crumble();
        let seed_offset = ((self.grain_seed % 11) as f32) * 0.014;
        let t = seed_offset + local_t * 1.45;
        let dt = 1.0 / (tape.rate() as f32);
        ((tape.sample_at_sec(t) - 0.84 * tape.sample_at_sec(t - dt)) * 2.4).clamp(-1.0, 1.0)
    }
}

impl<W: AcousticWave> AcousticWave for CrumbledWave<W> {
    fn sample_rate(&self) -> u32 {
        self.origin.sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        let base = self.origin.amplitude_at(t);
        if self.crumb_gain <= 0.0 || !(self.delay_sec..self.delay_sec + 0.19).contains(&t) {
            return base;
        }
        let local_t = t - self.delay_sec;
        let u = local_t / 0.19;
        let env = (u * PI).sin();
        let clod = self.clod_sample(local_t);
        (base + env * clod * self.crumb_gain).clamp(-1.0, 1.0)
    }

    fn thump(&self) {
        let _ = self.amplitude_at(0.02);
        self.origin.thump();
    }
}

/// Immutable contour recipe wrapping an origin waveform in `CrumbledWave<InflectedWave<W>>`.
#[derive(Clone, Copy, Debug)]
struct StrokeContour {
    pitch_ratio: f32,
    gain: f32,
    crumb_delay: f32,
    crumb_gain: f32,
}

impl StrokeContour {
    const fn new(pitch_ratio: f32, gain: f32, crumb_delay: f32, crumb_gain: f32) -> Self {
        Self { pitch_ratio, gain, crumb_delay, crumb_gain }
    }

    const fn decorate<W: AcousticWave + Copy>(
        self,
        origin: W,
        grain_seed: u32,
        crumb_scale: f32,
    ) -> CrumbledWave<InflectedWave<W>> {
        CrumbledWave::new(
            InflectedWave::new(origin, self.pitch_ratio, self.gain),
            self.crumb_delay,
            self.crumb_gain * crumb_scale,
            grain_seed,
        )
    }
}

/// Acoustic decorator cycling an underlying excavation waveform across 8 inflected contours (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct CadencedWave<W: AcousticWave + Copy> {
    origin: W,
    cadence: u32,
    slots: &'static [&'static str; DIG_VARIATIONS],
    crumb_scale: f32,
}

impl<W: AcousticWave + Copy> CadencedWave<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        origin: W,
        cadence: u32,
        slots: &'static [&'static str; DIG_VARIATIONS],
        crumb_scale: f32,
    ) -> Self {
        Self { origin, cadence, slots, crumb_scale }
    }

    const fn composed(&self) -> CrumbledWave<InflectedWave<W>> {
        const CONTOURS: [StrokeContour; DIG_VARIATIONS] = [
            StrokeContour::new(1.00, 0.88, 0.095, 0.24),
            StrokeContour::new(0.96, 0.87, 0.108, 0.28),
            StrokeContour::new(1.04, 0.85, 0.088, 0.21),
            StrokeContour::new(0.98, 0.88, 0.114, 0.26),
            StrokeContour::new(1.02, 0.86, 0.098, 0.24),
            StrokeContour::new(0.94, 0.87, 0.120, 0.30),
            StrokeContour::new(1.05, 0.84, 0.092, 0.22),
            StrokeContour::new(0.93, 0.88, 0.110, 0.31),
        ];
        let idx = (self.cadence as usize) % DIG_VARIATIONS;
        let seed = (idx as u32).wrapping_mul(7919).wrapping_add(313);
        CONTOURS[idx].decorate(self.origin, seed, self.crumb_scale)
    }

    /// Encodes a clean 48 kHz 16-bit stereo RIFF WAVE with gentle alternating hand pan.
    pub fn stereo_riff_wave(&self) -> Vec<u8> {
        StereoDigBake::alternating(self.cadence).encode(&self.composed())
    }
}

impl CadencedWave<BrightenedWave<InflectedWave<PalmScrape>>> {
    /// Secondary constructor cycling 4 real bare-hand soil recordings across 8 clean, bright contours without synthetic noise.
    pub const fn palm(cadence: u32) -> Self {
        const PALM_SLOTS: [&str; DIG_VARIATIONS] = [
            "low_cube_palm_dig_v8_0.wav",
            "low_cube_palm_dig_v8_1.wav",
            "low_cube_palm_dig_v8_2.wav",
            "low_cube_palm_dig_v8_3.wav",
            "low_cube_palm_dig_v8_4.wav",
            "low_cube_palm_dig_v8_5.wav",
            "low_cube_palm_dig_v8_6.wav",
            "low_cube_palm_dig_v8_7.wav",
        ];
        let raised = InflectedWave::new(PalmScrape::stroke(cadence as usize), 1.58, 1.0);
        let crisp = BrightenedWave::new(raised, 0.86, 2.85);
        Self::new(crisp, cadence, &PALM_SLOTS, 1.0)
    }
}

impl CadencedWave<StratumGrain<AirflowVortex<VacuumTurbine>>> {
    /// Secondary constructor layering material-focused excavation grain atop a subtle EVA vacuum airflow undertone.
    pub const fn suction_beam_for(timbre: StratumTimbre, cadence: u32) -> Self {
        let vortex = AirflowVortex::new(VacuumTurbine::eva_impeller(), 7.5, 0.24, timbre.noise_seed());
        let grain = StratumGrain::new(vortex, timbre, 0.62, cadence);
        Self::new(grain, cadence, timbre.beam_slots(), 0.0)
    }

    /// Secondary constructor targeting loam/soil material excavation atop the EVA vacuum undertone.
    pub const fn suction_beam(cadence: u32) -> Self {
        Self::suction_beam_for(StratumTimbre::Loam, cadence)
    }
}

impl CadencedWave<IntakeClunk<StratumGrain<AirflowVortex<VacuumTurbine>>>> {
    /// Secondary constructor adding a muted downward pneumatic chute clunk atop material grain when a block cleaves.
    pub const fn suction_gulp_for(timbre: StratumTimbre, cadence: u32) -> Self {
        let vortex = AirflowVortex::new(VacuumTurbine::eva_impeller(), 8.0, 0.26, timbre.noise_seed() + 97);
        let grain = StratumGrain::new(vortex, timbre, 0.66, cadence);
        let clunk = IntakeClunk::new(grain, 0.03, timbre.clunk_hz(), timbre.clunk_gain());
        Self::new(clunk, cadence, timbre.cleave_slots(), 0.0)
    }

    /// Secondary constructor targeting loam/soil cleave intake atop the EVA vacuum undertone.
    pub const fn suction_gulp(cadence: u32) -> Self {
        Self::suction_gulp_for(StratumTimbre::Loam, cadence)
    }
}

impl<W: AcousticWave + Copy> AcousticWave for CadencedWave<W> {
    fn sample_rate(&self) -> u32 {
        self.composed().sample_rate()
    }

    fn amplitude_at(&self, t: f32) -> f32 {
        self.composed().amplitude_at(t)
    }

    fn thump(&self) {
        let idx = (self.cadence as usize) % DIG_VARIATIONS;
        let tag_offset = if self.slots[0].contains("_cleave_") {
            150u8
        } else if self.slots[0].contains("_beam_") {
            100u8
        } else {
            0u8
        };
        DigWaveTrace::new(0).note_variant(tag_offset + (idx as u8));
        if SoundStage::active() {
            static WAVE_BANK: OnceLock<Mutex<Vec<(&'static str, &'static [u8])>>> = OnceLock::new();
            let filename = self.slots[idx];
            let mutex = WAVE_BANK.get_or_init(|| Mutex::new(Vec::with_capacity(16)));
            let mut guard = mutex.lock().expect("dig wave cache poisoned");
            let bytes: &'static [u8] = if let Some(&(_, cached)) = guard.iter().find(|&&(name, _)| name == filename) {
                cached
            } else {
                let leaked: &'static [u8] = Box::leak(self.stereo_riff_wave().into_boxed_slice());
                guard.push((filename, leaked));
                leaked
            };
            drop(guard);
            self.play_cached_wav(bytes, filename);
        } else {
            let _ = self.amplitude_at(0.02);
        }
    }
}
