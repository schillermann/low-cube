use glam::Vec3;
use voxel_prism::{MeshTarget, Quad};
use super::{PointLightEntry, MAX_POINT_LIGHTS};

/// Bounded `<= 16` dynamic point-light cluster ranked by viewer proximity (`3` private fields).
#[derive(Clone, Debug)]
pub struct PointLightCluster {
    entries: [PointLightEntry; MAX_POINT_LIGHTS],
    active_count: usize,
    viewer: Vec3,
}

impl PointLightCluster {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        entries: [PointLightEntry; MAX_POINT_LIGHTS],
        active_count: usize,
        viewer: Vec3,
    ) -> Self {
        Self { entries, active_count, viewer }
    }

    pub const fn centered_on(viewer: Vec3) -> Self {
        Self::new([PointLightEntry::unlit(); MAX_POINT_LIGHTS], 0, viewer)
    }

    pub fn reset(&mut self, viewer: Vec3) {
        self.active_count = 0;
        self.viewer = viewer;
    }

    pub const fn active_count(&self) -> usize {
        self.active_count
    }

    pub const fn entries(&self) -> &[PointLightEntry; MAX_POINT_LIGHTS] {
        &self.entries
    }

    /// Packs all active light entries into GPU uniform slots (`Tell, Don't Ask`).
    pub fn pack_uniforms(&self, out: &mut [[f32; 4]; 48]) -> f32 {
        for (i, entry) in self.entries.iter().enumerate() {
            let [pos_rad, col_int, dir_cos] = entry.raw_triad();
            out[i * 3] = pos_rad;
            out[i * 3 + 1] = col_int;
            out[i * 3 + 2] = dir_cos;
        }
        self.active_count as f32
    }

    /// Registers a point or spotlight if within `96 m`, evicting the farthest light when all `16` slots are occupied.
    pub fn offer(&mut self, candidate: PointLightEntry) {
        let cand_dist_sq = candidate.position().distance_squared(self.viewer);
        if cand_dist_sq > 96.0 * 96.0 || candidate.radius() <= 0.05 {
            return;
        }
        for existing in &self.entries[..self.active_count] {
            if existing.coincides_with(candidate) {
                return;
            }
        }
        if self.active_count < MAX_POINT_LIGHTS {
            self.entries[self.active_count] = candidate;
            self.active_count += 1;
            return;
        }
        let mut farthest_idx = 0usize;
        let mut farthest_d2 = -1.0_f32;
        for (idx, light) in self.entries.iter().enumerate() {
            let d2 = light.position().distance_squared(self.viewer);
            if d2 > farthest_d2 {
                farthest_d2 = d2;
                farthest_idx = idx;
            }
        }
        if cand_dist_sq < farthest_d2 {
            self.entries[farthest_idx] = candidate;
        }
    }
}

/// Yegor `MeshTarget` Decorator harvesting `<= 16` dynamic point lights from radiant quads (`2` private fields).
pub struct LuminanceHarvestTarget<'a, T> {
    origin: &'a mut T,
    cluster: &'a mut PointLightCluster,
}

impl<'a, T> LuminanceHarvestTarget<'a, T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: &'a mut T, cluster: &'a mut PointLightCluster) -> Self {
        Self { origin, cluster }
    }
}

impl<T: MeshTarget> MeshTarget for LuminanceHarvestTarget<'_, T> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if !quad.holographic() && ((0.58..1.98).contains(&glow) || (-3.0..-1.5).contains(&glow)) {
            quad.transfer(|v0, v1, v2, v3, _, color| {
                let center = (v0 + v1 + v2 + v3) * 0.25;
                let (radius, intensity) = if glow < -1.5 {
                    (14.0, (-glow - 1.5).clamp(0.4, 1.8))
                } else if glow > 1.5 {
                    (11.0, 1.35)
                } else if glow < 0.78 {
                    (2.4, (glow * 0.36).clamp(0.18, 0.30))
                } else {
                    (7.5, glow)
                };
                self.cluster.offer(PointLightEntry::emitter(center, radius, color, intensity));
            });
        }
        self.origin.push_quad(quad);
    }
}

