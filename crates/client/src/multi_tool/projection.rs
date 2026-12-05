use glam::Vec3;
use world::{AimedFace, MeshTarget, PlannedMount, Quad};
use crate::attire::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};

const HOLO_CYAN: Vec3 = Vec3::new(0.24, 0.94, 1.08);
const HOLO_CORE: Vec3 = Vec3::new(0.68, 1.00, 1.12);
const FACE_LIFT: f32 = 0.008;
const FRAME_BORDER: f32 = 0.042;
const DIEGETIC_GLOW: f32 = 0.70;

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

/// `MeshTarget` decorator clamping Multi-Tool holo geometry into the diegetic self-lit glow band (`2` fields).
struct NozzleTintTarget<'a> {
    tint: Vec3,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> NozzleTintTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(tint: Vec3, origin: &'a mut dyn MeshTarget) -> Self {
        Self { tint, origin }
    }
}

impl MeshTarget for NozzleTintTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let tinted = quad.transfer(|v0, v1, v2, v3, n, col| {
            let mixed = col.lerp(self.tint, 0.35);
            Quad::glowing(v0, v1, v2, v3, n, mixed, DIEGETIC_GLOW)
        });
        self.origin.push_quad(tinted);
    }
}

/// Subtle targeted-face holo-frame illuminating strictly the aimed block face without a full beam (`3` fields).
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
        let outer = self.face.corners(0.012, FACE_LIFT);
        let inner = self.face.corners(0.012 + FRAME_BORDER, FACE_LIFT);
        let normal = self.face.transfer(|_, n, _, _| n);
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            Self::emit_strip(outer[idx], outer[next], inner[next], inner[idx], normal, col, target);
        }
        // Subtle corner diamond accents inside the targeted face only
        let accents = self.face.corners(0.085, FACE_LIFT + 0.002);
        let core = self.face.corners(0.115, FACE_LIFT + 0.002);
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            let mid_a = accents[idx].lerp(accents[next], 0.22);
            let mid_b = core[idx].lerp(core[next], 0.22);
            Self::emit_strip(accents[idx], mid_a, mid_b, core[idx], normal, col * 1.08, target);
        }
    }
}

/// `HoloProjection` decorator projecting the active excavation holo-beam from muzzle to targeted face (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ActiveBeamProjection<P> {
    origin: P,
    muzzle: Vec3,
    face: AimedFace,
    phase: f32,
}

impl<P> ActiveBeamProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, muzzle: Vec3, face: AimedFace, phase: f32) -> Self {
        Self { origin, muzzle, face, phase }
    }
}

impl<P: HoloProjection> HoloProjection for ActiveBeamProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.origin.project(target);
        let impact = self.face.surface_point(0.0, 0.0, FACE_LIFT + 0.010);
        if (impact - self.muzzle).length_squared() < 1e-4 {
            return;
        }
        let world_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
        let pulse = 0.88 + 0.12 * (self.phase * std::f32::consts::TAU * 2.0).sin();
        let mut tinted = NozzleTintTarget::new(HOLO_CYAN, target);
        AxialLimb::new(self.muzzle, impact, 0.009 * pulse, 0.016 * pulse, HOLO_CORE)
            .emit(&world_frame, false, &mut tinted);
        AxialLimb::new(self.muzzle, impact, 0.018 * pulse, 0.032 * pulse, HOLO_CYAN)
            .emit(&world_frame, false, &mut tinted);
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
        let world_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
        let mut tinted = NozzleTintTarget::new(HOLO_CYAN, target);
        for (idx, &(su, sv, offset, base_rad)) in Self::STREAM_SLOTS.iter().enumerate() {
            let t = (self.phase + offset) % 1.0;
            let start = self.face.surface_point(su, sv, FACE_LIFT + 0.008);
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
