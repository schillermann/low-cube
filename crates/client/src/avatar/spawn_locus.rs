use glam::Vec3;
use world::{ArrivalSites as _, PlanetaryWorld, PrioritizedArrivalSites};

/// Polymorphic spawn coordinate contract resolved against a `PlanetaryWorld`.
pub(super) trait SpawnLocus {
    fn locate(&self, world: &dyn PlanetaryWorld) -> Vec3;
}

/// Leaf `SpawnLocus` resolving Earth's temperate surface crown when no plinth exists (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SurfaceCrown;

impl SurfaceCrown {
    /// Primary constructor doing nothing except returning the leaf locus.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl SpawnLocus for SurfaceCrown {
    fn locate(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        let probe_y = world
            .celestial_atlas()
            .ephemeris()
            .map_or(16.0, |e| e.proportions().earth_half())
            + 8.0;
        world.constrain_to_surface(Vec3::new(-0.25, probe_y, -0.25), 1.0)
    }
}

/// `SpawnLocus` decorator resolving Earth's prioritized sanctuary plinth (`SpawnStone` over `OriginStone`) (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct SanctuaryPlinth<L> {
    fallback: L,
}

impl<L> SanctuaryPlinth<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(fallback: L) -> Self {
        Self { fallback }
    }
}

impl<L: SpawnLocus> SpawnLocus for SanctuaryPlinth<L> {
    fn locate(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        let mut sites = Vec::new();
        PrioritizedArrivalSites::sanctuary().collect_sites(world, &mut sites);
        if let Some(&(pos, up)) = sites.first() {
            pos + up.normalize_or(Vec3::Y)
        } else {
            self.fallback.locate(world)
        }
    }
}

/// `SpawnLocus` decorator preferring the world's assigned spawn beacon over `fallback` (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct AssignedSpawn<L> {
    fallback: L,
}

impl<L> AssignedSpawn<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(fallback: L) -> Self {
        Self { fallback }
    }
}

impl<L: SpawnLocus> SpawnLocus for AssignedSpawn<L> {
    fn locate(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        world
            .assigned_spawn_point()
            .unwrap_or_else(|| self.fallback.locate(world))
    }
}

/// `SpawnLocus` decorator lifting any resolved spawn coordinate above local terrain obstruction (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct SurfaceGrounded<L> {
    origin: L,
}

impl<L> SurfaceGrounded<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L) -> Self {
        Self { origin }
    }
}

/// Domain envelope concealing the sanctuary spawn resolution chain (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct SanctuarySpawn {
    origin: SurfaceGrounded<AssignedSpawn<SanctuaryPlinth<SurfaceCrown>>>,
}

impl SanctuarySpawn {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: SurfaceGrounded<AssignedSpawn<SanctuaryPlinth<SurfaceCrown>>>) -> Self {
        Self { origin }
    }

    /// Secondary constructor grounding assigned beacons, sanctuary plinths, and crown fallback.
    pub(super) const fn assembled() -> Self {
        Self::new(SurfaceGrounded::new(AssignedSpawn::new(SanctuaryPlinth::new(
            SurfaceCrown::new(),
        ))))
    }
}

impl SpawnLocus for SanctuarySpawn {
    fn locate(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        self.origin.locate(world)
    }
}

impl<L: SpawnLocus> SpawnLocus for SurfaceGrounded<L> {
    fn locate(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        let candidate = self.origin.locate(world);
        let up = world.surface_up_at(candidate);
        let surface = world.constrain_to_surface(candidate, 1.0);
        if (surface - candidate).dot(up) > 0.0 {
            surface
        } else {
            candidate
        }
    }
}

/// `SpawnLocus` decorator resuming a persisted survivor coordinate before falling back to `fallback` (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct RestoredSurvivor<L> {
    fallback: L,
}

impl<L> RestoredSurvivor<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(fallback: L) -> Self {
        Self { fallback }
    }
}

impl<L: SpawnLocus> SpawnLocus for RestoredSurvivor<L> {
    fn locate(&self, world: &dyn PlanetaryWorld) -> Vec3 {
        let half = world
            .celestial_atlas()
            .ephemeris()
            .map_or(16.0, |e| e.proportions().earth_half());
        if let Some(rec) = world
            .assigned_survivor()
            .and_then(|w| w.restored_record())
            .filter(|r| {
                !(r.frame().earth_centered()
                    && r.position().x == 0.0
                    && r.position().z == 0.0
                    && (r.position().y - half).abs() < 0.05)
            })
        {
            world.constrain_to_surface(rec.position(), 1.0)
        } else {
            self.fallback.locate(world)
        }
    }
}
