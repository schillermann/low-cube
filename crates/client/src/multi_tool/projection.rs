use glam::Vec3;
use world::{AimedFace, MeshTarget, PlannedMount, Quad};
use crate::attire::{FacetedSolid, LimbFrame, TaperedPrism};

const HOLO_CYAN: Vec3 = Vec3::new(0.24, 0.94, 1.08);
const HOLO_CORE: Vec3 = Vec3::new(0.68, 1.00, 1.12);
const BASE_LIFT: f32 = 0.004;
const FACE_INSET: f32 = 0.012;
const FRAME_BORDER: f32 = 0.042;
const DIEGETIC_GLOW: f32 = 0.70;
const HOLO_FACE_TINT: f32 = -8.14;
const APEX_RADIUS: f32 = 0.012;
const AIM_PYRAMID_ALPHA: f32 = 0.10;
const EXTRACT_ALPHA_BOOST: f32 = 0.22;

/// Narrow polymorphic contract for diegetic Multi-Tool holo projections composed via decorators.
pub trait HoloProjection {
    fn project(&self, target: &mut dyn MeshTarget);
}

/// Null-Object `HoloProjection` emitting zero geometry when hands are free or aiming into open space.
#[derive(Clone, Copy, Debug)]
pub struct SilentProjection;

impl SilentProjection {
    /// Primary constructor doing nothing except returning the silent projection.
    pub const fn new() -> Self {
        Self
    }
}

impl HoloProjection for SilentProjection {
    fn project(&self, _target: &mut dyn MeshTarget) {}
}

/// `MeshTarget` decorator routing Multi-Tool holo geometry into glowing or translucent pass bands (`3` fields).
struct NozzleTintTarget<'a> {
    tint: Vec3,
    glow: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> NozzleTintTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(tint: Vec3, glow: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { tint, glow, origin }
    }

    fn glowing(tint: Vec3, origin: &'a mut dyn MeshTarget) -> Self {
        Self::new(tint, DIEGETIC_GLOW, origin)
    }
}

impl MeshTarget for NozzleTintTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = self.glow;
        let tinted = quad.transfer(|v0, v1, v2, v3, n, col| {
            let mixed = col.lerp(self.tint, 0.35);
            Quad::glowing(v0, v1, v2, v3, n, mixed, glow)
        });
        self.origin.push_quad(tinted);
    }
}

/// Targeted-face holo-marking lifting cleanly above 3D surface relief with frame, corner accents, and translucent fill (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct FaceGlowProjection {
    face: AimedFace,
    tint: Vec3,
    pulse: f32,
}

impl FaceGlowProjection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(face: AimedFace, tint: Vec3, pulse: f32) -> Self {
        Self { face, tint, pulse }
    }

    pub const fn cyan(face: AimedFace, pulse: f32) -> Self {
        Self::new(face, HOLO_CYAN, pulse)
    }

    fn emit_strip(a0: Vec3, a1: Vec3, b1: Vec3, b0: Vec3, normal: Vec3, col: Vec3, target: &mut dyn MeshTarget) {
        target.push_quad(Quad::glowing(a0, a1, b1, b0, normal, col, DIEGETIC_GLOW));
    }
}

impl HoloProjection for FaceGlowProjection {
    fn project(&self, target: &mut dyn MeshTarget) {
        let shimmer = 0.84 + 0.16 * (self.pulse * std::f32::consts::TAU).sin();
        let col = self.tint * shimmer;
        let wall_col = col * 0.82;
        let top_lift = self.face.surface_clearance();
        let outer_top = self.face.corners(FACE_INSET, top_lift);
        let inner_top = self.face.corners(FACE_INSET + FRAME_BORDER, top_lift);
        let outer_bot = self.face.corners(FACE_INSET, BASE_LIFT);
        let inner_bot = self.face.corners(FACE_INSET + FRAME_BORDER, BASE_LIFT);
        let normal = self.face.transfer(|_, n, _, _| n);
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            Self::emit_strip(outer_top[idx], outer_top[next], inner_top[next], inner_top[idx], normal, col, target);
            let out_n = (outer_bot[next] - outer_bot[idx]).cross(normal).normalize_or_zero();
            let side_n = if out_n.length_squared() > 0.5 { out_n } else { normal };
            Self::emit_strip(outer_bot[idx], outer_bot[next], outer_top[next], outer_top[idx], side_n, wall_col, target);
            Self::emit_strip(inner_top[idx], inner_top[next], inner_bot[next], inner_bot[idx], -side_n, wall_col, target);
        }
        // Subtle corner diamond accents atop the thickened holo-frame
        let accents = self.face.corners(0.085, top_lift + 0.002);
        let core = self.face.corners(0.115, top_lift + 0.002);
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            let mid_a = accents[idx].lerp(accents[next], 0.22);
            let mid_b = core[idx].lerp(core[next], 0.22);
            Self::emit_strip(accents[idx], mid_a, mid_b, core[idx], normal, col * 1.08, target);
        }
        // Translucent cyan holo-pane across the targeted face
        target.push_quad(Quad::glowing(inner_top[0], inner_top[1], inner_top[2], inner_top[3], normal, col, HOLO_FACE_TINT));
    }
}

/// `MeshTarget` decorator brightening and pulsing translucent holo-band quads during active extraction (`2` fields).
struct RadiantBandTarget<'a> {
    pulse: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> RadiantBandTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(pulse: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { pulse, origin }
    }
}

