use glam::Vec3;
use world::{AimedFace, MeshTarget, Quad};
use crate::attire::{FacetedSolid, LimbFrame, TaperedPrism};

pub(super) const DRILL_AMBER: Vec3 = Vec3::new(0.96, 0.68, 0.24);
pub(super) const HOLO_CRIMSON: Vec3 = Vec3::new(1.06, 0.22, 0.20);
const SPARK_CORE: Vec3 = Vec3::new(1.00, 0.86, 0.48);
const BASE_LIFT: f32 = 0.004;
const FACE_INSET: f32 = 0.014;
const FRAME_BORDER: f32 = 0.032;
const DIEGETIC_GLOW: f32 = 0.56;
const SPRAY_ALPHA_BAND: f32 = -8.12;
const APEX_RADIUS: f32 = 0.010;

/// Narrow polymorphic contract for diegetic industrial tool targeting & particle projections.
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

/// `MeshTarget` decorator re-tinting projected quads to a uniform alert or pigment swatch color (`2` fields).
struct TintTarget<'a> {
    tint: Vec3,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> TintTarget<'a> {
    fn new(tint: Vec3, origin: &'a mut dyn MeshTarget) -> Self {
        Self { tint, origin }
    }
}

impl MeshTarget for TintTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let tint = self.tint;
        let tinted = quad.transfer(|v0, v1, v2, v3, n, _| {
            quad.radiate(|glow| Quad::glowing(v0, v1, v2, v3, n, tint, glow))
        });
        self.origin.push_quad(tinted);
    }
}

/// `HoloProjection` decorator overriding any wrapped projection's color tint (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct TintedProjection<P> {
    origin: P,
    tint: Vec3,
}

impl<P> TintedProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, tint: Vec3) -> Self {
        Self { origin, tint }
    }

    pub const fn crimson_warning(origin: P) -> Self {
        Self::new(origin, HOLO_CRIMSON)
    }
}

impl<P: HoloProjection> HoloProjection for TintedProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        let mut tinted = TintTarget::new(self.tint, target);
        self.origin.project(&mut tinted);
    }
}

/// Grounded industrial target bracket framing an aimed surface face (`3` fields).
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

    pub const fn amber(face: AimedFace, pulse: f32) -> Self {
        Self::new(face, DRILL_AMBER, pulse)
    }

    fn emit_strip(a0: Vec3, a1: Vec3, b1: Vec3, b0: Vec3, normal: Vec3, col: Vec3, target: &mut dyn MeshTarget) {
        target.push_quad(Quad::glowing(a0, a1, b1, b0, normal, col, DIEGETIC_GLOW));
    }
}

impl HoloProjection for FaceGlowProjection {
    fn project(&self, target: &mut dyn MeshTarget) {
        let shimmer = 0.86 + 0.14 * (self.pulse * std::f32::consts::TAU).sin();
        let col = self.tint * shimmer;
        let top_lift = self.face.surface_clearance();
        let outer = self.face.corners(FACE_INSET, top_lift);
        let inner = self.face.corners(FACE_INSET + FRAME_BORDER, top_lift);
        let normal = self.face.transfer(|_, n, _, _| n);
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            Self::emit_strip(outer[idx], outer[next], inner[next], inner[idx], normal, col, target);
        }
    }
}

/// Subtle electrostatic fan-spray mist from the `CoatGun` nozzle tip to the targeted surface (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct CoatSprayProjection<P> {
    origin: P,
    muzzle: Vec3,
    face: AimedFace,
}

impl<P> CoatSprayProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, muzzle: Vec3, face: AimedFace) -> Self {
        Self { origin, muzzle, face }
    }
}

impl<P: HoloProjection> HoloProjection for CoatSprayProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.origin.project(target);
        let corners = self.face.corners(FACE_INSET + 0.04, BASE_LIFT);
        let (center, _, u, v) = self.face.transfer(|c, n, (u, v), _| (c, n, u, v));
        let axis = (self.muzzle - center).normalize_or_zero();
        let apex_u = (u - axis * u.dot(axis)).normalize_or_zero() * APEX_RADIUS;
        let apex_v = (v - axis * v.dot(axis)).normalize_or_zero() * APEX_RADIUS;
        let apex = [
            self.muzzle - apex_u - apex_v,
            self.muzzle + apex_u - apex_v,
            self.muzzle + apex_u + apex_v,
            self.muzzle - apex_u + apex_v,
        ];
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            let n = (corners[next] - corners[idx])
                .cross(apex[idx] - corners[idx])
                .normalize_or_zero();
            target.push_quad(Quad::glowing(
                corners[idx],
                corners[next],
                apex[next],
                apex[idx],
                n,
                Vec3::ONE,
                SPRAY_ALPHA_BAND,
            ));
        }
    }
}

/// `MeshTarget` decorator tinting flying drill-spark / rock-chip debris (`2` fields).
struct SparkTarget<'a> {
    tint: Vec3,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> SparkTarget<'a> {
    fn new(tint: Vec3, origin: &'a mut dyn MeshTarget) -> Self {
        Self { tint, origin }
    }
}

impl MeshTarget for SparkTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let tinted = quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, n, col.lerp(self.tint, 0.45), DIEGETIC_GLOW)
        });
        self.origin.push_quad(tinted);
    }
}

/// Industrial rock-chips and hot rotary sparks spraying outward from an actively drilled surface (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ExtractionParticles<P> {
    origin: P,
    muzzle: Vec3,
    face: AimedFace,
    phase: f32,
}

impl<P> ExtractionParticles<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, muzzle: Vec3, face: AimedFace, phase: f32) -> Self {
        Self { origin, muzzle, face, phase }
    }
}

impl<P: HoloProjection> HoloProjection for ExtractionParticles<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.origin.project(target);
        let (center, normal, u, v) = self.face.transfer(|c, n, (u, v), _| (c, n, u, v));
        let start_center = center + normal * (self.face.surface_clearance() + 0.010);
        let beam_dir = (self.muzzle - start_center).normalize_or_zero();
        let mut spark_target = SparkTarget::new(SPARK_CORE, target);
        let offsets = [(-0.14_f32, -0.10_f32), (0.14, -0.08), (-0.09, 0.14), (0.11, 0.11), (0.0, 0.02)];
        for (idx, (ou, ov)) in offsets.iter().enumerate() {
            let progress = (self.phase + idx as f32 * 0.21) % 1.0;
            let burst_pos = start_center
                + (u * *ou + v * *ov) * (0.4 + progress * 1.4)
                + normal * (progress * 0.28)
                + beam_dir * (progress * 0.14);
            let spin = (self.phase * std::f32::consts::TAU) + idx as f32 * 1.3;
            let frame = LimbFrame::new(burst_pos, u, v, normal).yawed(spin).pitched(spin * 0.7);
            let half = 0.012 * (1.0 - progress * 0.55);
            TaperedPrism::new(4, Vec3::new(0.0, -half, 0.0), Vec3::new(0.0, half, 0.0), half, half, half, half, DRILL_AMBER)
                .emit(&frame, true, &mut spark_target);
        }
    }
}
