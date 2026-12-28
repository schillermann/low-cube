use glam::Vec3;
use engine::{BlendPassMode, CameraAnchor, CameraRelativePass, FramePass, QuadBatch};
use world::{AimedFace, MeshTarget, Quad};
use crate::avatar::Avatar;
use crate::surface::DisplayFrame;

const ARC_PULSE_SECS: f32 = 1.60;
const ARC_CORE_RGB: Vec3 = Vec3::new(0.86, 0.96, 1.00);
const ARC_HALO_RGB: Vec3 = Vec3::new(0.36, 0.78, 1.00);
const COOLING_AMBER_RGB: Vec3 = Vec3::new(0.98, 0.64, 0.24);

/// Polymorphic 1.6 s physical white-blue electric arc pulse emitted at the placed `ArcFurnace` crucible (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum CrucibleArcPulse {
    Dormant,
    Ignited { face: AimedFace, elapsed: f32 },
}

impl CrucibleArcPulse {
    pub const fn dormant() -> Self {
        Self::Dormant
    }

    pub const fn strike(face: AimedFace) -> Self {
        Self::Ignited { face, elapsed: 0.0 }
    }

    pub const fn active(self) -> bool {
        matches!(self, Self::Ignited { .. })
    }

    pub fn stepped(self, dt: f32) -> Self {
        match self {
            Self::Dormant => Self::Dormant,
            Self::Ignited { face, elapsed } => {
                let next = elapsed + dt.max(0.0);
                if next >= ARC_PULSE_SECS {
                    Self::Dormant
                } else {
                    Self::Ignited { face, elapsed: next }
                }
            }
        }
    }

    /// Normalized `[0, 1]` arc discharge brightness: sharp white-blue electric flicker fading into thermal quench.
    pub fn intensity(self) -> f32 {
        let Self::Ignited { elapsed, .. } = self else {
            return 0.0;
        };
        let t = (elapsed / ARC_PULSE_SECS).clamp(0.0, 1.0);
        if t < 0.60 {
            let rise = (0.65 + t / 0.05).min(1.0);
            let flicker = 0.84 + 0.16 * (elapsed * 64.0).sin().abs();
            rise * flicker
        } else {
            let cool = (t - 0.60) / 0.40;
            (1.0 - cool).powi(2) * 0.72
        }
    }

    fn glow_color(self) -> (Vec3, Vec3) {
        let Self::Ignited { elapsed, .. } = self else {
            return (ARC_CORE_RGB, ARC_HALO_RGB);
        };
        let cool = ((elapsed / ARC_PULSE_SECS - 0.56) / 0.44).clamp(0.0, 1.0);
        let core = ARC_CORE_RGB.lerp(COOLING_AMBER_RGB, cool * 0.65);
        let halo = ARC_HALO_RGB.lerp(COOLING_AMBER_RGB, cool * 0.85);
        (core, halo)
    }

    /// Emits layered world-space white-blue electric arc glow quads anchored directly onto the furnace crucible face.
    pub fn emit_world_arc(self, target: &mut dyn MeshTarget) {
        let Self::Ignited { face, elapsed } = self else {
            return;
        };
        let strength = self.intensity();
        if strength <= 0.01 {
            return;
        }
        let (core_rgb, halo_rgb) = self.glow_color();
        face.transfer(|_, normal, _, _| {
            let outer_span = 0.02 + 0.05 * (1.0 - strength);
            let [o0, o1, o2, o3] = face.corners(outer_span, 0.045);
            let halo_glow = -8.52 + 0.34 * strength;
            target.push_quad(Quad::glowing(o0, o1, o2, o3, normal, halo_rgb * (0.75 + 0.25 * strength), halo_glow));

            let core_inset = 0.07 + 0.04 * (elapsed * 42.0).cos().abs();
            let [c0, c1, c2, c3] = face.corners(core_inset, 0.062);
            let core_glow = -8.28 + 0.22 * strength;
            target.push_quad(Quad::glowing(c0, c1, c2, c3, normal, core_rgb, core_glow));

            // Crossed electrode arc spark ribbons flickering across the crucible opening
            let jitter = 0.18 * (elapsed * 55.0).sin();
            let ribbon = 0.08 * strength;
            let p0 = face.surface_point(-0.72, -ribbon + jitter, 0.076);
            let p1 = face.surface_point(0.72, -ribbon - jitter, 0.076);
            let p2 = face.surface_point(0.72, ribbon - jitter, 0.076);
            let p3 = face.surface_point(-0.72, ribbon + jitter, 0.076);
            target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, core_rgb, -8.12));
        });
    }

    pub fn draw_in_scene(self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        if !self.active() {
            return;
        }
        let mut batch = QuadBatch::with_quad_capacity(4);
        self.emit_world_arc(&mut batch);
        if batch.vacant() {
            return;
        }
        let eye = avatar.sight_cone().observe_from(|e| e);
        let vp = avatar.view_projection_matrix(frame.aspect());
        let mut rel = CameraRelativePass::new(pass, CameraAnchor::from_eye_f32(eye));
        rel.bind_camera(vp, Vec3::Y);
        rel.select_blend(BlendPassMode::TranslucentPlume);
        rel.stream_quads(&batch);
        rel.select_blend(BlendPassMode::OpaqueDepth);
    }
}