/// Yegor `MeshTarget` decorator harvesting soft local point lights from 3D holograms (`2` private fields).
pub struct HoloAuraTarget<'a, T> {
    origin: &'a mut T,
    cluster: &'a mut PointLightCluster,
}

impl<'a, T> HoloAuraTarget<'a, T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: &'a mut T, cluster: &'a mut PointLightCluster) -> Self {
        Self { origin, cluster }
    }
}

impl<T: MeshTarget> MeshTarget for HoloAuraTarget<'_, T> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if quad.holographic() && glow >= 0.58 {
            quad.transfer(|v0, v1, v2, v3, _, color| {
                let center = (v0 + v1 + v2 + v3) * 0.25;
                let intensity = (glow * 0.42).clamp(0.22, 0.42);
                self.cluster.offer(PointLightEntry::emitter(center, 3.2, color, intensity));
            });
        }
        self.origin.push_quad(quad);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use super::{PointLightCluster, PointLightEntry};

    #[test]
    fn spotlight_cone_illuminates_on_axis_and_cuts_off_outside_cone() {
        let spot = PointLightEntry::spotlight(
            Vec3::ZERO,
            Vec3::X,
            0.70,
            14.0,
            Vec3::ONE,
            1.4,
        );
        assert!(spot.cone_weight(Vec3::X) > 0.99, "On-axis target must receive full beam");
        assert!(spot.cone_weight(Vec3::NEG_X) < 0.001, "Behind spotlight must receive zero beam");
        assert!(spot.cone_weight(Vec3::Y) < 0.001, "90 degrees off-axis must stay outside cone");
        let omni = PointLightEntry::emitter(Vec3::ZERO, 8.0, Vec3::ONE, 1.0);
        assert!((omni.cone_weight(Vec3::NEG_X) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn cluster_preserves_distinctly_aimed_close_spotlights() {
        let mut cluster = PointLightCluster::centered_on(Vec3::ZERO);
        let upper = PointLightEntry::spotlight(
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(1.0, -0.4, 0.0),
            0.58,
            15.0,
            Vec3::ONE,
            1.4,
        );
        let lower = PointLightEntry::spotlight(
            Vec3::new(0.0, 1.4, 0.0),
            Vec3::new(1.0, 0.5, 0.0),
            0.66,
            13.5,
            Vec3::ONE,
            1.2,
        );
        cluster.offer(upper);
        cluster.offer(lower);
        assert_eq!(cluster.active_count(), 2, "Distinctly aimed crane floodlights must not collapse");
    }

    #[test]
    fn directional_spotlight_in_radiance_volume_lights_front_and_stays_dark_behind() {
        use crate::radiance_volume::{
            DarkCavityField, OccludedLightField, RadianceField, RadianceVolume, VoxelOcclusion,
        };
        struct OpenAir;
        impl VoxelOcclusion for OpenAir {
            fn opaque_voxel(&self, _: Vec3) -> bool { false }
            fn sky_axis(&self) -> Vec3 { Vec3::Y }
            fn vacuum_ambient(&self) -> bool { false }
        }
        let mut lights_x = PointLightCluster::centered_on(Vec3::ZERO);
        lights_x.offer(PointLightEntry::spotlight(Vec3::ZERO, Vec3::X, 0.70, 12.0, Vec3::ONE, 1.5));
        let field_x = OccludedLightField::new(DarkCavityField::new(), &lights_x);
        let mut vol = RadianceVolume::dormant();
        vol.refresh(Vec3::ZERO, 1, &OpenAir, &field_x);
        assert!(vol.sample_voxel(Vec3::new(2.0, 0.0, 0.0))[0] > 40, "In-cone voxel ahead must illuminate");
        assert_eq!(vol.sample_voxel(Vec3::new(-2.0, 0.0, 0.0))[0], 0, "Behind spotlight must receive zero bleed");

        let mut lights_z = PointLightCluster::centered_on(Vec3::ZERO);
        lights_z.offer(PointLightEntry::spotlight(Vec3::ZERO, Vec3::Z, 0.70, 12.0, Vec3::ONE, 1.5));
        let field_z = OccludedLightField::new(DarkCavityField::new(), &lights_z);
        assert_ne!(field_x.fingerprint(), field_z.fingerprint(), "Rotating spotlight must change radiance fingerprint");
    }
}
