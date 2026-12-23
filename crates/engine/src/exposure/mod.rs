mod scene;
#[cfg(test)]
mod tests;

pub use self::scene::ScenePhotometry;

use std::time::Instant;
use glam::Vec3;
use crate::lighting::SpotlightBeam;

const SOLAR_PEAK_LUX: f32 = 24.0;
const DAY_SKY_LUX: f32 = 9.0;
const NIGHT_SKY_LUX: f32 = 0.05;
const EMITTER_LUX: f32 = 1.6;
const TARGET_KEY_LUX: f32 = 0.74;
const MIN_EXPOSURE_GAIN: f32 = 0.022;
const MAX_EXPOSURE_GAIN: f32 = 1.15;
const VISOR_BRIGHTEN_RATE: f32 = 4.5;
const VISOR_DARKEN_RATE: f32 = 1.4;

/// Focused photometry contract estimating physical scene irradiance and sky ambient flux.
pub trait OpticPhotometry {
    fn perceived_lux(&self) -> f32;
    fn sky_flux(&self) -> [f32; 3];
}

/// Focused contract converting scene photometry into a display `VisorExposure`.
pub trait ExposureAperture {
    fn expose(&mut self, photometry: &dyn OpticPhotometry) -> VisorExposure;
}

/// Immutable display exposure gain paired with physical `[solar, ambient, emitter]` flux (`2` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisorExposure {
    gain: f32,
    flux: [f32; 3],
}

impl VisorExposure {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(gain: f32, flux: [f32; 3]) -> Self {
        Self { gain, flux }
    }

    /// Calibrated studio/cockpit exposure for HUD overlays, satchel inspection, and phosphor monitors.
    pub const fn cockpit() -> Self {
        Self::new(0.76, [0.66, 0.34, 1.0])
    }

    pub fn from_photometry(photometry: &dyn OpticPhotometry) -> Self {
        let lux = photometry.perceived_lux().max(NIGHT_SKY_LUX);
        let gain = (TARGET_KEY_LUX / lux).clamp(MIN_EXPOSURE_GAIN, MAX_EXPOSURE_GAIN);
        Self::new(gain, photometry.sky_flux())
    }

    pub const fn uniform_vec(self) -> [f32; 4] {
        [self.gain, self.flux[0], self.flux[1], self.flux[2]]
    }

    /// Evaluates the linear-to-sRGB AgX filmic tone curve for a single exposed physical radiance value.
    pub fn filmic_response(self, hdr_radiance: f32) -> f32 {
        let x = (hdr_radiance * self.gain).max(0.0);
        let lin = ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0);
        lin.powf(1.0 / 2.2)
    }
}

/// Base solar & sky photometry derived from sun direction, transmittance, and local zenith (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct SolarPhotometry {
    sun_dir: Vec3,
    up_axis: Vec3,
}

impl SolarPhotometry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(sun_dir: Vec3, up_axis: Vec3) -> Self {
        Self { sun_dir, up_axis }
    }

    fn solar_elevation(&self) -> (f32, f32) {
        let len = self.sun_dir.length();
        let beam = len.clamp(0.25, 1.0);
        let dir = if len > 1e-6 { self.sun_dir / len } else { Vec3::Y };
        let up = self.up_axis.try_normalize().unwrap_or(Vec3::Y);
        (beam, dir.dot(up).clamp(-1.0, 1.0))
    }
}

impl OpticPhotometry for SolarPhotometry {
    fn perceived_lux(&self) -> f32 {
        let (beam, elev) = self.solar_elevation();
        let [solar, ambient, _] = self.sky_flux();
        ambient + solar * beam * elev.max(0.0)
    }

    fn sky_flux(&self) -> [f32; 3] {
        let (beam, elev) = self.solar_elevation();
        let day_k = ((elev + 0.06) / 0.34).clamp(0.0, 1.0);
        let sun_scale = day_k * (0.25 + 0.75 * elev.max(0.0));
        let solar = SOLAR_PEAK_LUX * sun_scale;
        let ambient = NIGHT_SKY_LUX + (DAY_SKY_LUX - NIGHT_SKY_LUX) * day_k * beam;
        [solar, ambient, EMITTER_LUX]
    }
}

/// `OpticPhotometry` decorator guarding against sunlit valley-slope glare at low solar elevations (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct ReliefGlarePhotometry<P> {
    origin: P,
    sun_dir: Vec3,
}

impl<P> ReliefGlarePhotometry<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, sun_dir: Vec3) -> Self {
        Self { origin, sun_dir }
    }
}