impl MeshTarget for RadiantBandTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let brightened = if quad.radiate(|g| g < -7.5) {
            let base_alpha = quad.radiate(|g| (-g - 8.0).clamp(0.04, 0.50));
            let next_alpha = (base_alpha + EXTRACT_ALPHA_BOOST * self.pulse).clamp(0.04, 0.50);
            quad.transfer(|v0, v1, v2, v3, n, col| {
                let lit = col.lerp(HOLO_CORE, 0.78 * self.pulse) * (1.0 + 0.25 * self.pulse);
                Quad::glowing(v0, v1, v2, v3, n, lit, -(8.0 + next_alpha))
            })
        } else {
            quad
        };
        self.origin.push_quad(brightened);
    }
}

/// `HoloProjection` decorator projecting a translucent 4-sided holo-pyramid from Multi-Tool nozzle to aimed face (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct PyramidBeamProjection<P> {
    origin: P,
    muzzle: Vec3,
    face: AimedFace,
}

impl<P> PyramidBeamProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, muzzle: Vec3, face: AimedFace) -> Self {
        Self { origin, muzzle, face }
    }
}

impl<P: HoloProjection> HoloProjection for PyramidBeamProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.origin.project(target);
        let lift = self.face.surface_clearance();
        let center = self.face.surface_point(0.0, 0.0, lift);
        let axis = center - self.muzzle;
        if axis.length_squared() < 1e-4 {
            return;
        }
        let dir = axis.normalize();
        let base = self.face.corners(FACE_INSET, lift);
        let tip: [Vec3; 4] = core::array::from_fn(|idx| {
            let offset = base[idx] - center;
            let radial = (offset - dir * offset.dot(dir)).normalize_or_zero();
            self.muzzle + radial * APEX_RADIUS
        });
        let glow = -(8.0 + AIM_PYRAMID_ALPHA);
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            let side_n = (base[idx] - tip[idx]).cross(base[next] - base[idx]).normalize_or_zero();
            let normal = if side_n.length_squared() > 0.5 { side_n } else { dir };
            target.push_quad(Quad::glowing(tip[idx], tip[next], base[next], base[idx], normal, HOLO_CYAN, glow));
        }
    }
}

/// `HoloProjection` decorator brightening and pulsing translucent holo surfaces during active mining (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct BrightenedProjection<P> {
    origin: P,
    phase: f32,
}

impl<P> BrightenedProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, phase: f32) -> Self {
        Self { origin, phase }
    }
}

impl<P: HoloProjection> HoloProjection for BrightenedProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        let pulse = 0.92 + 0.08 * (self.phase * std::f32::consts::TAU * 2.0).sin();
        let mut radiant = RadiantBandTarget::new(pulse, target);
        self.origin.project(&mut radiant);
    }
}

/// `HoloProjection` decorator streaming detaching material particles from the targeted face to the Multi-Tool (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ExtractionParticles<P> {
    origin: P,
    muzzle: Vec3,
    face: AimedFace,
    phase: f32,
}

impl<P> ExtractionParticles<P> {
    const STREAM_SLOTS: [(f32, f32, f32, f32); 8] = [
        (-0.62, -0.48, 0.000, 0.022),
        (0.58, -0.52, 0.125, 0.019),
        (-0.54, 0.56, 0.250, 0.021),
        (0.64, 0.44, 0.375, 0.018),
        (0.04, -0.68, 0.500, 0.020),
        (-0.70, 0.08, 0.625, 0.017),
        (0.68, -0.06, 0.750, 0.021),
        (-0.12, 0.66, 0.875, 0.019),
    ];

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, muzzle: Vec3, face: AimedFace, phase: f32) -> Self {
        Self { origin, muzzle, face, phase }
    }
}

impl<P: HoloProjection> HoloProjection for ExtractionParticles<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.origin.project(target);
        let (col_a, col_b) = self.face.medium().debris_tones();
        let (_, normal, (ax, ay), _) = self.face.transfer(|c, n, axes, m| (c, n, axes, m));
        let lift = self.face.surface_clearance();
        let world_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
        let mut tinted = NozzleTintTarget::glowing(HOLO_CYAN, target);
        for (idx, &(su, sv, offset, base_rad)) in Self::STREAM_SLOTS.iter().enumerate() {
            let t = (self.phase + offset) % 1.0;
            let start = self.face.surface_point(su, sv, lift + 0.008);
            let control = start + normal * 0.26 + (ax * su + ay * sv) * 0.05;
            let inv = 1.0 - t;
            // Quadratic Bezier detaching cleanly off the block face and converging into the Multi-Tool nozzle
            let pos = start * (inv * inv) + control * (2.0 * inv * t) + self.muzzle * (t * t);
            let rad = base_rad * (1.0 - 0.55 * t);
            let tone = if idx % 2 == 0 { col_a } else { col_b };
            let dir = (self.muzzle - pos).normalize_or_zero();
            let tip = pos + dir * (rad * 2.2);
            TaperedPrism::new(4, pos, tip, rad, rad, rad * 0.65, rad * 0.65, tone)
                .emit(&world_frame, true, &mut tinted);
        }
    }
}

/// `HoloProjection` displaying the selected Construct-mode block as a luminous 3D holoblock (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct BuildBlockProjection {
    planned: PlannedMount,
}

impl BuildBlockProjection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(planned: PlannedMount) -> Self {
        Self { planned }
    }
}

impl HoloProjection for BuildBlockProjection {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.planned.emit_hologram(target);
    }
}
