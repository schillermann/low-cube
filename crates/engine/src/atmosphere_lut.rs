use glam::{Mat4, Vec3, Vec4};

/// Edge resolution (`32 × 32`) of each face in the `24 KB` `Rgba8Unorm` sky cubemap.
pub const SKY_CUBE_FACE_DIM: u32 = 32;

/// Number of faces (`+X, -X, +Y, -Y, +Z, -Z`) in the hardware sky cubemap.
pub const SKY_CUBE_FACES: u32 = 6;

/// Full-cycle (`2 Hz`, `0.5 s`) refresh cadence across all `6` cubemap faces.
pub const SKY_LUT_INTERVAL_SECS: f32 = 0.5;

const FACE_BYTE_LEN: usize = (SKY_CUBE_FACE_DIM as usize) * (SKY_CUBE_FACE_DIM as usize) * 4;
const CUBE_BYTE_LEN: usize = FACE_BYTE_LEN * (SKY_CUBE_FACES as usize);
const COLD_FACE_MARKER: u8 = 6;

/// Focused contract evaluating sky scatter RGB + opacity along a unit world-space ray `ray_dir`.
pub trait SkyLutMedium {
    fn sample_sky_ray(&self, ray_dir: Vec3) -> [f32; 4];
}

/// Focused contract mapping normalized device coordinates `(ndc_x, ndc_y)` to world-space sky sight rays.
pub trait SkySightBasis: Copy {
    fn ray_at(&self, ndc_x: f32, ndc_y: f32) -> Vec3;
    fn uniform_rows(&self) -> [[f32; 4]; 3];
}

/// Immutable translation-free camera frustum basis (`forward + x * right + y * up`, `3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct FrustumRayBasis {
    forward: Vec3,
    right_span: Vec3,
    up_span: Vec3,
}

impl FrustumRayBasis {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(forward: Vec3, right_span: Vec3, up_span: Vec3) -> Self {
        Self { forward, right_span, up_span }
    }

    /// Extracts `(FrustumRayBasis, world_eye)` from a perspective `view_proj` without leaking clip-Z hacks.
    pub fn from_view_proj(view_proj: Mat4) -> (Self, Vec3) {
        let inv = Mat4::from_cols(
            view_proj.x_axis.with_z(0.0),
            view_proj.y_axis.with_z(0.0),
            view_proj.z_axis.with_z(0.0),
            view_proj.w_axis.with_z(1.0),
        )
        .inverse();
        let eye = (inv * Vec4::new(0.0, 0.0, 1.0, 0.0)).truncate();
        let center = (inv * Vec4::new(0.0, 0.0, 0.0, 1.0)).truncate();
        let right = (inv * Vec4::new(1.0, 0.0, 0.0, 1.0)).truncate() - center;
        let up = (inv * Vec4::new(0.0, 1.0, 0.0, 1.0)).truncate() - center;
        (Self::new(center, right, up), eye)
    }

    /// Secondary constructor for an axis-aligned forward/right/up sky sight frame.
    pub const fn aligned() -> Self {
        Self::new(Vec3::NEG_Z, Vec3::X, Vec3::Y)
    }
}

impl SkySightBasis for FrustumRayBasis {
    fn ray_at(&self, ndc_x: f32, ndc_y: f32) -> Vec3 {
        (self.forward + self.right_span * ndc_x + self.up_span * ndc_y).normalize_or_zero()
    }

    fn uniform_rows(&self) -> [[f32; 4]; 3] {
        [
            [self.forward.x, self.forward.y, self.forward.z, 0.0],
            [self.right_span.x, self.right_span.y, self.right_span.z, 0.0],
            [self.up_span.x, self.up_span.y, self.up_span.z, 0.0],
        ]
    }
}

/// Immutable WebGPU/Vulkan cubemap texel direction (`face in 0..6`, `u, v in [-1, 1]`, `3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct CubeFaceRay {
    face: u32,
    u: f32,
    v: f32,
}

impl CubeFaceRay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(face: u32, u: f32, v: f32) -> Self {
        Self { face, u, v }
    }

    /// Evaluates the unit 3D world-space ray matching WebGPU cubemap layers `+X, -X, +Y, -Y, +Z, -Z`.
    pub fn unit_direction(self) -> Vec3 {
        let raw = match self.face {
            0 => Vec3::new(1.0, -self.v, -self.u),
            1 => Vec3::new(-1.0, -self.v, self.u),
            2 => Vec3::new(self.u, 1.0, self.v),
            3 => Vec3::new(self.u, -1.0, -self.v),
            4 => Vec3::new(self.u, -self.v, 1.0),
            5 => Vec3::new(-self.u, -self.v, -1.0),
            other => panic!("Invalid cubemap face index {other} (expected 0..6)"),
        };
        raw.normalize()
    }
}

/// Focused contract baking a `32 × 32 × 6` hardware sky cubemap (`24 KB` `Rgba8Unorm`).
pub trait SkyCubeAtlas {
    fn bake_face(&mut self, face: u32, medium: &dyn SkyLutMedium);
    fn bake_all(&mut self, medium: &dyn SkyLutMedium);
    fn texel_bytes(&self) -> &[u8];
    fn dimensions(&self) -> (u32, u32, u32);
}

