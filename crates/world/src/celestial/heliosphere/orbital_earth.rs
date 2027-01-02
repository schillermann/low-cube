use glam::Vec3;
use crate::relief::ReliefPalette;
use crate::{ClimateZone, CosmicPos, MeshTarget, Quad};
use super::super::ephemeris::BodySnapshot;
use super::super::spin::{ApexSpin, PlanetarySpin};

const COSMIC_HORIZON: f64 = 2.0e6;
const PRIMARY_FACE_CELLS: usize = 24;
const FLANK_FACE_CELLS: usize = 10;
const NIGHT_LIGHT_AMBER: Vec3 = Vec3::new(1.00, 0.78, 0.36);

/// Sculpted low-poly orbital Earth shell rendering 3D biome relief and real night-side lights (`4` fields).
#[derive(Clone, Copy)]
pub(super) struct OrbitalEarthShell {
    snap: BodySnapshot,
    spin: ApexSpin,
    sun_dir: Vec3,
    earth_centered: bool,
}

impl OrbitalEarthShell {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        snap: BodySnapshot,
        spin: ApexSpin,
        sun_dir: Vec3,
        earth_centered: bool,
    ) -> Self {
        Self { snap, spin, sun_dir, earth_centered }
    }

    /// Distance from Earth's center below which full voxel terrain, flora, and surface craft are streamed.
    pub(super) const fn voxel_handoff(home_half: f32) -> f32 {
        let alt = if home_half >= 32.0 { 96.0 } else { 48.0 };
        home_half + alt
    }

    pub(super) fn emit(
        self,
        viewer: Vec3,
        voxel_active: bool,
        light_sites: &[(Vec3, Vec3)],
        target: &mut dyn MeshTarget,
    ) {
        let viewer_cosmic = CosmicPos::from_vec3(viewer);
        let rel_d = self.snap.cosmic_locus().relative_dvec3(viewer_cosmic);
        let dist = rel_d.length();
        let half_real = self.snap.half_size();
        if voxel_active || dist <= half_real * 1.02 {
            return;
        }
        let k = (COSMIC_HORIZON / dist).min(1.0);
        let center = viewer + (rel_d * k).as_vec3();
        let h = ((half_real * k) as f32).max(0.05);
        let orbital_relief = dist <= half_real * 40.0;
        let to_viewer = (viewer - center).normalize_or_zero();
        for zone in ClimateZone::all() {
            let (n, u, v) = self.posed_axes(zone, h, orbital_relief);
            let fc = center + n * h;
            if (fc - viewer).dot(n) >= 0.0 {
                continue;
            }
            if orbital_relief {
                let cells = if n.dot(to_viewer) > 0.55 { PRIMARY_FACE_CELLS } else { FLANK_FACE_CELLS };
                self.emit_sculpted_face(zone, fc, (n, u, v), h, cells, target);
            } else {
                let col = ReliefPalette::for_zone(zone).inspect_surface(|s| s);
                target.push_quad(Quad::glowing(
                    fc - u - v, fc + u - v, fc + u + v, fc - u + v, n, col, 0.24,
                ));
            }
        }
        if orbital_relief && !light_sites.is_empty() {
            self.emit_real_night_lights(viewer, center, h, half_real as f32, light_sites, target);
        }
    }

    fn posed_axes(self, zone: ClimateZone, h: f32, corotating: bool) -> (Vec3, Vec3, Vec3) {
        if self.earth_centered && corotating {
            (zone.normal(), zone.tangent() * h, zone.bitangent() * h)
        } else {
            (
                self.spin.pose_distant_earth(zone.normal()),
                self.spin.pose_distant_earth(zone.tangent()) * h,
                self.spin.pose_distant_earth(zone.bitangent()) * h,
            )
        }
    }

    fn emit_sculpted_face(
        self,
        zone: ClimateZone,
        fc: Vec3,
        (n, u, v): (Vec3, Vec3, Vec3),
        h: f32,
        cells: usize,
        target: &mut dyn MeshTarget,
    ) {
        let base_land = ReliefPalette::for_zone(zone).inspect_surface(|s| s);
        let rock_tint = Vec3::new(0.46, 0.44, 0.41);
        let peak_tint = Vec3::new(0.84, 0.86, 0.90);
        let step = 2.0 / (cells as f32);
        let relief_amp = h * 0.065;
        let face_code = zone.index() as u32;
        for gx in 0..cells {
            let x0 = -1.0 + (gx as f32) * step;
            let x1 = x0 + step;
            for gz in 0..cells {
                let z0 = -1.0 + (gz as f32) * step;
                let z1 = z0 + step;
                let h00 = Self::smooth_relief(face_code, x0, z0);
                let h10 = Self::smooth_relief(face_code, x1, z0);
                let h11 = Self::smooth_relief(face_code, x1, z1);
                let h01 = Self::smooth_relief(face_code, x0, z1);
                let p00 = fc + u * x0 + v * z0 + n * (h00 * relief_amp);
                let p10 = fc + u * x1 + v * z0 + n * (h10 * relief_amp);
                let p11 = fc + u * x1 + v * z1 + n * (h11 * relief_amp);
                let p01 = fc + u * x0 + v * z1 + n * (h01 * relief_amp);
                let qn = (p10 - p00).cross(p01 - p00).normalize_or_zero();
                let normal = if qn.dot(n) >= 0.0 { qn } else { -qn };
                let avg_h = (h00 + h10 + h11 + h01) * 0.25;
                let col = if avg_h > 0.72 {
                    rock_tint.lerp(peak_tint, ((avg_h - 0.72) / 0.28).clamp(0.0, 1.0))
                } else if avg_h > 0.50 {
                    base_land.lerp(rock_tint, ((avg_h - 0.50) / 0.22).clamp(0.0, 1.0) * 0.65)
                } else {
                    (base_land * (0.86 + avg_h * 0.34)).clamp(Vec3::ZERO, Vec3::ONE)
                };
                target.push_quad(Quad::new(p00, p10, p11, p01, normal, col));
            }
        }
    }

    fn emit_real_night_lights(
        self,
        viewer: Vec3,
        center: Vec3,
        h: f32,
        half_real: f32,
        light_sites: &[(Vec3, Vec3)],
        target: &mut dyn MeshTarget,
    ) {
        let scale = (h / half_real.max(1.0)).clamp(0.01, 1.0);
        let speck = (h * 0.016).max(0.25);
        for &(pos, normal) in light_sites.iter().take(64) {
            let n = if self.earth_centered { normal } else { self.spin.pose_distant_earth(normal) };
            if n.dot(self.sun_dir) >= 0.06 {
                continue;
            }
            let local_p = if self.earth_centered { pos } else { self.spin.pose_distant_earth(pos) };
            let world_p = center + local_p * scale + n * (h * 0.072).max(0.25);
            if (world_p - viewer).dot(n) >= 0.0 {
                continue;
            }
            let ref_axis = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
            let u = n.cross(ref_axis).normalize_or_zero() * speck;
            let v = n.cross(u).normalize_or_zero() * speck;
            target.push_quad(Quad::glowing(
                world_p - u - v, world_p + u - v, world_p + u + v, world_p - u + v, n, NIGHT_LIGHT_AMBER, 0.90,
            ));
        }
    }

    fn smooth_relief(face: u32, sx: f32, sz: f32) -> f32 {
        let edge_fade = (1.0 - sx.abs().max(sz.abs())).clamp(0.0, 1.0);
        let taper = (edge_fade * 4.5).clamp(0.0, 1.0);
        let n1 = Self::value_noise(face, (sx + 1.0) * 2.5, (sz + 1.0) * 2.5);
        let n2 = Self::value_noise(face.wrapping_add(13), (sx + 1.0) * 5.5, (sz + 1.0) * 5.5);
        ((n1 * 0.68 + n2 * 0.32) * taper).clamp(0.0, 1.0)
    }

    fn value_noise(face: u32, x: f32, z: f32) -> f32 {
        let ix = x.floor() as i32;
        let iz = z.floor() as i32;
        let fx = x - (ix as f32);
        let fz = z - (iz as f32);
        let ux = fx * fx * (3.0 - 2.0 * fx);
        let uz = fz * fz * (3.0 - 2.0 * fz);
        let a = Self::hash01(face, ix as u32, iz as u32);
        let b = Self::hash01(face, (ix + 1) as u32, iz as u32);
        let c = Self::hash01(face, ix as u32, (iz + 1) as u32);
        let d = Self::hash01(face, (ix + 1) as u32, (iz + 1) as u32);
        let top = a + (b - a) * ux;
        let bot = c + (d - c) * ux;
        top + (bot - top) * uz
    }

    fn hash01(face: u32, x: u32, z: u32) -> f32 {
        let mut h = face.wrapping_mul(0x9E37_79B9) ^ x.wrapping_mul(0x85EB_CA6B) ^ z.wrapping_mul(0xC2B2_AE35);
        h ^= h >> 16;
        h = h.wrapping_mul(0x7FEB_352D);
        h ^= h >> 15;
        ((h & 0xFFFF) as f32) / 65535.0
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::{CelestialSystem, MeshTarget, Quad, SightCone, SolarProportions};

    struct GlowCounter {
        total: usize,
        night_lights: usize,
    }
    impl MeshTarget for GlowCounter {
        fn push_quad(&mut self, q: Quad) {
            self.total += 1;
            if q.radiate(|g| (g - 0.90).abs() < 0.02) {
                self.night_lights += 1;
            }
        }
    }

    #[test]
    fn barren_earth_shows_zero_night_lights_from_leo_and_hides_surface_rockets() {
        use crate::{CraftBlueprint, CraftPose, VesselSink};

        struct VesselCounter(usize);
        impl VesselSink for VesselCounter {
            fn receive_vessel(&mut self, _: &CraftBlueprint, _: CraftPose) { self.0 += 1; }
        }

        let props = SolarProportions::true_scale(128);
        let world = CelestialSystem::barren_heliosphere(props, 1.0);
        let station = CelestialSystem::leo_station_center(128);
        assert_eq!(world.visible_slice_mask(station) & 0x3F, 0);
        assert_eq!((world.visible_slice_mask(station) >> 12) & 0x3F, 0);

        let mut cosmic = GlowCounter { total: 0, night_lights: 0 };
        world.emit_cosmic_field(SightCone::new(station, Vec3::NEG_Y, 1.2, 1.0), &mut cosmic);
        assert!(cosmic.total >= 576, "Sculpted 24x24 orbital Earth relief must emit from LEO");
        assert_eq!(cosmic.night_lights, 0, "Barren Earth without real lights must emit zero night-side lights");

        let mut orbital_vessels = VesselCounter(0);
        world.present_vessels_near(station, 2_400.0, &mut orbital_vessels);
        assert_eq!(orbital_vessels.0, 1);
    }
}
