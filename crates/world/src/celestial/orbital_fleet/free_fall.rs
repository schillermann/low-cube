use glam::Vec3;
use crate::GridFleet;

/// Stack-allocated snapshot of `OrbitalAnchor` station centers for zero-allocation 6-DOF ticks (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct AnchorSpan {
    centers: [Vec3; 4],
    count: usize,
}

impl AnchorSpan {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(centers: [Vec3; 4], count: usize) -> Self {
        Self { centers, count }
    }

    pub(super) fn from_fleet(fleet: &GridFleet) -> Self {
        let mut centers = [Vec3::ZERO; 4];
        let mut count = 0;
        for body in fleet.bodies() {
            if body.mooring().anchored_in_orbit() && count < centers.len() {
                centers[count] = body.pose().origin();
                count += 1;
            }
        }
        Self::new(centers, count)
    }

    pub(super) fn origins(&self) -> &[Vec3] {
        &self.centers[..self.count]
    }
}

/// Co-moving orbital free-fall envelope attenuating planetary gravity to `0.0g` around `OrbitalAnchor` stations (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct FreeFallZone {
    inner_radius: f32,
    outer_radius: f32,
}

impl FreeFallZone {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner_radius: f32, outer_radius: f32) -> Self {
        Self { inner_radius, outer_radius }
    }

    pub const fn orbital_hub() -> Self {
        Self::new(72.0, 96.0)
    }

    pub const fn compact_orbit() -> Self {
        Self::new(44.0, 56.0)
    }

    pub const fn for_station_origin(station_center: Vec3) -> Self {
        let dist_sq = station_center.x * station_center.x
            + station_center.y * station_center.y
            + station_center.z * station_center.z;
        if dist_sq >= 128.0 * 128.0 {
            Self::orbital_hub()
        } else {
            Self::compact_orbit()
        }
    }

    pub fn attenuate_fleet(self, fleet: &GridFleet, position: Vec3, raw_pull: Vec3) -> Vec3 {
        if raw_pull.length_squared() <= 1e-12 {
            return raw_pull;
        }
        let mut scale = 1.0_f32;
        for body in fleet.bodies() {
            if !body.mooring().anchored_in_orbit() {
                continue;
            }
            let factor = self.factor_at(position, body.pose().origin());
            if factor <= 0.0 {
                return Vec3::ZERO;
            }
            scale = scale.min(factor);
        }
        raw_pull * scale
    }

    pub(super) fn attenuate_anchors(self, anchors: &AnchorSpan, position: Vec3, raw_pull: Vec3) -> Vec3 {
        if raw_pull.length_squared() <= 1e-12 {
            return raw_pull;
        }
        let mut scale = 1.0_f32;
        for &center in anchors.origins() {
            let factor = self.factor_at(position, center);
            if factor <= 0.0 {
                return Vec3::ZERO;
            }
            scale = scale.min(factor);
        }
        raw_pull * scale
    }

    fn factor_at(self, position: Vec3, center: Vec3) -> f32 {
        let dist_sq = (position - center).length_squared();
        if dist_sq <= self.inner_radius * self.inner_radius {
            return 0.0;
        }
        if dist_sq >= self.outer_radius * self.outer_radius {
            return 1.0;
        }
        let span = (self.outer_radius - self.inner_radius).max(1e-3);
        let t = ((dist_sq.sqrt() - self.inner_radius) / span).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::{CelestialSystem, SolarProportions};

    #[test]
    fn leo_station_free_fall_zone_zeroes_earth_pull_around_station_while_preserving_surface_gravity() {
        let props = SolarProportions::true_scale(128);
        let world = CelestialSystem::barren_heliosphere(props, 1.0);
        let station = CelestialSystem::leo_station_center(props.earth_blocks());
        let eva_spot = station + Vec3::new(0.0, 4.0, -28.0);
        assert_eq!(
            world.apply_pull(eva_spot, 1.0),
            Vec3::ZERO,
            "EVA spacewalk beside UNN LEO-01 must experience exact 0.0g free-fall"
        );
        assert_eq!(
            world.apply_pull(station + Vec3::new(60.0, 0.0, 0.0), 1.0),
            Vec3::ZERO,
            "Approach corridor 60m off station center must remain weightless"
        );

        let mid_blend = world.apply_pull(station + Vec3::new(0.0, 84.0, 0.0), 1.0).length();
        let outer_pull = world.apply_pull(station + Vec3::new(0.0, 110.0, 0.0), 1.0).length();
        assert!(
            mid_blend > 0.0 && mid_blend < outer_pull,
            "Gravity must transition smoothly across the outer free-fall corridor (mid={mid_blend:.4}, outer={outer_pull:.4})"
        );

        let surface_g = world.apply_pull(Vec3::new(0.0, 64.0, 0.0), 1.0).length();
        assert!(
            (surface_g - 9.81).abs() < 0.05,
            "Earth surface gravity directly below LEO station must remain 9.81 m/s^2 (got {surface_g:.3})"
        );
    }

    #[test]
    fn compact_test_world_preserves_full_surface_gravity_beneath_leo_station() {
        let props = SolarProportions::true_scale(32);
        let world = CelestialSystem::barren_heliosphere(props, 1.0);
        let station = CelestialSystem::leo_station_center(props.earth_blocks());
        assert_eq!(world.apply_pull(station + Vec3::new(0.0, 4.0, -20.0), 1.0), Vec3::ZERO);
        let surface_g = world.apply_pull(Vec3::new(0.0, 16.0, 0.0), 1.0).length();
        assert!(
            (surface_g - 9.81).abs() < 0.05,
            "Compact 32-block Earth surface must retain full 9.81 m/s^2 gravity (got {surface_g:.3})"
        );
    }
}
