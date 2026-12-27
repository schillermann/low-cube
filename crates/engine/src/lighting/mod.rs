mod cluster;

use glam::{Mat4, Vec3};
pub use self::cluster::{HoloAuraTarget, LuminanceHarvestTarget, PointLightCluster};

/// Compact `1024 × 1024` near-field directional Sun shadow map resolution (`4 MB` `Depth32Float`).
pub const SUN_SHADOW_MAP_DIM: u32 = 1024;

/// Strict forward point-light ceiling (`<= 16` active lights: `HelmetLamp`, `ArcFurnace`, crane floodlights, thrusters).
pub const MAX_POINT_LIGHTS: usize = 16;

const OMNI_DIR_COS: [f32; 4] = [0.0, 0.0, 0.0, -1.0];
const OMNI_COS_THRESHOLD: f32 = -0.99;

/// GPU-aligned omnidirectional point light or directional spotlight cone (`48 Bytes`, `3` private fields).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLightEntry {
    pos_radius: [f32; 4],
    color_intensity: [f32; 4],
    dir_cos: [f32; 4],
}

impl PointLightEntry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pos_radius: [f32; 4], color_intensity: [f32; 4], dir_cos: [f32; 4]) -> Self {
        Self { pos_radius, color_intensity, dir_cos }
    }

    pub const fn unlit() -> Self {
        Self::new([0.0; 4], [0.0; 4], OMNI_DIR_COS)
    }

    pub const fn emitter(position: Vec3, radius: f32, color: Vec3, intensity: f32) -> Self {
        Self::new(
            [position.x, position.y, position.z, radius],
            [color.x, color.y, color.z, intensity],
            OMNI_DIR_COS,
        )
    }

    pub fn spotlight(
        position: Vec3,
        direction: Vec3,
        cos_outer: f32,
        radius: f32,
        color: Vec3,
        intensity: f32,
    ) -> Self {
        let dir = direction
            .try_normalize()
            .expect("spotlight direction must be finite and non-zero");
        Self::new(
            [position.x, position.y, position.z, radius],
            [color.x, color.y, color.z, intensity],
            [dir.x, dir.y, dir.z, cos_outer.clamp(-1.0, 0.99)],
        )
    }

    pub fn position(self) -> Vec3 {
        Vec3::new(self.pos_radius[0], self.pos_radius[1], self.pos_radius[2])
    }

    pub const fn radius(self) -> f32 {
        self.pos_radius[3]
    }

    pub const fn directional(self) -> bool {
        self.dir_cos[3] > OMNI_COS_THRESHOLD
    }

    pub fn radiance(self) -> (Vec3, f32) {
        (
            Vec3::new(self.color_intensity[0], self.color_intensity[1], self.color_intensity[2]),
            self.color_intensity[3],
        )
    }

    pub(super) const fn raw_triad(self) -> [[f32; 4]; 3] {
        [self.pos_radius, self.color_intensity, self.dir_cos]
    }

    /// Evaluates smooth directional cone attenuation (`1.0` for omnidirectional emitters).
    pub fn cone_weight(self, to_target_unit: Vec3) -> f32 {
        if !self.directional() {
            return 1.0;
        }
        let cos_outer = self.dir_cos[3];
        let axis = Vec3::new(self.dir_cos[0], self.dir_cos[1], self.dir_cos[2]);
        let cos_inner = (cos_outer + 0.16).min(0.995);
        let t = ((axis.dot(to_target_unit) - cos_outer) / (cos_inner - cos_outer).max(1e-4)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    pub fn cone_hash(self) -> u64 {
        if !self.directional() {
            return 0;
        }
        let q = |v: f32| (v * 16.0).round() as i64 as u64;
        q(self.dir_cos[0])
            ^ q(self.dir_cos[1]).rotate_left(11)
            ^ q(self.dir_cos[2]).rotate_left(23)
            ^ q(self.dir_cos[3]).rotate_left(37)
    }

    pub(super) fn coincides_with(self, other: Self) -> bool {
        if self.position().distance_squared(other.position()) >= 0.85 {
            return false;
        }
        if self.directional() != other.directional() {
            return false;
        }
        if !self.directional() {
            return true;
        }
        let a = Vec3::new(self.dir_cos[0], self.dir_cos[1], self.dir_cos[2]);
        let b = Vec3::new(other.dir_cos[0], other.dir_cos[1], other.dir_cos[2]);
        a.dot(b) > 0.85
    }

    pub fn recentered(self, shift: impl FnOnce(Vec3) -> Vec3) -> Self {
        let rel = shift(self.position());
        Self::new([rel.x, rel.y, rel.z, self.pos_radius[3]], self.color_intensity, self.dir_cos)
    }
}

/// Directional shadow-casting helmet spotlight cone (`2` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotlightBeam {
    origin_range: [f32; 4],
    dir_intensity: [f32; 4],
}

