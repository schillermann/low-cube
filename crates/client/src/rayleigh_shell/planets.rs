use glam::Vec3;
use engine::GraphicPipeline;
use world::{ApexSpin, BodyId, CelestialAtlas, PlanetarySpin};
use super::catalog::{
    AirCatalog, NearestEnvelope, ShellHorizon, SolarAirCatalog, TroposphereEnvelope,
};
use super::{AtmosphericEnvelope, AtmosphericShell};

/// Focused contract synchronizing projected planetary ephemeris state into a `GraphicPipeline`.
pub trait EphemerisSync {
    fn sync_pipeline(&self, pipeline: &dyn GraphicPipeline);
}

/// Focused contract projecting a `CelestialAtlas` around a viewer position into `FirmamentPlanets`.
pub trait SkyProjection {
    fn project_from(&self, viewer: Vec3) -> FirmamentPlanets;
}

/// Real-time planet/solar directions `[MERCURY..NEPTUNE, SOL]`, eclipse shadow, and `AtmosphericShell`.
#[derive(Clone, Copy, Debug)]
pub struct FirmamentPlanets {
    planet_cubes: [[f32; 4]; 8],
    occluder: [f32; 4],
    atmosphere: AtmosphericShell,
}

impl FirmamentPlanets {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        planet_cubes: [[f32; 4]; 8],
        occluder: [f32; 4],
        atmosphere: AtmosphericShell,
    ) -> Self {
        Self { planet_cubes, occluder, atmosphere }
    }

    pub const fn absent() -> Self {
        Self::new([[0.0; 4]; 8], [0.0; 4], AtmosphericShell::vacuum())
    }

    pub fn with_overcast(self, overcast: f32) -> Self {
        let clamped = overcast.clamp(0.0, 1.0);
        let beam = (1.0 - 0.64 * clamped).clamp(0.32, 1.0);
        let mut cubes = self.planet_cubes;
        let raw_sun = Vec3::new(cubes[7][0], cubes[7][1], cubes[7][2]);
        if raw_sun.length_squared() > 1e-6 {
            let scaled = raw_sun.normalize() * beam;
            cubes[7] = [scaled.x, scaled.y, scaled.z, cubes[7][3]];
        }
        Self::new(cubes, self.occluder, self.atmosphere.darkened(clamped))
    }

    #[cfg(test)]
    pub fn transfer<R>(self, sink: impl FnOnce(&[[f32; 4]; 8], [f32; 4]) -> R) -> R {
        sink(&self.planet_cubes, self.occluder)
    }

    #[cfg(test)]
    pub fn sky_illumination(self, sun_dir: Vec3) -> (Vec3, glam::Vec4, f32) {
        self.atmosphere.sky_illumination(sun_dir)
    }
}

impl EphemerisSync for FirmamentPlanets {
    fn sync_pipeline(&self, pipeline: &dyn GraphicPipeline) {
        self.atmosphere.transfer_shell_quad(|quad| {
            pipeline.sync_ephemeris(&self.planet_cubes, self.occluder, quad);
        });
    }
}

/// Ephemeris sky projector resolving planetary cubes, solar eclipse shadow, and nearest `AtmosphericShell`.
#[derive(Clone, Copy, Debug)]
pub struct AtlasSkyProjection<C> {
    atlas: CelestialAtlas,
    catalog: C,
}

impl<C> AtlasSkyProjection<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(atlas: CelestialAtlas, catalog: C) -> Self {
        Self { atlas, catalog }
    }
}

impl AtlasSkyProjection<TroposphereEnvelope<SolarAirCatalog>> {
    /// Secondary constructor pairing `atlas` with `TroposphereEnvelope(SolarAirCatalog)`.
    pub const fn solar(atlas: CelestialAtlas) -> Self {
        Self::new(atlas, TroposphereEnvelope::new(SolarAirCatalog::new()))
    }
}

