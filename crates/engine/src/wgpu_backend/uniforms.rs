use glam::{Mat4, Vec3};
use crate::exposure::VisorExposure;
use crate::lighting::{PointLightCluster, SpotlightBeam};

/// `768-Byte` (`48 × vec4<f32>`) `@group(0) @binding(0)` scene globals uniform block (`3` private fields).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SceneUniformBlock {
    matrices: [[f32; 4]; 8],
    vectors: [[f32; 4]; 8],
    lights: [[f32; 4]; 32],
}

impl SceneUniformBlock {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        matrices: [[f32; 4]; 8],
        vectors: [[f32; 4]; 8],
        lights: [[f32; 4]; 32],
    ) -> Self {
        Self { matrices, vectors, lights }
    }

    pub fn composed(
        (view_proj, light_vp): (Mat4, Mat4),
        (sun_dir, shadow_strength): (Vec3, f32),
        (cam_pos, up_axis, haze): (Vec3, Vec3, f32),
        vol_origin_inv: [f32; 4],
        (beam, exposure, holo_time): (SpotlightBeam, VisorExposure, f32),
        cluster: &PointLightCluster,
    ) -> Self {
        let vp_c = view_proj.to_cols_array_2d();
        let lv_c = light_vp.to_cols_array_2d();
        let matrices = [vp_c[0], vp_c[1], vp_c[2], vp_c[3], lv_c[0], lv_c[1], lv_c[2], lv_c[3]];
        let [lamp_pos_range, lamp_dir_int] = beam.raw_pair();
        let vectors = [
            [sun_dir.x, sun_dir.y, sun_dir.z, shadow_strength],
            [cam_pos.x, cam_pos.y, cam_pos.z, cluster.active_count() as f32],
            [up_axis.x, up_axis.y, up_axis.z, haze],
            vol_origin_inv,
            lamp_pos_range,
            lamp_dir_int,
            exposure.uniform_vec(),
            [holo_time, 0.0, 0.0, 0.0],
        ];
        let mut lights = [[0.0; 4]; 32];
        for (i, entry) in cluster.entries().iter().enumerate() {
            let bytes: &[[f32; 4]; 2] = unsafe { &*(entry as *const _ as *const [[f32; 4]; 2]) };
            lights[i * 2] = bytes[0];
            lights[i * 2 + 1] = bytes[1];
        }
        Self::new(matrices, vectors, lights)
    }

    pub fn raw_bytes(&self) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(
                (self as *const Self).cast::<u8>(),
                core::mem::size_of::<Self>(),
            )
        }
    }
}

/// `80-Byte` storage-buffer `@group(1) @binding(0)` patch transform & quantization step (`1` private field).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PatchFrameUniform {
    model_and_origin: [[f32; 4]; 5],
}

impl PatchFrameUniform {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(model_and_origin: [[f32; 4]; 5]) -> Self {
        Self { model_and_origin }
    }

    pub fn from_pose(model: Mat4, origin_step: [f32; 4]) -> Self {
        let m = model.to_cols_array_2d();
        Self::new([m[0], m[1], m[2], m[3], origin_step])
    }
}

/// `288-Byte` (`18 × vec4<f32>`) `@group(0) @binding(0)` celestial firmament uniform block (`3` private fields).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FirmamentUniform {
    frustum_basis: [[f32; 4]; 3],
    params: [[f32; 4]; 7],
    planet_cubes: [[f32; 4]; 8],
}

impl FirmamentUniform {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        frustum_basis: [[f32; 4]; 3],
        params: [[f32; 4]; 7],
        planet_cubes: [[f32; 4]; 8],
    ) -> Self {
        Self { frustum_basis, params, planet_cubes }
    }

    pub const fn dormant() -> Self {
        Self::new([[0.0; 4]; 3], [[0.0; 4]; 7], [[0.0; 4]; 8])
    }

    pub fn raw_bytes(&self) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(
                (self as *const Self).cast::<u8>(),
                core::mem::size_of::<Self>(),
            )
        }
    }
}

/// `256-Byte` dynamic-offset monitor blit uniform (`2` private fields).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AlignedMonitorUniform {
    rect_and_uv: [[f32; 4]; 2],
    alignment_pad: [[f32; 4]; 14],
}

impl AlignedMonitorUniform {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(rect_and_uv: [[f32; 4]; 2], alignment_pad: [[f32; 4]; 14]) -> Self {
        Self { rect_and_uv, alignment_pad }
    }

    pub const fn tile(dst_rect: [f32; 4], uv_span: [f32; 2], phosphor_mix: f32) -> Self {
        Self::new([dst_rect, [uv_span[0], uv_span[1], phosphor_mix, 0.0]], [[0.0; 4]; 14])
    }
}

/// `128-Byte` uniform carrying camera-relative `view_proj` and 4 world corners for the 3D cockpit flatscreen (`2` fields).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CockpitScreenUniform {
    view_proj: [[f32; 4]; 4],
    corners: [[f32; 4]; 4],
}

impl CockpitScreenUniform {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(view_proj: [[f32; 4]; 4], corners: [[f32; 4]; 4]) -> Self {
        Self { view_proj, corners }
    }

    pub fn from_quad(view_proj: Mat4, corners: [Vec3; 4]) -> Self {
        Self::new(
            view_proj.to_cols_array_2d(),
            [
                [corners[0].x, corners[0].y, corners[0].z, 1.0],
                [corners[1].x, corners[1].y, corners[1].z, 1.0],
                [corners[2].x, corners[2].y, corners[2].z, 1.0],
                [corners[3].x, corners[3].y, corners[3].z, 1.0],
            ],
        )
    }

    pub fn raw_bytes(&self) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(
                (self as *const Self).cast::<u8>(),
                core::mem::size_of::<Self>(),
            )
        }
    }
}
