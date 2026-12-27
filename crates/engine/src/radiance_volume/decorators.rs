use glam::Vec3;
use crate::lighting::PointLightCluster;
use super::ring_queue::VoxelRingQueue;
use super::scan::{axis_voxel, dominant_sky_axis};
use super::{
    voxel_index, RadianceField, VoxelOcclusion, RADIANCE_DIM, RADIANCE_STEP, RADIANCE_VOXELS,
};

const SKY_SPILL_DECAY: u8 = 38;
const NEIGHBORS: [(isize, isize, isize); 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];

/// Pitch-black sealed cavity core initializing `32³` sky alpha (`0` solid, `1` dark air) and zero RGB.
#[derive(Clone, Copy, Debug)]
pub struct DarkCavityField;

impl DarkCavityField {
    /// Primary constructor doing nothing except returning the stateless core field.
    pub const fn new() -> Self {
        Self
    }
}

impl RadianceField for DarkCavityField {
    fn bake_sky(
        &self,
        _occlusion: &dyn VoxelOcclusion,
        solid: &[bool],
        _overhead_clear: &[bool],
        sky_alpha: &mut [u8],
    ) {
        for (dst, &occupied) in sky_alpha.iter_mut().zip(solid.iter()) {
            *dst = if occupied { 0 } else { 1 };
        }
    }

    fn bake_emitters(&self, _origin: Vec3, _solid: &[bool], texels: &mut [u8]) {
        for px in texels.chunks_exact_mut(4) {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
        }
    }

    fn fingerprint(&self) -> u64 {
        0xD4B0_C471_771E_0001
    }
}

/// Yegor `RadianceField` decorator propagating sky visibility along the local planetary up axis (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct SkyColumnField<F> {
    origin: F,
}

impl<F> SkyColumnField<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: F) -> Self {
        Self { origin }
    }

    fn borders_shaded_air(x: usize, y: usize, z: usize, sky_alpha: &[u8]) -> bool {
        for (dx, dy, dz) in NEIGHBORS {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            let nz = z as isize + dz;
            if nx < 0 || ny < 0 || nz < 0 || nx >= RADIANCE_DIM as isize || ny >= RADIANCE_DIM as isize || nz >= RADIANCE_DIM as isize {
                continue;
            }
            if sky_alpha[voxel_index(nx as usize, ny as usize, nz as usize)] == 1 {
                return true;
            }
        }
        false
    }
}

impl<F: RadianceField> RadianceField for SkyColumnField<F> {
    fn bake_sky(
        &self,
        occlusion: &dyn VoxelOcclusion,
        solid: &[bool],
        overhead_clear: &[bool],
        sky_alpha: &mut [u8],
    ) {
        self.origin.bake_sky(occlusion, solid, overhead_clear, sky_alpha);
        let (axis, sign) = dominant_sky_axis(occlusion.sky_axis());
        for u in 0..RADIANCE_DIM {
            for v in 0..RADIANCE_DIM {
                if !overhead_clear[u * RADIANCE_DIM + v] {
                    continue;
                }
                for step in 0..RADIANCE_DIM {
                    let h = if sign > 0 { RADIANCE_DIM - 1 - step } else { step };
                    let (x, y, z) = axis_voxel(axis, u, v, h);
                    let idx = voxel_index(x, y, z);
                    if solid[idx] {
                        break;
                    }
                    sky_alpha[idx] = 255;
                }
            }
        }
        if occlusion.vacuum_ambient() {
            return;
        }
        let mut queue = VoxelRingQueue::empty();
        for z in 0..RADIANCE_DIM {
            for y in 0..RADIANCE_DIM {
                for x in 0..RADIANCE_DIM {
                    let idx = voxel_index(x, y, z);
                    if sky_alpha[idx] == 255 && Self::borders_shaded_air(x, y, z, sky_alpha) {
                        let _ = queue.push((x as u8, y as u8, z as u8));
                    }
                }
            }
        }
        while let Some((cx, cy, cz)) = queue.pop() {
            let cur_val = sky_alpha[voxel_index(cx as usize, cy as usize, cz as usize)];
            let next_val = cur_val.saturating_sub(SKY_SPILL_DECAY);
            if next_val <= 1 {
                continue;
            }
            for (dx, dy, dz) in NEIGHBORS {
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;
                let nz = cz as isize + dz;
                if nx < 0 || ny < 0 || nz < 0 || nx >= RADIANCE_DIM as isize || ny >= RADIANCE_DIM as isize || nz >= RADIANCE_DIM as isize {
                    continue;
                }
                let nidx = voxel_index(nx as usize, ny as usize, nz as usize);
                if solid[nidx] || sky_alpha[nidx] >= next_val {
                    continue;
                }
                if queue.push((nx as u8, ny as u8, nz as u8)) {
                    sky_alpha[nidx] = next_val;
                }
            }
        }
    }

    fn bake_emitters(&self, origin: Vec3, solid: &[bool], texels: &mut [u8]) {
        self.origin.bake_emitters(origin, solid, texels);
    }

    fn fingerprint(&self) -> u64 {
        self.origin.fingerprint().wrapping_mul(0x632B_E59B_D9B4_E019) ^ 0x51A7_C010
    }
}

/// Yegor `RadianceField` decorator flooding wall-occluded RGB light from physical `PointLightCluster` lamps (`2` fields).
pub struct OccludedLightField<'a, F> {
    origin: F,
    lights: &'a PointLightCluster,
}