impl<C: AirCatalog> SkyProjection for AtlasSkyProjection<C> {
    fn project_from(&self, viewer: Vec3) -> FirmamentPlanets {
        let Some(eph) = self.atlas.ephemeris() else {
            return FirmamentPlanets::absent();
        };
        let viewer_d = viewer.as_dvec3();
        let snaps = eph.snapshot_all(0.0);
        let apparent_sun =
            ApexSpin::from_ephemeris(eph).apparent_sun_center(snaps[0].center(), viewer_d);
        let to_sun = apparent_sun - viewer_d;
        let sun_dist = to_sun.length().max(1.0);
        let sun_dir = (to_sun / sun_dist).as_vec3();
        let sun_half_ang = ((snaps[0].half_size() / sun_dist) as f32).clamp(0.0008, 0.55);

        let order = [
            BodyId::MERCURY,
            BodyId::VENUS,
            BodyId::MARS,
            BodyId::JUPITER,
            BodyId::SATURN,
            BodyId::URANUS,
            BodyId::NEPTUNE,
        ];
        let mut cubes = [[0.0_f32; 4]; 8];
        for (slot, target_id) in order.into_iter().enumerate() {
            if let Some(s) = snaps.iter().find(|b| b.id() == target_id) {
                let rel = s.center() - viewer_d;
                let dist = rel.length().max(1.0);
                let dir = (rel / dist).as_vec3();
                cubes[slot] = [dir.x, dir.y, dir.z, ((s.half_size() / dist) as f32).clamp(0.00002, 0.45)];
            }
        }
        cubes[7] = [sun_dir.x, sun_dir.y, sun_dir.z, sun_half_ang];

        let mut best_occ = (-2.0_f32, [0.0_f32; 4]);
        for s in snaps.iter().skip(1) {
            let rel = s.center() - viewer_d;
            let dist = rel.length();
            if dist <= s.half_size() * 1.05 || dist >= sun_dist * 0.98 {
                continue;
            }
            let dir = (rel / dist).as_vec3();
            let align = dir.dot(sun_dir);
            if align > best_occ.0 {
                best_occ = (align, [dir.x, dir.y, dir.z, ((s.half_size() / dist) as f32).clamp(0.0005, 0.55)]);
            }
        }
        FirmamentPlanets::new(
            cubes,
            best_occ.1,
            NearestEnvelope::new(self.catalog).nearest_shell(&snaps, viewer_d),
        )
    }
}

/// `SkyProjection` decorator darkening terrestrial `AtmosphericShell` optics beneath rain clouds (`<= 4` fields).
#[derive(Clone, Copy, Debug)]
pub struct StormDarkenedProjection<P> {
    origin: P,
    atlas: CelestialAtlas,
}

impl<P> StormDarkenedProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, atlas: CelestialAtlas) -> Self {
        Self { origin, atlas }
    }
}

/// Domain envelope concealing the solar catalog, troposphere, atlas, and storm-darkened sky projection (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct SolarSkyProjection {
    origin: StormDarkenedProjection<AtlasSkyProjection<TroposphereEnvelope<SolarAirCatalog>>>,
}

impl SolarSkyProjection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        origin: StormDarkenedProjection<AtlasSkyProjection<TroposphereEnvelope<SolarAirCatalog>>>,
    ) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling live storm-darkened solar projection for `atlas`.
    pub const fn from_atlas(atlas: CelestialAtlas) -> Self {
        Self::new(StormDarkenedProjection::new(AtlasSkyProjection::solar(atlas), atlas))
    }
}

impl SkyProjection for SolarSkyProjection {
    fn project_from(&self, viewer: Vec3) -> FirmamentPlanets {
        self.origin.project_from(viewer)
    }
}

impl<P: SkyProjection> SkyProjection for StormDarkenedProjection<P> {
    fn project_from(&self, viewer: Vec3) -> FirmamentPlanets {
        let base = self.origin.project_from(viewer);
        let Some(eph) = self.atlas.ephemeris() else {
            return base;
        };
        if !eph.frame().earth_centered() {
            return base;
        }
        use world::PlanetaryWeather as _;
        let deck = world::TroposphereDeck::new(eph.proportions().earth_half(), eph.epoch_secs() as f32);
        base.with_overcast(deck.overcast_at(viewer))
    }
}
