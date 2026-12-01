use std::collections::VecDeque;
use glam::Vec3;
use crate::lighting::PointLightCluster;
use super::{
    voxel_index, RadianceField, VoxelOcclusion, RADIANCE_DIM, RADIANCE_STEP, RADIANCE_VOXELS,
};

const SKY_OVERHEAD_PROBES: usize = 24;
const SKY_SPILL_DECAY: u8 = 38;
const NEIGHBORS: [(isize, isize, isize); 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];

/// Pitch-black sealed cavity core initializing all `32³` radiance voxels to `[0, 0, 0, 0]`.
#[derive(Clone, Copy, Debug)]
pub struct DarkCavityField;

impl DarkCavityField {
    /// Primary constructor doing nothing except returning the stateless core field.
    pub const fn new() -> Self {
        Self
    }
}

impl RadianceField for DarkCavityField {
    fn bake_into(&self, _origin: Vec3, _occlusion: &dyn VoxelOcclusion, solid: &[bool], texels: &mut [u8]) {
        texels.fill(0);
        for (idx, &is_solid) in solid.iter().enumerate() {
            texels[idx * 4 + 3] = if is_solid { 0 } else { 1 };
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

    fn dominant_axis(up: Vec3) -> (usize, i32) {
        let ax = up.x.abs();
        let ay = up.y.abs();
        let az = up.z.abs();
        if ay >= ax && ay >= az {
            (1, if up.y >= 0.0 { 1 } else { -1 })
        } else if ax >= az {
            (0, if up.x >= 0.0 { 1 } else { -1 })
        } else {
            (2, if up.z >= 0.0 { 1 } else { -1 })
        }
    }

    fn axis_coords(axis: usize, u: usize, v: usize, h: usize) -> (usize, usize, usize) {
        match axis {
            0 => (h, u, v),
            1 => (u, h, v),
            _ => (u, v, h),
        }
    }

    fn overhead_clear(origin: Vec3, up_step: Vec3, top_voxel: (usize, usize, usize), occlusion: &dyn VoxelOcclusion) -> bool {
        let base = origin
            + Vec3::new(
                top_voxel.0 as f32 + 0.5,
                top_voxel.1 as f32 + 0.5,
                top_voxel.2 as f32 + 0.5,
            ) * RADIANCE_STEP;
        for step in 1..=SKY_OVERHEAD_PROBES {
            if occlusion.opaque_voxel(base + up_step * (step as f32)) {
                return false;
            }
        }
        true
    }
}

impl<F: RadianceField> RadianceField for SkyColumnField<F> {
    fn bake_into(&self, origin: Vec3, occlusion: &dyn VoxelOcclusion, solid: &[bool], texels: &mut [u8]) {
        self.origin.bake_into(origin, occlusion, solid, texels);
        let (axis, sign) = Self::dominant_axis(occlusion.sky_axis());
        let up_step = match (axis, sign) {
            (0, 1) => Vec3::new(RADIANCE_STEP, 0.0, 0.0),
            (0, _) => Vec3::new(-RADIANCE_STEP, 0.0, 0.0),
            (1, 1) => Vec3::new(0.0, RADIANCE_STEP, 0.0),
            (1, _) => Vec3::new(0.0, -RADIANCE_STEP, 0.0),
            (_, 1) => Vec3::new(0.0, 0.0, RADIANCE_STEP),
            _ => Vec3::new(0.0, 0.0, -RADIANCE_STEP),
        };
        let mut queue = VecDeque::with_capacity(4_096);
        for u in 0..RADIANCE_DIM {
            for v in 0..RADIANCE_DIM {
                let top_h = if sign > 0 { RADIANCE_DIM - 1 } else { 0 };
                let top_xyz = Self::axis_coords(axis, u, v, top_h);
                if solid[voxel_index(top_xyz.0, top_xyz.1, top_xyz.2)]
                    || !Self::overhead_clear(origin, up_step, top_xyz, occlusion)
                {
                    continue;
                }
                for step in 0..RADIANCE_DIM {
                    let h = if sign > 0 { RADIANCE_DIM - 1 - step } else { step };
                    let (x, y, z) = Self::axis_coords(axis, u, v, h);
                    let idx = voxel_index(x, y, z);
                    if solid[idx] {
                        break;
                    }
                    texels[idx * 4 + 3] = 255;
                    if !occlusion.vacuum_ambient() {
                        queue.push_back((x as u8, y as u8, z as u8));
                    }
                }
            }
        }
        while let Some((cx, cy, cz)) = queue.pop_front() {
            let cur_val = texels[voxel_index(cx as usize, cy as usize, cz as usize) * 4 + 3];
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
                if solid[nidx] || texels[nidx * 4 + 3] >= next_val {
                    continue;
                }
                texels[nidx * 4 + 3] = next_val;
                queue.push_back((nx as u8, ny as u8, nz as u8));
            }
        }
    }

    fn fingerprint(&self) -> u64 {
        self.origin.fingerprint().wrapping_mul(0x632B_E59B_D9B4_E019) ^ 0x51A7_C010
    }
}

/// Yegor `RadianceField` decorator flooding wall-occluded RGB light from physical `PointLightCluster` emitters (`2` fields).
pub struct OccludedEmitterField<'a, F> {
    origin: F,
    lights: &'a PointLightCluster,
}

impl<'a, F> OccludedEmitterField<'a, F> {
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

impl<F: RadianceField> RadianceField for OccludedEmitterField<'_, F> {
    fn bake_into(&self, origin: Vec3, occlusion: &dyn VoxelOcclusion, solid: &[bool], texels: &mut [u8]) {
        self.origin.bake_into(origin, occlusion, solid, texels);
        let count = self.lights.active_count();
        if count == 0 {
            return;
        }
        let mut energy = vec![0u8; RADIANCE_VOXELS];
        let mut queue = VecDeque::with_capacity(1_024);
        for entry in &self.lights.entries()[..count] {
            let Some((sx, sy, sz)) = Self::seed_voxel(origin, entry.position(), solid) else {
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
            queue.push_back((sx as u8, sy as u8, sz as u8));
            while let Some((cx, cy, cz)) = queue.pop_front() {
                let cidx = voxel_index(cx as usize, cy as usize, cz as usize);
                let val = energy[cidx];
                let atten = (f32::from(val) / 255.0).powi(2) * scale;
                let base = cidx * 4;
                let add_r = (color.x * atten * 255.0).clamp(0.0, 255.0) as u8;
                let add_g = (color.y * atten * 255.0).clamp(0.0, 255.0) as u8;
                let add_b = (color.z * atten * 255.0).clamp(0.0, 255.0) as u8;
                texels[base] = texels[base].saturating_add(add_r);
                texels[base + 1] = texels[base + 1].saturating_add(add_g);
                texels[base + 2] = texels[base + 2].saturating_add(add_b);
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
                    energy[nidx] = next_val;
                    queue.push_back((nx as u8, ny as u8, nz as u8));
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
            let qx = (p.x * 4.0).round() as i64 as u64;
            let qy = (p.y * 4.0).round() as i64 as u64;
            let qz = (p.z * 4.0).round() as i64 as u64;
            let qr = (entry.radius() * 4.0).round() as i64 as u64;
            h = h.rotate_left(13) ^ qx ^ qy.rotate_left(17) ^ qz.rotate_left(31) ^ qr.rotate_left(47);
        }
        h
    }
}
