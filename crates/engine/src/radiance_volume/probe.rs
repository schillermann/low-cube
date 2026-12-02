use glam::Vec3;
use super::{RadianceVolume, RADIANCE_DIM, RADIANCE_STEP};

const CROSS_OFFSETS: [(isize, isize, isize); 7] = [
    (0, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (1, 0, 0),
    (-1, 0, 0),
    (0, 0, 1),
    (0, 0, -1),
];

/// Focused contract probing `[sky_visibility, local_glow]` at a viewer position inside a `RadianceVolume`.
pub trait RadianceProbe {
    fn probe_cavity(&self, volume: &RadianceVolume, world_pos: Vec3) -> [f32; 2];
}

/// Core single-voxel probe decoding `[sky_visibility, local_glow]` directly at `world_pos` (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct VoxelProbe;

impl VoxelProbe {
    /// Primary constructor doing nothing except creating the stateless probe.
    pub const fn new() -> Self {
        Self
    }
}

impl RadianceProbe for VoxelProbe {
    fn probe_cavity(&self, volume: &RadianceVolume, world_pos: Vec3) -> [f32; 2] {
        let px = volume.sample_voxel(world_pos);
        let sky_vis = f32::from(px[3]) / 255.0;
        let local_glow = f32::from(px[0].max(px[1]).max(px[2])) / 255.0;
        [sky_vis, local_glow]
    }
}

/// Yegor `RadianceProbe` decorator averaging open-air neighbors while excluding solid (`alpha == 0`) slope voxels (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct AirNeighborhoodProbe<P> {
    origin: P,
}

impl<P> AirNeighborhoodProbe<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P) -> Self {
        Self { origin }
    }
}

impl<P: RadianceProbe> RadianceProbe for AirNeighborhoodProbe<P> {
    fn probe_cavity(&self, volume: &RadianceVolume, world_pos: Vec3) -> [f32; 2] {
        if !volume.anchor().active() {
            return [1.0, 0.0];
        }
        let rel = (world_pos - volume.anchor().origin()) / RADIANCE_STEP;
        let max_idx = (RADIANCE_DIM - 1) as isize;
        let cx = (rel.x.floor() as isize).clamp(0, max_idx);
        let cy = (rel.y.floor() as isize).clamp(0, max_idx);
        let cz = (rel.z.floor() as isize).clamp(0, max_idx);

        let mut sky_sum = 0.0_f32;
        let mut glow_sum = 0.0_f32;
        let mut weight_sum = 0.0_f32;
        for (idx, (dx, dy, dz)) in CROSS_OFFSETS.iter().enumerate() {
            let nx = cx + dx;
            let ny = cy + dy;
            let nz = cz + dz;
            if nx < 0 || ny < 0 || nz < 0 || nx > max_idx || ny > max_idx || nz > max_idx {
                continue;
            }
            let raw = volume.raw_voxel_at(nx as usize, ny as usize, nz as usize);
            if raw[3] == 0 {
                continue;
            }
            let weight = if idx == 0 { 2.0 } else { 1.0 };
            let sky = f32::from(raw[3].saturating_sub(1)) / 254.0;
            let glow = f32::from(raw[0].max(raw[1]).max(raw[2])) / 255.0;
            sky_sum += sky * weight;
            glow_sum += glow * weight;
            weight_sum += weight;
        }
        if weight_sum <= 0.0 {
            return self.origin.probe_cavity(volume, world_pos);
        }
        [sky_sum / weight_sum, glow_sum / weight_sum]
    }
}
