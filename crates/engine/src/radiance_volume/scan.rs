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

    pub fn overhead_clear(&self) -> &[bool] {
        &self.overhead_clear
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

    fn voxel_center(origin: Vec3, axis: usize, u: usize, v: usize, h: usize) -> Vec3 {
        let (x, y, z) = axis_voxel(axis, u, v, h);
        origin + Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * RADIANCE_STEP
    }

    fn probe_overhead(
        origin: Vec3,
        (axis, sign): (usize, i32),
        up_step: Vec3,
        (u, v): (usize, usize),
        start_probe: usize,
        occlusion: &dyn VoxelOcclusion,
    ) -> bool {
        let top_h = if sign > 0 { RADIANCE_DIM - 1 } else { 0 };
        let top_center = Self::voxel_center(origin, axis, u, v, top_h);
        for probe in start_probe..SKY_OVERHEAD_PROBES {
            if occlusion.opaque_voxel(top_center + up_step * ((probe + 1) as f32)) {
                return false;
            }
        }
        true
    }

    fn shifted_column_clear(
        &self,
        origin: Vec3,
        (axis, sign): (usize, i32),
        up_step: Vec3,
        (u, v, su, sv): (usize, usize, usize, usize),
        signed_dh: isize,
        occlusion: &dyn VoxelOcclusion,
    ) -> bool {
        let old_clear = self.overhead_clear[su * RADIANCE_DIM + sv];
        if signed_dh == 0 {
            return old_clear;
        }
        if signed_dh < 0 {
            let drop_count = (-signed_dh) as usize;
            if old_clear {
                let top_clear = ((RADIANCE_DIM - drop_count)..RADIANCE_DIM).all(|step| {
                    let h = if sign > 0 { step } else { RADIANCE_DIM - 1 - step };
                    let (x, y, z) = axis_voxel(axis, su, sv, h);
                    !self.solid[voxel_index(x, y, z)]
                });
                if top_clear {
                    return true;
                }
            }
            return Self::probe_overhead(origin, (axis, sign), up_step, (u, v), 0, occlusion);
        }
        let rise_count = signed_dh as usize;
        let top_h = if sign > 0 { RADIANCE_DIM - 1 } else { 0 };
        let (tx, ty, tz) = axis_voxel(axis, u, v, top_h);
        if self.solid[voxel_index(tx, ty, tz)] {
            return false;
        }
        let start = if old_clear && rise_count <= SKY_OVERHEAD_PROBES {
            SKY_OVERHEAD_PROBES - rise_count
        } else {
            0
        };
        Self::probe_overhead(origin, (axis, sign), up_step, (u, v), start, occlusion)
    }

    fn scroll_in_place(
        &mut self,
        origin: Vec3,
        (axis, sign): (usize, i32),
        up_step: Vec3,
        (du, dv, dh): (isize, isize, isize),
        occlusion: &dyn VoxelOcclusion,
    ) {
        let dim_i = RADIANCE_DIM as isize;
        let signed_dh = dh * (sign as isize);
        for u_step in 0..RADIANCE_DIM {
            let u = if du >= 0 { u_step } else { RADIANCE_DIM - 1 - u_step };
            let su = u as isize + du;
            for v_step in 0..RADIANCE_DIM {
                let v = if dv >= 0 { v_step } else { RADIANCE_DIM - 1 - v_step };
                let sv = v as isize + dv;
                if su >= 0 && sv >= 0 && su < dim_i && sv < dim_i {
                    let (su, sv) = (su as usize, sv as usize);
                    let pre_clear = (signed_dh <= 0).then(|| {
                        self.shifted_column_clear(origin, (axis, sign), up_step, (u, v, su, sv), signed_dh, occlusion)
                    });
                    for h_step in 0..RADIANCE_DIM {
                        let h = if dh >= 0 { h_step } else { RADIANCE_DIM - 1 - h_step };
                        let sh = h as isize + dh;
                        let (dx, dy, dz) = axis_voxel(axis, u, v, h);
                        let dst = voxel_index(dx, dy, dz);
                        self.solid[dst] = if sh >= 0 && sh < dim_i {
                            let (sx, sy, sz) = axis_voxel(axis, su, sv, sh as usize);
                            self.solid[voxel_index(sx, sy, sz)]
                        } else {
                            occlusion.opaque_voxel(Self::voxel_center(origin, axis, u, v, h))
                        };
                    }
                    self.overhead_clear[u * RADIANCE_DIM + v] = pre_clear.unwrap_or_else(|| {
                        self.shifted_column_clear(origin, (axis, sign), up_step, (u, v, su, sv), signed_dh, occlusion)
                    });
                } else {
                    self.overhead_clear[u * RADIANCE_DIM + v] =
                        Self::scan_single_column(origin, (axis, sign), up_step, (u, v), occlusion, &mut self.solid);
                }
            }
        }
    }

    /// Captures all `32 × 32` columns, scrolling in-place in 3D with zero heap allocations.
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
                && du.abs() < dim_i
                && dv.abs() < dim_i
                && dh.abs() < dim_i
            {
                self.scroll_in_place(origin, (axis, sign), up_step, (du, dv, dh), occlusion);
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
