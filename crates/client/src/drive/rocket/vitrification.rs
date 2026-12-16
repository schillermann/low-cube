use glam::Vec3;
use world::{BlockMedium, BlockMold, PlanetaryWorld};

/// Focused 1-method contract applying thermal exhaust vitrification to a planetary surface probe.
pub(super) trait SurfaceScorch {
    fn scorch(&self, probe: Vec3, surface_up: Vec3, tangent: Vec3, world: &mut dyn PlanetaryWorld) -> bool;
}

/// Origin `SurfaceScorch` melting the top natural ground block in-place into flush `VitrifiedBasalt` (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct InPlaceVitrification;

impl InPlaceVitrification {
    /// Primary constructor initializing the in-place thermal vitrification origin.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl SurfaceScorch for InPlaceVitrification {
    fn scorch(&self, probe: Vec3, surface_up: Vec3, tangent: Vec3, world: &mut dyn PlanetaryWorld) -> bool {
        let eye = probe + surface_up * 0.85;
        let down = -surface_up;
        if world.harvest_surface(eye, down).is_none() {
            return false;
        }
        let mold = BlockMold::cube().in_medium(BlockMedium::VitrifiedBasalt);
        world.place_molded_surface_block(eye, down, probe + tangent * 2.5, mold)
    }
}

/// `SurfaceScorch` decorator shielding refractory launchpads (`CarbonSilicate`, `TitaniumHull`, `VitrifiedBasalt`, landmarks) (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct RefractoryPadGuard<S> {
    inner: S,
}

impl<S> RefractoryPadGuard<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: S) -> Self {
        Self { inner }
    }

    fn shields(&self, medium: BlockMedium) -> bool {
        medium.thermal_shielded()
            || medium.aerospace_hull()
            || medium.indestructible()
            || matches!(
                medium,
                BlockMedium::VitrifiedBasalt
                    | BlockMedium::CantileverRig
                    | BlockMedium::SpawnStone
                    | BlockMedium::LaserBeacon
                    | BlockMedium::BlackBoxPod
            )
    }
}

impl<S: SurfaceScorch> SurfaceScorch for RefractoryPadGuard<S> {
    fn scorch(&self, probe: Vec3, surface_up: Vec3, tangent: Vec3, world: &mut dyn PlanetaryWorld) -> bool {
        let eye = probe + surface_up * 0.85;
        let Some(medium) = world.aimed_surface_medium(eye, -surface_up) else {
            return false;
        };
        if self.shields(medium) {
            return false;
        }
        self.inner.scorch(probe, surface_up, tangent, world)
    }
}

/// `SurfaceScorch` decorator sweeping the planar exhaust footprint beneath a `FusionTorch` bell (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct BlastFootprint<S> {
    inner: S,
}

impl<S> BlastFootprint<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: S) -> Self {
        Self { inner }
    }
}

impl<S: SurfaceScorch> SurfaceScorch for BlastFootprint<S> {
    fn scorch(&self, probe: Vec3, surface_up: Vec3, tangent: Vec3, world: &mut dyn PlanetaryWorld) -> bool {
        let bitangent = surface_up.cross(tangent).normalize_or_zero();
        for offset in [
            Vec3::ZERO,
            tangent * 0.5,
            -tangent * 0.5,
            bitangent * 0.5,
            -bitangent * 0.5,
        ] {
            if self.inner.scorch(probe + offset, surface_up, tangent, world) {
                return true;
            }
        }
        false
    }
}
