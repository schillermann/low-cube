use glam::Vec3;

/// Immutable two-tick position span enabling sub-tick visual interpolation with zero causal drift.
#[derive(Clone, Copy, Debug)]
pub struct BodySpan {
    prior: Vec3,
    current: Vec3,
    blend: f32,
}

impl BodySpan {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(prior: Vec3, current: Vec3, blend: f32) -> Self {
        Self { prior, current, blend }
    }

    /// Secondary constructor anchoring both endpoints at `point` without interpolation offset.
    pub const fn anchored(point: Vec3) -> Self {
        Self::new(point, point, 1.0)
    }

    pub const fn current(self) -> Vec3 {
        self.current
    }

    pub const fn settled(self) -> Self {
        Self::anchored(self.current)
    }

    pub const fn advanced(self, next: Vec3) -> Self {
        Self::new(self.current, next, 1.0)
    }

    pub const fn blended(self, alpha: f32) -> Self {
        Self::new(self.prior, self.current, alpha.clamp(0.0, 1.0))
    }

    pub fn visual(self) -> Vec3 {
        self.prior.lerp(self.current, self.blend)
    }

    pub fn sector_stamp(self) -> (u8, i32, i32, i32) {
        let p = self.current;
        (
            world::ClimateZone::dominant(p).index() as u8,
            ((p.x * 0.125).floor() as i32) * 16,
            ((p.y * 0.125).floor() as i32) * 16,
            ((p.z * 0.125).floor() as i32) * 16,
        )
    }

    pub fn landed_on(world: &dyn world::PlanetaryWorld) -> Self {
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
            Self::anchored(world.constrain_to_surface(rec.position(), 1.0))
        } else {
            Self::spawned_on(world)
        }
    }

    pub fn spawned_on(world: &dyn world::PlanetaryWorld) -> Self {
        Self::respawned_on(world, world::CrewBerthAnchor::unbound())
    }

    /// Resolves respawn via `BerthArrivalSites` (optional bound `CrewBerth` if intact, otherwise Earth spawn block).
    pub fn respawned_on(world: &dyn world::PlanetaryWorld, anchor: world::CrewBerthAnchor) -> Self {
        use world::{ArrivalSites as _, BerthArrivalSites};
        let mut sites = Vec::new();
        BerthArrivalSites::for_anchor(anchor).collect_sites(world, &mut sites);
        let spawn = if let Some(&(site_pos, site_up)) = sites.first().filter(|_| anchor.bound()) {
            let up = site_up.normalize_or(world.surface_up_at(site_pos));
            let target = site_pos + up;
            let surface = world.constrain_to_surface(target, 1.0);
            if (surface - target).dot(up) > 0.0 { surface } else { target }
        } else if let Some(beacon) = world.assigned_spawn_point() {
            let up = world.surface_up_at(beacon);
            let surface = world.constrain_to_surface(beacon, 1.0);
            if (surface - beacon).dot(up) > 0.0 {
                surface
            } else {
                beacon
            }
        } else {
            let probe_y = world
                .celestial_atlas()
                .ephemeris()
                .map_or(16.0, |e| e.proportions().earth_half())
                + 8.0;
            world.constrain_to_surface(Vec3::new(-0.25, probe_y, -0.25), 1.0)
        };
        Self::anchored(spawn)
    }
}
