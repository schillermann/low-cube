use glam::Vec3;
use crate::lighting::SpotlightBeam;
use super::{
    BeamPhotometry, CavityPhotometry, GlowPhotometry, OpticPhotometry, ReliefGlarePhotometry,
    SolarPhotometry,
};

#[derive(Clone, Copy, Debug)]
struct SkyPhotometry {
    origin: CavityPhotometry<ReliefGlarePhotometry<SolarPhotometry>>,
}

impl SkyPhotometry {
    const fn new(origin: CavityPhotometry<ReliefGlarePhotometry<SolarPhotometry>>) -> Self {
        Self { origin }
    }

    const fn from_sky(sun_dir: Vec3, up_axis: Vec3, sky_fraction: f32) -> Self {
        let glare = ReliefGlarePhotometry::new(SolarPhotometry::new(sun_dir, up_axis), sun_dir);
        Self::new(CavityPhotometry::new(glare, sky_fraction))
    }
}

impl OpticPhotometry for SkyPhotometry {
    fn perceived_lux(&self) -> f32 {
        self.origin.perceived_lux()
    }

    fn sky_flux(&self) -> [f32; 3] {
        self.origin.sky_flux()
    }
}

/// Domain envelope combining solar, relief-glare, cavity, glow, and spotlight photometry (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct ScenePhotometry {
    origin: BeamPhotometry<GlowPhotometry<SkyPhotometry>>,
}

impl ScenePhotometry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: BeamPhotometry<GlowPhotometry<SkyPhotometry>>) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling full scene irradiance photometry for one rendered frame.
    pub const fn from_frame(
        (sun_dir, up_axis): (Vec3, Vec3),
        (sky_fraction, glow_intensity): (f32, f32),
        beam: SpotlightBeam,
    ) -> Self {
        let sky = SkyPhotometry::from_sky(sun_dir, up_axis, sky_fraction);
        Self::new(BeamPhotometry::new(GlowPhotometry::new(sky, glow_intensity), beam))
    }
}

impl OpticPhotometry for ScenePhotometry {
    fn perceived_lux(&self) -> f32 {
        self.origin.perceived_lux()
    }

    fn sky_flux(&self) -> [f32; 3] {
        self.origin.sky_flux()
    }
}
