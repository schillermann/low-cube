use acoustics::{AcousticWave, MaterialSettle};
use glam::Vec3;
use world::{AimedFace, BlockMedium, MeshTarget, PlannedMount, Quad};
use super::projection::HoloProjection;

/// Hot orange-white welding seam & arc core hues replacing cold sci-fi cyan during construction.
pub const WELD_ORANGE: Vec3 = Vec3::new(1.00, 0.56, 0.14);
pub const WELD_WHITE: Vec3 = Vec3::new(1.00, 0.94, 0.78);
const WELD_AMBER: Vec3 = Vec3::new(0.98, 0.64, 0.16);

/// Austere construction-laser edge alignment projection (amber/red, zero solid blue hologram fill, `1` field).
#[derive(Clone, Copy, Debug)]
pub struct AlignmentFrameProjection {
    planned: PlannedMount,
}

impl AlignmentFrameProjection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(planned: PlannedMount) -> Self {
        Self { planned }
    }
}

impl HoloProjection for AlignmentFrameProjection {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.planned.emit_alignment_lines(target);
    }
}

/// Hot orange-white welding seam and flying electric arc sparks projected from the standalone `WeldTorch` (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct WeldSeamProjection {
    face: AimedFace,
    torch_tip: Vec3,
    progress: f32,
    phase: f32,
}

impl WeldSeamProjection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(face: AimedFace, torch_tip: Vec3, progress: f32, phase: f32) -> Self {
        Self { face, torch_tip, progress, phase }
    }

    fn emit_seam_glow(self, normal: Vec3, target: &mut dyn MeshTarget) {
        let p = self.progress.clamp(0.0, 1.0);
        let seam_v = -0.82 + p * 1.64;
        let band = 0.14;
        let lift = 0.042;
        let p0 = self.face.surface_point(-0.86, (seam_v - band).clamp(-0.9, 0.9), lift);
        let p1 = self.face.surface_point(0.86, (seam_v - band).clamp(-0.9, 0.9), lift);
        let p2 = self.face.surface_point(0.86, (seam_v + band).clamp(-0.9, 0.9), lift);
        let p3 = self.face.surface_point(-0.86, (seam_v + band).clamp(-0.9, 0.9), lift);
        target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, WELD_ORANGE, 0.88));

        let core_w = 0.055;
        let c0 = self.face.surface_point(-0.82, (seam_v - core_w).clamp(-0.9, 0.9), lift + 0.012);
        let c1 = self.face.surface_point(0.82, (seam_v - core_w).clamp(-0.9, 0.9), lift + 0.012);
        let c2 = self.face.surface_point(0.82, (seam_v + core_w).clamp(-0.9, 0.9), lift + 0.012);
        let c3 = self.face.surface_point(-0.82, (seam_v + core_w).clamp(-0.9, 0.9), lift + 0.012);
        target.push_quad(Quad::glowing(c0, c1, c2, c3, normal, WELD_WHITE, 0.96));
    }

    fn emit_arc_and_sparks(self, normal: Vec3, target: &mut dyn MeshTarget) {
        let seam_v = -0.82 + self.progress.clamp(0.0, 1.0) * 1.64;
        let sweep_u = ((self.phase * 7.5).sin()) * 0.65;
        let focus = self.face.surface_point(sweep_u, seam_v, 0.056);
        let dir = (focus - self.torch_tip).normalize_or_zero();
        let side = dir.cross(Vec3::Y).normalize_or_zero();
        let side = if side.length_squared() < 1e-4 { Vec3::X } else { side };
        let w = 0.012;
        target.push_quad(Quad::glowing(
            self.torch_tip - side * w,
            self.torch_tip + side * w,
            focus + side * (w * 1.6),
            focus - side * (w * 1.6),
            normal,
            WELD_WHITE,
            0.96,
        ));
        // 6 ballistic orange-white welding sparks spraying radially off the hot weld seam
        for idx in 0..6 {
            let seed = (idx as f32) * 1.618 + self.phase * 14.0;
            let frac = seed.fract();
            let angle = (idx as f32) * 1.047 + (self.phase * 9.0).sin() * 0.45;
            let spread = 0.04 + frac * 0.24;
            let out_lift = 0.04 + (1.0 - (frac - 0.35).abs() * 1.4).max(0.0) * 0.16;
            let spark_pos = focus + normal * out_lift + side * (angle.cos() * spread) + Vec3::Y * (angle.sin() * spread * 0.6 - frac * frac * 0.12);
            let s = 0.012 * (1.0 - frac * 0.65);
            let col = WELD_WHITE.lerp(WELD_ORANGE, frac);
            target.push_quad(Quad::glowing(
                spark_pos - side * s - Vec3::Y * s,
                spark_pos + side * s - Vec3::Y * s,
                spark_pos + side * s + Vec3::Y * s,
                spark_pos - side * s + Vec3::Y * s,
                normal,
                col,
                0.92,
            ));
        }
    }
}

impl HoloProjection for WeldSeamProjection {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.face.transfer(|_, normal, _, _| {
            self.emit_seam_glow(normal, target);
            self.emit_arc_and_sparks(normal, target);
        });
    }
}

/// Austere amber target outline highlighting an aimed weldable `Frame` or `Damaged` hull face (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct WeldTargetBracket {
    face: AimedFace,
}

impl WeldTargetBracket {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(face: AimedFace) -> Self {
        Self { face }
    }
}

impl HoloProjection for WeldTargetBracket {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.face.transfer(|_, normal, _, _| {
            let lift = 0.032;
            let bar = 0.08;
            for &(u0, u1, v0, v1) in &[
                (-0.96, 0.96, -0.96, -0.96 + bar),
                (-0.96, 0.96, 0.96 - bar, 0.96),
                (-0.96, -0.96 + bar, -0.96, 0.96),
                (0.96 - bar, 0.96, -0.96, 0.96),
            ] {
                target.push_quad(Quad::glowing(
                    self.face.surface_point(u0, v0, lift),
                    self.face.surface_point(u1, v0, lift),
                    self.face.surface_point(u1, v1, lift),
                    self.face.surface_point(u0, v1, lift),
                    normal,
                    WELD_AMBER,
                    0.82,
                ));
            }
        });
    }
}

/// Dry tactile sound selector for 1-click mechanical hand placement of natural/timber blocks (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct HandPlaceAcoustic {
    medium: BlockMedium,
}

impl HandPlaceAcoustic {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(medium: BlockMedium) -> Self {
        Self { medium }
    }

    pub fn play(self) {
        match self.medium {
            BlockMedium::RawTimber | BlockMedium::PlanedPlanks => MaterialSettle::timber_knock().thump(),
            BlockMedium::QuarriedStone | BlockMedium::CrustRock => MaterialSettle::stone_thud().thump(),
            _ => MaterialSettle::earth_pack().thump(),
        }
    }
}
