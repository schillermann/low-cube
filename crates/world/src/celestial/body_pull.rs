use glam::DVec3;
use crate::{BeveledGravity, GravityField};
use super::ZoneGravity;

/// Narrow 1-method contract computing a single celestial body's gravitational acceleration (`m/s²`).
pub(super) trait BodyPull {
    fn accel(&self) -> DVec3;
}

/// Leaf `BodyPull` computing exact spherical `GM / r²` Newtonian gravitation (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SphericalPull {
    rel: DVec3,
    half: f64,
    gm: f64,
}

impl SphericalPull {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(rel: DVec3, half: f64, gm: f64) -> Self {
        Self { rel, half, gm }
    }
}

impl BodyPull for SphericalPull {
    fn accel(&self) -> DVec3 {
        let dist_sq = self.rel.length_squared().max(self.half * self.half);
        let dist = dist_sq.sqrt();
        if dist <= 1e-4 {
            return DVec3::ZERO;
        }
        -self.rel * (self.gm / (dist_sq * dist))
    }
}

/// `BodyPull` decorator applying cubic `BeveledGravity` near a landable crust and blending smoothly into orbital `SphericalPull` (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CubicCrustPull<P> {
    origin: P,
    rel: DVec3,
    half: f64,
    surface_g: f64,
}

impl<P> CubicCrustPull<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: P, rel: DVec3, half: f64, surface_g: f64) -> Self {
        Self { origin, rel, half, surface_g }
    }

    fn band_bounds(&self) -> (f64, f64) {
        let knee = (self.half * 0.35).clamp(4.0, 24.0);
        (self.half + knee, self.half + knee * 2.5)
    }

    fn crust_direction(&self) -> DVec3 {
        let bevel = BeveledGravity::decorating(ZoneGravity::new(), self.half as f32, 1.0);
        bevel.pull_direction_at(self.rel.as_vec3()).as_dvec3().normalize_or_zero()
    }
}

impl<P: BodyPull> BodyPull for CubicCrustPull<P> {
    fn accel(&self) -> DVec3 {
        let cheb = self.rel.abs().max_element();
        let (inner, outer) = self.band_bounds();
        if cheb >= outer {
            return self.origin.accel();
        }
        let crust_dir = self.crust_direction();
        if cheb <= inner {
            return crust_dir * self.surface_g;
        }
        let t = ((cheb - inner) / (outer - inner)).clamp(0.0, 1.0);
        let weight = t * t * (3.0 - 2.0 * t);
        let orbital = self.origin.accel();
        let orb_mag = orbital.length();
        if orb_mag <= 1e-12 {
            return crust_dir * (self.surface_g * (1.0 - weight));
        }
        let blended_dir = (crust_dir * (1.0 - weight) + (orbital / orb_mag) * weight).normalize_or_zero();
        let blended_mag = self.surface_g * (1.0 - weight) + orb_mag * weight;
        blended_dir * blended_mag
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use super::{BodyPull, CubicCrustPull, SphericalPull};

    #[test]
    fn off_center_cube_face_pull_is_strictly_face_normal() {
        let half = 64.0;
        let g = 9.81;
        let gm = g * half * half;
        for rel in [DVec3::new(-2.13, 64.0, 0.07), DVec3::new(32.0, 64.0, -18.0)] {
            let pull = CubicCrustPull::new(SphericalPull::new(rel, half, gm), rel, half, g).accel();
            assert!(
                pull.x.abs() < 1e-5 && pull.z.abs() < 1e-5 && (pull.y + g).abs() < 1e-4,
                "Off-center cube face pull must be strictly perpendicular to face, got {pull:?}"
            );
        }
    }

    #[test]
    fn cube_corner_retains_full_surface_gravity() {
        let half = 64.0;
        let g = 9.81;
        let gm = g * half * half;
        let corner = DVec3::new(64.0, 64.0, 64.0);
        let pull = CubicCrustPull::new(SphericalPull::new(corner, half, gm), corner, half, g).accel();
        assert!(
            (pull.length() - g).abs() < 1e-3,
            "Cube corner must retain full surface gravity {g}, got {}",
            pull.length()
        );
    }

    #[test]
    fn crust_pull_blends_continuously_into_spherical_orbit() {
        let half = 64.0;
        let g = 9.81;
        let gm = g * half * half;
        let mut prev = CubicCrustPull::new(
            SphericalPull::new(DVec3::new(32.0, 86.0, 0.0), half, gm),
            DVec3::new(32.0, 86.0, 0.0),
            half,
            g,
        )
        .accel();
        for step in 1..=40 {
            let y = 86.0 + (step as f64) * 1.0;
            let rel = DVec3::new(32.0, y, 0.0);
            let cur = CubicCrustPull::new(SphericalPull::new(rel, half, gm), rel, half, g).accel();
            assert!(
                (cur - prev).length() < 0.35,
                "Gravity transition must be smooth with no step jump at y={y}: {prev:?} -> {cur:?}"
            );
            prev = cur;
        }
        let far = DVec3::new(32.0, 140.0, 0.0);
        let orb = SphericalPull::new(far, half, gm).accel();
        let blended = CubicCrustPull::new(SphericalPull::new(far, half, gm), far, half, g).accel();
        assert!((blended - orb).length() < 1e-9, "Beyond outer band must equal exact SphericalPull");
    }
}
