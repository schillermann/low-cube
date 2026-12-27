use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad};
use super::super::orrery_hud::HudPen;

/// Immutable styling specification for expanding four-corner HUD brackets (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct CornerStyle {
    arm_w: f32,
    arm_h: f32,
    color: Vec3,
    glow: f32,
}

impl CornerStyle {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(arm_w: f32, arm_h: f32, color: Vec3, glow: f32) -> Self {
        Self { arm_w, arm_h, color, glow }
    }
}

/// Immutable 2D NDC rectangle for helmet-visor HUD panels with geometric emission behaviors (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct VisorSpan {
    lo: Vec2,
    hi: Vec2,
}

impl VisorSpan {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(lo: Vec2, hi: Vec2) -> Self {
        Self { lo, hi }
    }

    pub const fn from_edges(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self::new(Vec2::new(x0, y0), Vec2::new(x1, y1))
    }

    pub fn scaled_around_center(self, factor: f32) -> Self {
        let mid = (self.lo + self.hi) * 0.5;
        let half = (self.hi - self.lo) * (0.5 * factor);
        Self::new(mid - half, mid + half)
    }

    pub fn left_anchor_at(self, y: f32) -> Vec2 {
        Vec2::new(self.lo.x, y.clamp(self.lo.y, self.hi.y))
    }

    pub fn horizontal_margins(self, ux: f32) -> (f32, f32, f32) {
        let width = (self.hi.x - self.lo.x).max(0.10);
        let pad = (0.022 * ux).min(width * 0.07);
        (self.lo.x + pad, self.hi.x - pad, (width - pad * 2.0).max(0.06))
    }

    pub fn top_band_mid_y(self, split_y: f32) -> f32 {
        (split_y + self.hi.y) * 0.5
    }

    pub const fn upper_slice(self, split_y: f32) -> Self {
        Self::new(Vec2::new(self.lo.x, split_y), self.hi)
    }

    pub const fn lower_slice(self, split_y: f32) -> Self {
        Self::new(self.lo, Vec2::new(self.hi.x, split_y))
    }

    pub fn emit_pane(self, color: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        if (self.hi.x - self.lo.x) <= 1e-4 || (self.hi.y - self.lo.y) <= 1e-4 {
            return;
        }
        target.push_quad(Quad::glowing(
            Vec3::new(self.lo.x, self.lo.y, 0.0),
            Vec3::new(self.hi.x, self.lo.y, 0.0),
            Vec3::new(self.hi.x, self.hi.y, 0.0),
            Vec3::new(self.lo.x, self.hi.y, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            color,
            glow,
        ));
    }

    pub fn emit_perimeter(self, ux: f32, half_w: f32, color: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let pen = HudPen::new(Vec2::ZERO, ux);
        let bl = self.lo;
        let br = Vec2::new(self.hi.x, self.lo.y);
        let tr = self.hi;
        let tl = Vec2::new(self.lo.x, self.hi.y);
        for (a, b) in [(bl, br), (br, tr), (tr, tl), (tl, bl)] {
            pen.emit_beam(a, b, half_w, color, glow, target);
        }
    }

    pub fn emit_frosted_rails(
        self,
        split_y: f32,
        ux: f32,
        color: Vec3,
        fade: f32,
        target: &mut dyn MeshTarget,
    ) {
        let (rail_h, rail_w) = (0.0014, 0.0014 * ux);
        Self::from_edges(self.lo.x, self.hi.y - rail_h, self.hi.x, self.hi.y).emit_pane(color, -0.32 * fade, target);
        Self::from_edges(self.lo.x, split_y - 0.0012, self.hi.x, split_y).emit_pane(color, -0.30 * fade, target);
        Self::from_edges(self.lo.x, self.lo.y, self.hi.x, self.lo.y + rail_h).emit_pane(color, -0.28 * fade, target);
        Self::from_edges(self.lo.x, self.lo.y, self.lo.x + rail_w, self.hi.y).emit_pane(color, -0.22 * fade, target);
        Self::from_edges(self.hi.x - rail_w, self.lo.y, self.hi.x, self.hi.y).emit_pane(color, -0.22 * fade, target);
    }

    pub fn emit_corners(self, expand: f32, ux: f32, style: CornerStyle, target: &mut dyn MeshTarget) {
        let live = self.scaled_around_center(expand);
        let scale = 0.45 + 0.55 * expand;
        let (cx, cy) = (style.arm_w * ux * scale, style.arm_h * scale);
        let pen = HudPen::new(Vec2::ZERO, ux);
        for (sx, sy, px, py) in [
            (-1.0_f32, -1.0_f32, live.lo.x, live.lo.y),
            (1.0, -1.0, live.hi.x, live.lo.y),
            (1.0, 1.0, live.hi.x, live.hi.y),
            (-1.0, 1.0, live.lo.x, live.hi.y),
        ] {
            pen.emit_beam(Vec2::new(px, py), Vec2::new(px - sx * cx, py), 0.0020, style.color, style.glow, target);
            pen.emit_beam(Vec2::new(px, py), Vec2::new(px, py - sy * cy), 0.0020, style.color, style.glow, target);
        }
    }
}