impl<P: OpticPhotometry> OpticPhotometry for ReliefGlarePhotometry<P> {
    fn perceived_lux(&self) -> f32 {
        let [solar, ambient, _] = self.origin.sky_flux();
        let beam = self.sun_dir.length().clamp(0.25, 1.0);
        let slope_lux = ambient + solar * beam * 0.65;
        self.origin.perceived_lux().max(slope_lux)
    }

    fn sky_flux(&self) -> [f32; 3] {
        self.origin.sky_flux()
    }
}

/// `OpticPhotometry` decorator attenuating outdoor sunlight inside caves, shafts, and roofed shelters (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct CavityPhotometry<P> {
    origin: P,
    sky_vis: f32,
}

impl<P> CavityPhotometry<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, sky_vis: f32) -> Self {
        Self { origin, sky_vis }
    }
}

impl<P: OpticPhotometry> OpticPhotometry for CavityPhotometry<P> {
    fn perceived_lux(&self) -> f32 {
        let vis = self.sky_vis.clamp(0.0, 1.0);
        (self.origin.perceived_lux() * vis.sqrt()).max(NIGHT_SKY_LUX)
    }

    fn sky_flux(&self) -> [f32; 3] {
        self.origin.sky_flux()
    }
}

/// `OpticPhotometry` decorator adding local artificial emitter luminance (furnaces, beacons) at the viewer (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct GlowPhotometry<P> {
    origin: P,
    local_glow: f32,
}

impl<P> GlowPhotometry<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, local_glow: f32) -> Self {
        Self { origin, local_glow }
    }
}

impl<P: OpticPhotometry> OpticPhotometry for GlowPhotometry<P> {
    fn perceived_lux(&self) -> f32 {
        let emitter_scale = self.origin.sky_flux()[2];
        self.origin.perceived_lux() + self.local_glow.max(0.0) * emitter_scale * 1.4
    }

    fn sky_flux(&self) -> [f32; 3] {
        self.origin.sky_flux()
    }
}

/// `OpticPhotometry` decorator folding nearby helmet spotlight bounce into perceived cave/night luminance (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct BeamPhotometry<P> {
    origin: P,
    beam: SpotlightBeam,
}

impl<P> BeamPhotometry<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, beam: SpotlightBeam) -> Self {
        Self { origin, beam }
    }
}

impl<P: OpticPhotometry> OpticPhotometry for BeamPhotometry<P> {
    fn perceived_lux(&self) -> f32 {
        self.origin.perceived_lux() + self.beam.bounced_lux()
    }

    fn sky_flux(&self) -> [f32; 3] {
        self.origin.sky_flux()
    }
}

/// Zero-state instantaneous camera auto-exposure aperture for Polaroid captures (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct InstantAperture;

impl InstantAperture {
    /// Primary constructor doing nothing except creating the aperture.
    pub const fn new() -> Self {
        Self
    }
}

impl ExposureAperture for InstantAperture {
    fn expose(&mut self, photometry: &dyn OpticPhotometry) -> VisorExposure {
        VisorExposure::from_photometry(photometry)
    }
}

/// Asymmetric EVA helmet-visor & eye adaptation: fast darkening in sunlight, slow dark adaptation (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct AdaptedVisor {
    smoothed_lux: f32,
    last_sample: Instant,
    primed: bool,
}

impl AdaptedVisor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(smoothed_lux: f32, last_sample: Instant, primed: bool) -> Self {
        Self { smoothed_lux, last_sample, primed }
    }

    pub fn awake() -> Self {
        Self::new(DAY_SKY_LUX, Instant::now(), false)
    }

    pub fn adapt_step(&mut self, photometry: &dyn OpticPhotometry, dt_secs: f32) -> VisorExposure {
        let target = photometry.perceived_lux().max(NIGHT_SKY_LUX);
        if !self.primed {
            self.smoothed_lux = target;
            self.primed = true;
        } else {
            let dt = dt_secs.clamp(0.0, 0.25);
            let rate = if target > self.smoothed_lux { VISOR_BRIGHTEN_RATE } else { VISOR_DARKEN_RATE };
            let blend = 1.0 - (-rate * dt).exp();
            self.smoothed_lux += (target - self.smoothed_lux) * blend;
        }
        let gain = (TARGET_KEY_LUX / self.smoothed_lux).clamp(MIN_EXPOSURE_GAIN, MAX_EXPOSURE_GAIN);
        VisorExposure::new(gain, photometry.sky_flux())
    }
}

impl ExposureAperture for AdaptedVisor {
    fn expose(&mut self, photometry: &dyn OpticPhotometry) -> VisorExposure {
        let now = Instant::now();
        let dt = now.saturating_duration_since(self.last_sample).as_secs_f32();
        self.last_sample = now;
        self.adapt_step(photometry, dt)
    }
}