impl<'a, F> OccludedLightField<'a, F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: F, lights: &'a PointLightCluster) -> Self {
        Self { origin, lights }
    }

    fn seed_voxel(origin: Vec3, pos: Vec3, solid: &[bool]) -> Option<(usize, usize, usize)> {
        let rel = (pos - origin) / RADIANCE_STEP;
        let bx = rel.x.floor() as isize;
        let by = rel.y.floor() as isize;
        let bz = rel.z.floor() as isize;
        let in_box = |x: isize, y: isize, z: isize| {
            x >= 0 && y >= 0 && z >= 0 && x < RADIANCE_DIM as isize && y < RADIANCE_DIM as isize && z < RADIANCE_DIM as isize
        };
        if in_box(bx, by, bz) && !solid[voxel_index(bx as usize, by as usize, bz as usize)] {
            return Some((bx as usize, by as usize, bz as usize));
        }
        for (dx, dy, dz) in NEIGHBORS {
            let (nx, ny, nz) = (bx + dx, by + dy, bz + dz);
            if in_box(nx, ny, nz) && !solid[voxel_index(nx as usize, ny as usize, nz as usize)] {
                return Some((nx as usize, ny as usize, nz as usize));
            }
        }
        None
    }
}

impl<F: RadianceField> RadianceField for OccludedLightField<'_, F> {
    fn bake_sky(
        &self,
        occlusion: &dyn VoxelOcclusion,
        solid: &[bool],
        overhead_clear: &[bool],
        sky_alpha: &mut [u8],
    ) {
        self.origin.bake_sky(occlusion, solid, overhead_clear, sky_alpha);
    }

    fn bake_emitters(&self, origin: Vec3, solid: &[bool], texels: &mut [u8]) {
        self.origin.bake_emitters(origin, solid, texels);
        let count = self.lights.active_count();
        if count == 0 {
            return;
        }
        let mut energy = [0u8; RADIANCE_VOXELS];
        let mut queue = VoxelRingQueue::empty();
        for entry in &self.lights.entries()[..count] {
            let light_pos = entry.position();
            let Some((sx, sy, sz)) = Self::seed_voxel(origin, light_pos, solid) else {
                continue;
            };
            let radius = entry.radius().max(0.5);
            let steps = (radius / RADIANCE_STEP).clamp(2.0, 28.0);
            let decay = (255.0 / steps).ceil().clamp(9.0, 128.0) as u8;
            let (color, intensity) = entry.radiance();
            let scale = intensity.clamp(0.0, 1.8);
            energy.fill(0);
            let sidx = voxel_index(sx, sy, sz);
            energy[sidx] = 255;
            queue.clear();
            let _ = queue.push((sx as u8, sy as u8, sz as u8));
            while let Some((cx, cy, cz)) = queue.pop() {
                let cidx = voxel_index(cx as usize, cy as usize, cz as usize);
                let val = energy[cidx];
                let cone = if !entry.directional() || (cx as usize, cy as usize, cz as usize) == (sx, sy, sz) {
                    1.0
                } else {
                    let vpos = origin + Vec3::new(f32::from(cx) + 0.5, f32::from(cy) + 0.5, f32::from(cz) + 0.5) * RADIANCE_STEP;
                    (vpos - light_pos).try_normalize().map_or(1.0, |dir| entry.cone_weight(dir))
                };
                if cone > 0.001 {
                    let atten = (f32::from(val) / 255.0).powi(2) * scale * cone;
                    let base = cidx * 4;
                    let add_r = (color.x * atten * 255.0).clamp(0.0, 255.0) as u8;
                    let add_g = (color.y * atten * 255.0).clamp(0.0, 255.0) as u8;
                    let add_b = (color.z * atten * 255.0).clamp(0.0, 255.0) as u8;
                    texels[base] = texels[base].saturating_add(add_r);
                    texels[base + 1] = texels[base + 1].saturating_add(add_g);
                    texels[base + 2] = texels[base + 2].saturating_add(add_b);
                }
                let next_val = val.saturating_sub(decay);
                if next_val == 0 {
                    continue;
                }
                for (dx, dy, dz) in NEIGHBORS {
                    let nx = cx as isize + dx;
                    let ny = cy as isize + dy;
                    let nz = cz as isize + dz;
                    if nx < 0 || ny < 0 || nz < 0 || nx >= RADIANCE_DIM as isize || ny >= RADIANCE_DIM as isize || nz >= RADIANCE_DIM as isize {
                        continue;
                    }
                    let nidx = voxel_index(nx as usize, ny as usize, nz as usize);
                    if solid[nidx] || energy[nidx] >= next_val {
                        continue;
                    }
                    if queue.push((nx as u8, ny as u8, nz as u8)) {
                        energy[nidx] = next_val;
                    }
                }
            }
        }
    }

    fn fingerprint(&self) -> u64 {
        let mut h = self.origin.fingerprint().wrapping_mul(0xA5A5_5A5A_1234_5679);
        let count = self.lights.active_count();
        h ^= (count as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for entry in &self.lights.entries()[..count] {
            let p = entry.position();
            let qx = (p.x / RADIANCE_STEP).floor() as i64 as u64;
            let qy = (p.y / RADIANCE_STEP).floor() as i64 as u64;
            let qz = (p.z / RADIANCE_STEP).floor() as i64 as u64;
            let qr = (entry.radius() * 2.0).round() as i64 as u64;
            let qc = entry.cone_hash();
            h = h.rotate_left(13) ^ qx ^ qy.rotate_left(17) ^ qz.rotate_left(31) ^ qr.rotate_left(47) ^ qc.rotate_left(7);
        }
        h
    }
}