impl SpotlightBeam {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin_range: [f32; 4], dir_intensity: [f32; 4]) -> Self {
        Self { origin_range, dir_intensity }
    }

    pub const fn extinguished() -> Self {
        Self::new([0.0; 4], [0.0; 4])
    }

    pub fn illuminated(origin: Vec3, direction: Vec3, range: f32, intensity: f32) -> Self {
        let dir = direction.try_normalize().unwrap_or(Vec3::NEG_Z);
        Self::new(
            [origin.x, origin.y, origin.z, range.max(0.5)],
            [dir.x, dir.y, dir.z, intensity.max(0.0)],
        )
    }

    pub const fn active(self) -> bool {
        self.dir_intensity[3] > 0.001
    }

    pub const fn bounced_lux(self) -> f32 {
        if self.active() {
            self.dir_intensity[3] * 0.22
        } else {
            0.0
        }
    }

    pub fn recentered(self, shift: impl FnOnce(Vec3) -> Vec3) -> Self {
        if !self.active() {
            return self;
        }
        let pos = Vec3::new(self.origin_range[0], self.origin_range[1], self.origin_range[2]);
        let rel = shift(pos);
        Self::new([rel.x, rel.y, rel.z, self.origin_range[3]], self.dir_intensity)
    }

    pub const fn raw_pair(self) -> [[f32; 4]; 2] {
        [self.origin_range, self.dir_intensity]
    }

    /// Builds a tight `[0, 1]` WebGPU perspective shadow matrix covering the `spot_cos > 0.80` helmet cone.
    pub fn shadow_view_proj(self, up_hint: Vec3) -> Mat4 {
        let origin = Vec3::new(self.origin_range[0], self.origin_range[1], self.origin_range[2]);
        let dir = Vec3::new(self.dir_intensity[0], self.dir_intensity[1], self.dir_intensity[2])
            .try_normalize()
            .unwrap_or(Vec3::NEG_Z);
        let up_norm = up_hint.try_normalize().unwrap_or(Vec3::Y);
        let up = if dir.dot(up_norm).abs() > 0.96 {
            if dir.y.abs() > 0.96 { Vec3::Z } else { Vec3::Y }
        } else {
            up_norm
        };
        let range = self.origin_range[3].max(1.0);
        let view = Mat4::look_at_rh(origin, origin + dir, up);
        let proj = Mat4::perspective_rh(78.0_f32.to_radians(), 1.0, 0.18, range);
        proj * view
    }
}

/// Texel-snapped `1024²` orthographic directional Sun shadow cascade (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct SunShadowCascade {
    half_extent: f32,
    depth_span: f32,
}

impl SunShadowCascade {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(half_extent: f32, depth_span: f32) -> Self {
        Self { half_extent, depth_span }
    }

    pub const fn near_field() -> Self {
        Self::new(48.0, 96.0)
    }

    /// Builds a `[0, 1]` WebGPU depth orthographic light-space matrix snapped to `1024²` shadow texels.
    pub fn light_view_proj(self, viewer: Vec3, sun_dir: Vec3) -> Mat4 {
        let dir = sun_dir.try_normalize().unwrap_or(Vec3::Y);
        let up_ref = if dir.y.abs() > 0.94 { Vec3::Z } else { Vec3::Y };
        let light_pos = viewer + dir * (self.depth_span * 0.5);
        let raw_view = Mat4::look_at_rh(light_pos, viewer, up_ref);
        let texel_world = (self.half_extent * 2.0) / (SUN_SHADOW_MAP_DIM as f32);
        let mut proj = Mat4::orthographic_rh(
            -self.half_extent,
            self.half_extent,
            -self.half_extent,
            self.half_extent,
            0.5,
            self.depth_span,
        );
        let origin_ls = raw_view.transform_point3(Vec3::ZERO);
        let snapped_x = (origin_ls.x / texel_world).round() * texel_world;
        let snapped_y = (origin_ls.y / texel_world).round() * texel_world;
        proj.w_axis.x += (snapped_x - origin_ls.x) / self.half_extent;
        proj.w_axis.y += (snapped_y - origin_ls.y) / self.half_extent;
        proj * raw_view
    }
}
