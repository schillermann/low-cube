mod decorators;
mod probe;
mod ring_queue;
mod scan;
#[cfg(test)]
mod tests;

use glam::Vec3;
pub use decorators::{DarkCavityField, OccludedEmitterField, SkyColumnField};
pub use probe::{AirNeighborhoodProbe, RadianceProbe, VoxelProbe};
pub use scan::ColumnScan;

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

    /// Scans a sky-aligned column of `out_solid.len()` voxels along `up_step`, returning overhead sky clearance.
    fn scan_column(
        &self,
        base: Vec3,
        up_step: Vec3,
        overhead_probes: usize,
        out_solid: &mut [bool],
    ) -> bool {
        for (step, slot) in out_solid.iter_mut().enumerate() {
            *slot = self.opaque_voxel(base + up_step * (step as f32));
        }
        if out_solid.last().copied().unwrap_or(false) {
            return false;
        }
        let top_step = out_solid.len();
        for probe in 0..overhead_probes {
            if self.opaque_voxel(base + up_step * ((top_step + probe) as f32)) {
                return false;
            }
        }
        true
    }
}

/// Composable 3D radiance field contract layered via Yegor decorators.
pub trait RadianceField {
    fn bake_sky(
        &self,
        occlusion: &dyn VoxelOcclusion,
        solid: &[bool],
        overhead_clear: &[bool],
        sky_alpha: &mut [u8],
    );
    fn bake_emitters(&self, origin: Vec3, solid: &[bool], texels: &mut [u8]);
    fn fingerprint(&self) -> u64;
}

/// Grid-snapped `16 m³` world-space anchor and viewer sky/emitter probe (`3` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadianceAnchor {
    origin: Vec3,
    active: bool,
    viewer_cavity: [f32; 2],
}

impl RadianceAnchor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: Vec3, active: bool, viewer_cavity: [f32; 2]) -> Self {
        Self { origin, active, viewer_cavity }
    }

    pub const fn dormant() -> Self {
        Self::new(Vec3::ZERO, false, [1.0, 0.0])
    }

    pub fn snapped(viewer: Vec3) -> Self {
        let half = RADIANCE_SPAN * 0.5;
        let snapped = (viewer / RADIANCE_STEP).floor() * RADIANCE_STEP - Vec3::splat(half);
        Self::new(snapped, true, [1.0, 0.0])
    }

    pub const fn with_viewer_probe(self, sky_vis: f32, local_glow: f32) -> Self {
        Self::new(self.origin, self.active, [sky_vis, local_glow])
    }

    pub const fn origin(self) -> Vec3 {
        self.origin
    }

    pub const fn active(self) -> bool {
        self.active
    }

    pub const fn viewer_sky(self) -> f32 {
        self.viewer_cavity[0]
    }

    pub const fn viewer_glow(self) -> f32 {
        self.viewer_cavity[1]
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
            Self::new(shift(self.origin), true, self.viewer_cavity)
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

/// Separate geometry-sky and emitter-light cache signatures with upload revision (`3` private fields).
#[derive(Clone, Copy, Debug)]
struct RadianceStamp {
    geometry_sig: u64,
    emitter_sig: u64,
    revision: u64,
}

impl RadianceStamp {
    const fn new(geometry_sig: u64, emitter_sig: u64, revision: u64) -> Self {
        Self { geometry_sig, emitter_sig, revision }
    }

    const fn dormant() -> Self {
        Self::new(0, 0, 0)
    }
}

/// Cached `32³` `Rgba8Unorm` 3D radiance volume (`RGB` = occluded local light, `A` = sky visibility, `4` private fields).
pub struct RadianceVolume {
    anchor: RadianceAnchor,
    scan: ColumnScan,
    texels: Vec<u8>,
    stamp: RadianceStamp,
}

impl RadianceVolume {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(anchor: RadianceAnchor, scan: ColumnScan, texels: Vec<u8>, stamp: RadianceStamp) -> Self {
        Self { anchor, scan, texels, stamp }
    }

    pub fn dormant() -> Self {
        let mut texels = vec![0u8; RADIANCE_BYTES];
        for px in texels.chunks_exact_mut(4) {
            px[3] = 255;
        }
        Self::new(RadianceAnchor::dormant(), ColumnScan::vacant(), texels, RadianceStamp::dormant())
    }

    pub const fn anchor(&self) -> RadianceAnchor {
        self.anchor
    }

    pub fn anchor_for(&self, viewer: Vec3) -> RadianceAnchor {
        let [sky_vis, local_glow] = AirNeighborhoodProbe::new(VoxelProbe::new()).probe_cavity(self, viewer);
        self.anchor.with_viewer_probe(sky_vis, local_glow)
    }

    pub(super) fn raw_voxel_at(&self, ix: usize, iy: usize, iz: usize) -> [u8; 4] {
        let base = voxel_index(ix, iy, iz) * 4;
        [self.texels[base], self.texels[base + 1], self.texels[base + 2], self.texels[base + 3]]
    }

    pub fn texels(&self) -> &[u8] {
        &self.texels
    }

    pub const fn revision(&self) -> u64 {
        self.stamp.revision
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
        let next_geo_sig = next_anchor
            .grid_hash()
            .wrapping_mul(0x517C_C1B7_2722_0A95)
            ^ world_edit_rev.rotate_left(7)
            ^ axis_bits
            ^ u64::from(occlusion.vacuum_ambient());
        let next_emitter_sig = field.fingerprint();

        let geo_dirty = !self.anchor.active() || next_geo_sig != self.stamp.geometry_sig;
        let emitter_dirty = geo_dirty || next_emitter_sig != self.stamp.emitter_sig;
        if !emitter_dirty {
            return;
        }
        self.anchor = next_anchor;
        let origin = next_anchor.origin();
        if geo_dirty {
            self.scan.capture(origin, world_edit_rev, occlusion);
            self.scan.rebake_sky(|solid, overhead, sky_alpha| {
                field.bake_sky(occlusion, solid, overhead, sky_alpha);
            });
            for (idx, &alpha) in self.scan.sky_alpha().iter().enumerate() {
                self.texels[idx * 4 + 3] = alpha;
            }
            self.stamp.geometry_sig = next_geo_sig;
        }
        field.bake_emitters(origin, self.scan.solid(), &mut self.texels);
        self.stamp.emitter_sig = next_emitter_sig;
        self.stamp.revision = self.stamp.revision.wrapping_add(1);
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
