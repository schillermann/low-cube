mod decorators;
#[cfg(test)]
mod tests;

use glam::Vec3;
pub use decorators::{DarkCavityField, OccludedEmitterField, SkyColumnField};

/// Side length (`32` voxels = `16.0 m` at `0.5 m` step) of the camera-anchored 3D radiance volume (`128 KB` `Rgba8Unorm`).
pub const RADIANCE_DIM: usize = 32;
pub const RADIANCE_STEP: f32 = 0.5;
pub const RADIANCE_SPAN: f32 = (RADIANCE_DIM as f32) * RADIANCE_STEP;
pub const RADIANCE_VOXELS: usize = RADIANCE_DIM * RADIANCE_DIM * RADIANCE_DIM;
pub const RADIANCE_BYTES: usize = RADIANCE_VOXELS * 4;
const RADIANCE_RECENTER_MARGIN: f32 = 2.0;

/// World solidity and atmospheric medium contract queried during 3D radiance baking.
pub trait VoxelOcclusion {
    fn opaque_voxel(&self, world_pos: Vec3) -> bool;
    fn sky_axis(&self) -> Vec3;
    fn vacuum_ambient(&self) -> bool;
}

/// Composable 3D radiance field contract layered via Yegor decorators.
pub trait RadianceField {
    fn bake_into(&self, origin: Vec3, occlusion: &dyn VoxelOcclusion, solid: &[bool], texels: &mut [u8]);
    fn fingerprint(&self) -> u64;
}

/// Grid-snapped `16 m³` world-space anchor for the 3D radiance texture (`2` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadianceAnchor {
    origin: Vec3,
    active: bool,
}

impl RadianceAnchor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: Vec3, active: bool) -> Self {
        Self { origin, active }
    }

    pub const fn dormant() -> Self {
        Self::new(Vec3::ZERO, false)
    }

    pub fn snapped(viewer: Vec3) -> Self {
        let half = RADIANCE_SPAN * 0.5;
        let snapped = (viewer / RADIANCE_STEP).floor() * RADIANCE_STEP - Vec3::splat(half);
        Self::new(snapped, true)
    }

    pub const fn origin(self) -> Vec3 {
        self.origin
    }

    pub const fn active(self) -> bool {
        self.active
    }

    pub fn within_deadzone(self, viewer: Vec3) -> bool {
        if !self.active {
            return false;
        }
        let center = self.origin + Vec3::splat(RADIANCE_SPAN * 0.5);
        (viewer - center).abs().max_element() < RADIANCE_RECENTER_MARGIN
    }

    pub fn recentered(self, shift: impl FnOnce(Vec3) -> Vec3) -> Self {
        if self.active {
            Self::new(shift(self.origin), true)
        } else {
            self
        }
    }

    pub fn uniform_vec(self) -> [f32; 4] {
        if self.active {
            [self.origin.x, self.origin.y, self.origin.z, 1.0 / RADIANCE_SPAN]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        }
    }

    fn grid_hash(self) -> u64 {
        let ix = (self.origin.x / RADIANCE_STEP).round() as i64;
        let iy = (self.origin.y / RADIANCE_STEP).round() as i64;
        let iz = (self.origin.z / RADIANCE_STEP).round() as i64;
        (ix as u64)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (iy as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
            ^ (iz as u64).wrapping_mul(0x94D0_49BB_1331_11EB)
    }
}

/// Cached `32³` `Rgba8Unorm` 3D radiance volume (`RGB` = occluded local light, `A` = sky visibility, `4` private fields).
pub struct RadianceVolume {
    anchor: RadianceAnchor,
    texels: Vec<u8>,
    signature: u64,
    revision: u64,
}

impl RadianceVolume {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(anchor: RadianceAnchor, texels: Vec<u8>, signature: u64, revision: u64) -> Self {
        Self { anchor, texels, signature, revision }
    }

    pub fn dormant() -> Self {
        let mut texels = vec![0u8; RADIANCE_BYTES];
        for px in texels.chunks_exact_mut(4) {
            px[3] = 255;
        }
        Self::new(RadianceAnchor::dormant(), texels, 0, 0)
    }

