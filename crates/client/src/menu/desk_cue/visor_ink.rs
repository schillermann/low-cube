use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad};
use super::super::orrery_hud::HudPen;

pub(super) const SHADOW_INK: Vec3 = Vec3::new(0.015, 0.036, 0.058);

/// Polymorphic directional or mag-lock vector glyph positioned on the callout beam's right flank.
#[derive(Clone, Copy, Debug)]
pub(super) enum AxisEmblem {
    VerticalLift,
    HorizontalReach,
    SlewTurn,
    ClampIn,
    ClampOut,
    StandbyPip,
}

impl AxisEmblem {
    pub(super) fn emit(self, center: Vec2, ink: VisorInk, target: &mut dyn MeshTarget) {
        match self {
            Self::VerticalLift => {
                ink.chevron(center, Vec2::new(0.0, 0.011), Vec2::Y, 0.0085, target);
                ink.chevron(center, Vec2::new(0.0, -0.011), Vec2::NEG_Y, 0.0085, target);
            }
            Self::HorizontalReach => {
                ink.chevron(center, Vec2::new(-0.011, 0.0), Vec2::NEG_X, 0.0085, target);
                ink.chevron(center, Vec2::new(0.011, 0.0), Vec2::X, 0.0085, target);
            }
            Self::SlewTurn => {
                let ne = Vec2::new(0.707, 0.707);
                let sw = Vec2::new(-0.707, -0.707);
                ink.chevron(center, Vec2::new(0.008, 0.008), ne, 0.0085, target);
                ink.chevron(center, Vec2::new(-0.008, -0.008), sw, 0.0085, target);
            }
            Self::ClampIn => {
                ink.chevron(center, Vec2::new(-0.005, 0.0), Vec2::X, 0.0085, target);
                ink.chevron(center, Vec2::new(0.005, 0.0), Vec2::NEG_X, 0.0085, target);
            }
            Self::ClampOut => {
                ink.chevron(center, Vec2::new(-0.012, 0.0), Vec2::NEG_X, 0.0085, target);
                ink.chevron(center, Vec2::new(0.012, 0.0), Vec2::X, 0.0085, target);
            }
            Self::StandbyPip => ink.diamond(center, 0.010, target),
        }
    }
}

/// Collimated vector ink writing luminous lock-on brackets, leader beams, and axis chevrons (`3` fields).
#[derive(Clone, Copy)]
pub(super) struct VisorInk {
    pen: HudPen,
    accent: Vec3,
    fade: f32,
}

impl VisorInk {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(pen: HudPen, accent: Vec3, fade: f32) -> Self {
        Self { pen, accent, fade }
    }

    pub(super) fn beam(self, a: Vec2, b: Vec2, half_w: f32, target: &mut dyn MeshTarget) {
        let strength = self.fade.clamp(0.0, 1.0);
        if strength <= 0.01 {
            return;
        }
        self.pen.emit_beam(a, b, half_w + 0.0014, SHADOW_INK, -0.34 * strength, target);
        self.pen.emit_beam(a, b, half_w, self.accent * (0.45 + 0.55 * strength), 0.96 * strength, target);
    }

    fn chevron(self, origin: Vec2, offset: Vec2, dir: Vec2, span: f32, target: &mut dyn MeshTarget) {
        let side = Vec2::new(-dir.y, dir.x);
        let tip = self.pen.step_ndc(origin, offset + dir * (span * 0.65));
        let w0 = self.pen.step_ndc(origin, offset - dir * (span * 0.45) + side * (span * 0.85));
        let w1 = self.pen.step_ndc(origin, offset - dir * (span * 0.45) - side * (span * 0.85));
        self.beam(w0, tip, 0.0018, target);
        self.beam(w1, tip, 0.0018, target);
    }

    fn diamond(self, center: Vec2, radius: f32, target: &mut dyn MeshTarget) {
        let n = self.pen.step_ndc(center, Vec2::new(0.0, radius));
        let e = self.pen.step_ndc(center, Vec2::new(radius, 0.0));
        let s = self.pen.step_ndc(center, Vec2::new(0.0, -radius));
        let w = self.pen.step_ndc(center, Vec2::new(-radius, 0.0));
        self.beam(n, e, 0.0016, target);
        self.beam(e, s, 0.0016, target);
        self.beam(s, w, 0.0016, target);
        self.beam(w, n, 0.0016, target);
    }

    pub(super) fn lock_brackets(self, origin: Vec2, half_span: f32, arm: f32, target: &mut dyn MeshTarget) {
        for sx in [-1.0_f32, 1.0_f32] {
            for sy in [-1.0_f32, 1.0_f32] {
                let corner = self.pen.step_ndc(origin, Vec2::new(sx * half_span, sy * half_span));
                let hx = self.pen.step_ndc(origin, Vec2::new(sx * (half_span - arm), sy * half_span));
                let hy = self.pen.step_ndc(origin, Vec2::new(sx * half_span, sy * (half_span - arm)));
                self.beam(hx, corner, 0.0020, target);
                self.beam(hy, corner, 0.0020, target);
            }
            let inner = self.pen.step_ndc(origin, Vec2::new(sx * (half_span + 0.012), 0.0));
            let outer = self.pen.step_ndc(origin, Vec2::new(sx * (half_span + 0.028), 0.0));
            self.beam(inner, outer, 0.0014, target);
        }
    }

    pub(super) fn pip(self, center: Vec2, radius: f32, target: &mut dyn MeshTarget) {
        let strength = self.fade.clamp(0.0, 1.0);
        if strength <= 0.01 {
            return;
        }
        let p0 = self.pen.step_ndc(center, Vec2::new(-radius, -radius));
        let p1 = self.pen.step_ndc(center, Vec2::new(radius, -radius));
        let p2 = self.pen.step_ndc(center, Vec2::new(radius, radius));
        let p3 = self.pen.step_ndc(center, Vec2::new(-radius, radius));
        target.push_quad(Quad::glowing(
            p0.extend(0.0),
            p1.extend(0.0),
            p2.extend(0.0),
            p3.extend(0.0),
            Vec3::Z,
            self.accent,
            0.98 * strength,
        ));
    }
}