/// Focused contract driving paced cubemap updates for firmament rendering.
pub trait SkyCubeCadence: Send {
    fn refresh_paced(
        &mut self,
        elapsed_secs: f32,
        medium_signature: [u32; 4],
        medium: &dyn SkyLutMedium,
    ) -> bool;
    fn texel_bytes(&self) -> &[u8];
}

/// Core `32 × 32 × 6` `Rgba8Unorm` sky cubemap atlas (`1` private field).
pub struct CubemapAtlas {
    texels: Vec<u8>,
}

impl CubemapAtlas {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(texels: Vec<u8>) -> Self {
        Self { texels }
    }

    /// Secondary constructor allocating an empty `24 KB` cubemap buffer.
    pub fn cold() -> Self {
        Self::new(vec![0u8; CUBE_BYTE_LEN])
    }
}

impl SkyCubeAtlas for CubemapAtlas {
    fn bake_face(&mut self, face: u32, medium: &dyn SkyLutMedium) {
        assert!(face < SKY_CUBE_FACES, "Cubemap face {face} out of range 0..6");
        let face_base = (face as usize) * FACE_BYTE_LEN;
        let inv_dim = 1.0 / (SKY_CUBE_FACE_DIM as f32);
        for row in 0..SKY_CUBE_FACE_DIM {
            let v = ((row as f32) + 0.5) * inv_dim * 2.0 - 1.0;
            for col in 0..SKY_CUBE_FACE_DIM {
                let u = ((col as f32) + 0.5) * inv_dim * 2.0 - 1.0;
                let dir = CubeFaceRay::new(face, u, v).unit_direction();
                let rgba = medium.sample_sky_ray(dir);
                let idx = face_base + ((row * SKY_CUBE_FACE_DIM + col) as usize) * 4;
                self.texels[idx] = (rgba[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                self.texels[idx + 1] = (rgba[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                self.texels[idx + 2] = (rgba[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                self.texels[idx + 3] = (rgba[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }

    fn bake_all(&mut self, medium: &dyn SkyLutMedium) {
        for face in 0..SKY_CUBE_FACES {
            self.bake_face(face, medium);
        }
    }

    fn texel_bytes(&self) -> &[u8] {
        &self.texels
    }

    fn dimensions(&self) -> (u32, u32, u32) {
        (SKY_CUBE_FACE_DIM, SKY_CUBE_FACE_DIM, SKY_CUBE_FACES)
    }
}

/// `SkyCubeAtlas` decorator pacing CPU baking to `1` face (`1,024` rays) per tick for spike-free laptop frames (`4` private fields).
pub struct PacedCubemap<A> {
    origin: A,
    last_refresh_secs: f32,
    signature: [u32; 4],
    next_face: u8,
}

impl<A> PacedCubemap<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        origin: A,
        last_refresh_secs: f32,
        signature: [u32; 4],
        next_face: u8,
    ) -> Self {
        Self { origin, last_refresh_secs, signature, next_face }
    }
}

impl PacedCubemap<CubemapAtlas> {
    /// Secondary constructor wrapping a cold `32 × 32 × 6` `CubemapAtlas`.
    pub fn cold() -> Self {
        Self::new(CubemapAtlas::cold(), -10.0, [0; 4], COLD_FACE_MARKER)
    }
}

impl<A: SkyCubeAtlas> SkyCubeAtlas for PacedCubemap<A> {
    fn bake_face(&mut self, face: u32, medium: &dyn SkyLutMedium) {
        self.origin.bake_face(face, medium);
    }

    fn bake_all(&mut self, medium: &dyn SkyLutMedium) {
        self.origin.bake_all(medium);
    }

    fn texel_bytes(&self) -> &[u8] {
        self.origin.texel_bytes()
    }

    fn dimensions(&self) -> (u32, u32, u32) {
        self.origin.dimensions()
    }
}

impl<A: SkyCubeAtlas + Send> SkyCubeCadence for PacedCubemap<A> {
    fn refresh_paced(
        &mut self,
        elapsed_secs: f32,
        medium_signature: [u32; 4],
        medium: &dyn SkyLutMedium,
    ) -> bool {
        let cold = self.next_face >= COLD_FACE_MARKER;
        let sig_changed = self.signature != medium_signature;
        if cold || sig_changed {
            self.origin.bake_all(medium);
            self.last_refresh_secs = elapsed_secs;
            self.signature = medium_signature;
            self.next_face = 0;
            return true;
        }
        let face_interval = SKY_LUT_INTERVAL_SECS / (SKY_CUBE_FACES as f32);
        if (elapsed_secs - self.last_refresh_secs).abs() < face_interval {
            return false;
        }
        let face = u32::from(self.next_face);
        self.origin.bake_face(face, medium);
        self.last_refresh_secs = elapsed_secs;
        self.next_face = (self.next_face + 1) % (SKY_CUBE_FACES as u8);
        true
    }

    fn texel_bytes(&self) -> &[u8] {
        self.origin.texel_bytes()
    }
}