    pub const fn anchor(&self) -> RadianceAnchor {
        self.anchor
    }

    pub fn texels(&self) -> &[u8] {
        &self.texels
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub fn refresh(
        &mut self,
        viewer: Vec3,
        world_edit_rev: u64,
        occlusion: &dyn VoxelOcclusion,
        field: &dyn RadianceField,
    ) {
        let next_anchor = if self.anchor.within_deadzone(viewer) {
            self.anchor
        } else {
            RadianceAnchor::snapped(viewer)
        };
        let axis = occlusion.sky_axis();
        let axis_bits = ((axis.x * 4.0).round() as i64 as u64)
            ^ (((axis.y * 4.0).round() as i64 as u64).rotate_left(16))
            ^ (((axis.z * 4.0).round() as i64 as u64).rotate_left(32));
        let next_sig = next_anchor
            .grid_hash()
            .wrapping_mul(0x517C_C1B7_2722_0A95)
            ^ world_edit_rev.rotate_left(7)
            ^ field.fingerprint().rotate_left(19)
            ^ axis_bits
            ^ u64::from(occlusion.vacuum_ambient());
        if self.anchor.active() && next_sig == self.signature {
            return;
        }
        self.anchor = next_anchor;
        self.signature = next_sig;
        let origin = next_anchor.origin();
        let mut solid = vec![false; RADIANCE_VOXELS];
        for z in 0..RADIANCE_DIM {
            let wz = origin.z + (z as f32 + 0.5) * RADIANCE_STEP;
            for y in 0..RADIANCE_DIM {
                let wy = origin.y + (y as f32 + 0.5) * RADIANCE_STEP;
                let row = (z * RADIANCE_DIM + y) * RADIANCE_DIM;
                for x in 0..RADIANCE_DIM {
                    let wx = origin.x + (x as f32 + 0.5) * RADIANCE_STEP;
                    solid[row + x] = occlusion.opaque_voxel(Vec3::new(wx, wy, wz));
                }
            }
        }
        field.bake_into(origin, occlusion, &solid, &mut self.texels);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn sample_voxel(&self, world_pos: Vec3) -> [u8; 4] {
        if !self.anchor.active() {
            return [0, 0, 0, 255];
        }
        let rel = (world_pos - self.anchor.origin()) / RADIANCE_STEP;
        let ix = (rel.x.floor() as isize).clamp(0, (RADIANCE_DIM - 1) as isize) as usize;
        let iy = (rel.y.floor() as isize).clamp(0, (RADIANCE_DIM - 1) as isize) as usize;
        let iz = (rel.z.floor() as isize).clamp(0, (RADIANCE_DIM - 1) as isize) as usize;
        let base = ((iz * RADIANCE_DIM + iy) * RADIANCE_DIM + ix) * 4;
        let sky = ((u16::from(self.texels[base + 3].saturating_sub(1)) * 255) / 254) as u8;
        [self.texels[base], self.texels[base + 1], self.texels[base + 2], sky]
    }

    pub fn solid_voxel(&self, world_pos: Vec3) -> bool {
        if !self.anchor.active() {
            return false;
        }
        let rel = (world_pos - self.anchor.origin()) / RADIANCE_STEP;
        let ix = (rel.x.floor() as isize).clamp(0, (RADIANCE_DIM - 1) as isize) as usize;
        let iy = (rel.y.floor() as isize).clamp(0, (RADIANCE_DIM - 1) as isize) as usize;
        let iz = (rel.z.floor() as isize).clamp(0, (RADIANCE_DIM - 1) as isize) as usize;
        self.texels[((iz * RADIANCE_DIM + iy) * RADIANCE_DIM + ix) * 4 + 3] == 0
    }
}

pub(super) fn voxel_index(x: usize, y: usize, z: usize) -> usize {
    (z * RADIANCE_DIM + y) * RADIANCE_DIM + x
}
