use glam::Vec3;
use super::{voxel_index, VoxelOcclusion, RADIANCE_DIM, RADIANCE_STEP, RADIANCE_VOXELS};

pub(super) const SKY_OVERHEAD_PROBES: usize = 24;

/// Resolves the dominant cardinal axis (`0 = X`, `1 = Y`, `2 = Z`) and sign (`+1` or `-1`) of a local sky vector.
pub(super) fn dominant_sky_axis(up: Vec3) -> (usize, i32) {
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

pub(super) fn axis_voxel(axis: usize, u: usize, v: usize, h: usize) -> (usize, usize, usize) {
    match axis {
        0 => (h, u, v),
        1 => (u, h, v),
        _ => (u, v, h),
    }
}

fn axis_delta(axis: usize, d: Vec3) -> (isize, isize, isize) {
    let dx = (d.x / RADIANCE_STEP).round() as isize;
    let dy = (d.y / RADIANCE_STEP).round() as isize;
    let dz = (d.z / RADIANCE_STEP).round() as isize;
    match axis {
        0 => (dy, dz, dx),
        1 => (dx, dz, dy),
        _ => (dx, dy, dz),
    }
}

fn sky_up_step(axis: usize, sign: i32) -> Vec3 {
    match (axis, sign) {
        (0, 1) => Vec3::new(RADIANCE_STEP, 0.0, 0.0),
        (0, _) => Vec3::new(-RADIANCE_STEP, 0.0, 0.0),
        (1, 1) => Vec3::new(0.0, RADIANCE_STEP, 0.0),
        (1, _) => Vec3::new(0.0, -RADIANCE_STEP, 0.0),
        (_, 1) => Vec3::new(0.0, 0.0, RADIANCE_STEP),
        _ => Vec3::new(0.0, 0.0, -RADIANCE_STEP),
    }
}

/// Polymorphic state of the cached `ColumnScan` horizon enabling incremental border-slice scrolling.
#[derive(Clone, Copy, Debug)]
enum ScanHorizon {
    Vacant,
    Anchored { origin: Vec3, axis: usize, sign: i32, world_rev: u64 },
}

/// Cached `32³` voxel solidity, `32²` overhead clearance, baked sky alpha, and scroll horizon (`4` private fields).
pub struct ColumnScan {
    solid: Vec<bool>,
    overhead_clear: Vec<bool>,
    sky_alpha: Vec<u8>,
    horizon: ScanHorizon,
}

impl ColumnScan {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(solid: Vec<bool>, overhead_clear: Vec<bool>, sky_alpha: Vec<u8>, horizon: ScanHorizon) -> Self {
        Self { solid, overhead_clear, sky_alpha, horizon }
    }

    pub fn vacant() -> Self {
        Self::new(
            vec![false; RADIANCE_VOXELS],
            vec![true; RADIANCE_DIM * RADIANCE_DIM],
            vec![255u8; RADIANCE_VOXELS],
            ScanHorizon::Vacant,
        )
    }

    pub fn solid(&self) -> &[bool] {
        &self.solid
    }

    pub fn sky_alpha(&self) -> &[u8] {
        &self.sky_alpha
    }

    pub fn rebake_sky(&mut self, bake: impl FnOnce(&[bool], &[bool], &mut [u8])) {
        bake(&self.solid, &self.overhead_clear, &mut self.sky_alpha);
    }

    fn scan_single_column(
        origin: Vec3,
        (axis, sign): (usize, i32),
        up_step: Vec3,
        (u, v): (usize, usize),
        occlusion: &dyn VoxelOcclusion,
        out_solid: &mut [bool],
    ) -> bool {
        let start_h = if sign > 0 { 0 } else { RADIANCE_DIM - 1 };
        let (bx, by, bz) = axis_voxel(axis, u, v, start_h);
        let base = origin
            + Vec3::new(bx as f32 + 0.5, by as f32 + 0.5, bz as f32 + 0.5) * RADIANCE_STEP;
        let mut col_buf = [false; RADIANCE_DIM];
        let clear = occlusion.scan_column(base, up_step, SKY_OVERHEAD_PROBES, &mut col_buf);
        for (step, &occupied) in col_buf.iter().enumerate() {
            let h = if sign > 0 { step } else { RADIANCE_DIM - 1 - step };
            let (x, y, z) = axis_voxel(axis, u, v, h);
            out_solid[voxel_index(x, y, z)] = occupied;
        }
        clear
    }

    /// Captures all `32 × 32` columns, reusing overlapping columns incrementally when scrolling horizontally.
    pub fn capture(&mut self, origin: Vec3, world_rev: u64, occlusion: &dyn VoxelOcclusion) {
        let (axis, sign) = dominant_sky_axis(occlusion.sky_axis());
        let up_step = sky_up_step(axis, sign);
        let dim_i = RADIANCE_DIM as isize;

        if let ScanHorizon::Anchored {
            origin: prev_origin,
            axis: prev_axis,
            sign: prev_sign,
            world_rev: prev_rev,
        } = self.horizon
        {
            let (du, dv, dh) = axis_delta(axis, origin - prev_origin);
            if prev_rev == world_rev
                && prev_axis == axis
                && prev_sign == sign
                && dh == 0
                && du.abs() < dim_i
                && dv.abs() < dim_i
            {
                let mut next_solid = vec![false; RADIANCE_VOXELS];
                let mut next_clear = vec![true; RADIANCE_DIM * RADIANCE_DIM];
                for u in 0..RADIANCE_DIM {
                    for v in 0..RADIANCE_DIM {
                        let su = u as isize + du;
                        let sv = v as isize + dv;
                        if su >= 0 && sv >= 0 && su < dim_i && sv < dim_i {
                            let (su, sv) = (su as usize, sv as usize);
                            next_clear[u * RADIANCE_DIM + v] = self.overhead_clear[su * RADIANCE_DIM + sv];
                            for h in 0..RADIANCE_DIM {
                                let (sx, sy, sz) = axis_voxel(axis, su, sv, h);
                                let (dx, dy, dz) = axis_voxel(axis, u, v, h);
                                next_solid[voxel_index(dx, dy, dz)] = self.solid[voxel_index(sx, sy, sz)];
                            }
                        } else {
                            next_clear[u * RADIANCE_DIM + v] = Self::scan_single_column(
                                origin,
                                (axis, sign),
                                up_step,
                                (u, v),
                                occlusion,
                                &mut next_solid,
                            );
                        }
                    }
                }
                self.solid = next_solid;
                self.overhead_clear = next_clear;
                self.horizon = ScanHorizon::Anchored { origin, axis, sign, world_rev };
                return;
            }
        }

        for u in 0..RADIANCE_DIM {
            for v in 0..RADIANCE_DIM {
                self.overhead_clear[u * RADIANCE_DIM + v] = Self::scan_single_column(
                    origin,
                    (axis, sign),
                    up_step,
                    (u, v),
                    occlusion,
                    &mut self.solid,
                );
            }
        }
        self.horizon = ScanHorizon::Anchored { origin, axis, sign, world_rev };
    }
}
