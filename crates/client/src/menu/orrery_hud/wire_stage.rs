use glam::{Vec2, Vec3};
use world::{JetTone, MeshTarget, Quad};
use crate::menu::glyph::PixelStamp;
use super::phosphor::PhosphorTone;

pub(super) const HULL_EDGE: Vec3 = PhosphorTone::NominalBeam.color();
pub(super) const IDLE_POD: Vec3 = PhosphorTone::NearBand.color();
pub(super) const CYAN_WIRE: Vec3 = PhosphorTone::CautionBeam.color();
pub(super) const AMBER_WIRE: Vec3 = Vec3::new(1.00, 0.62, 0.14);
pub(super) const FUSION_BLUE: Vec3 = PhosphorTone::CautionBeam.color();

/// Static upright 2D orthographic stage projecting ship-local MCRN schematics and thruster plumes (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SchematicStage {
    center: Vec2,
    scale_ux: (f32, f32),
}

impl SchematicStage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(center: Vec2, scale_ux: (f32, f32)) -> Self {
        Self { center, scale_ux }
    }

    pub(super) fn upright(center: Vec2, scale: f32, inv_aspect: f32) -> Self {
        Self::new(center, (scale, inv_aspect.max(0.25)))
    }

    pub(super) fn project(self, ship_local: Vec3) -> Vec2 {
        self.project_xy(ship_local.x, ship_local.y)
    }

    pub(super) fn project_xy(self, x: f32, y: f32) -> Vec2 {
        let (scale, ux) = self.scale_ux;
        Vec2::new(self.center.x + x * scale * ux, self.center.y + y * scale)
    }

    pub(super) fn clamped_xy(self, x: f32, y: f32, bounds: (f32, f32, f32, f32)) -> Vec2 {
        let p = self.project_xy(x, y);
        let m = 0.014;
        Vec2::new(
            p.x.clamp(bounds.0 + m, bounds.2 - m),
            p.y.clamp(bounds.1 + m, bounds.3 - m),
        )
    }

    pub(super) fn emit_beam(
        self,
        a: Vec2,
        b: Vec2,
        half_w: f32,
        col: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let ux = self.scale_ux.1;
        let metric = Vec2::new((b.x - a.x) / ux, b.y - a.y);
        let len = metric.length();
        if len <= 1e-5 {
            return;
        }
        let dir = metric / len;
        let perp = Vec2::new(-dir.y * half_w * ux, dir.x * half_w);
        let norm = if glow < 0.0 { Vec3::new(0.0, 1.0, 1.0) } else { Vec3::Z };
        target.push_quad(Quad::glowing(
            Vec3::new(a.x - perp.x, a.y - perp.y, 0.0),
            Vec3::new(b.x - perp.x, b.y - perp.y, 0.0),
            Vec3::new(b.x + perp.x, b.y + perp.y, 0.0),
            Vec3::new(a.x + perp.x, a.y + perp.y, 0.0),
            norm,
            col,
            glow,
        ));
    }

    pub(super) fn emit_caption(
        self,
        text: &str,
        size: (f32, f32),
        pos: Vec2,
        col: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let ux = self.scale_ux.1;
        PixelStamp::new(size.0 * ux, size.1, col).emit_centered(text, pos.x, pos.y, target);
    }

    pub(super) fn emit_idle_pod(self, center: Vec3, radius: f32, target: &mut dyn MeshTarget) {
        self.emit_pod_outline(center, radius, (IDLE_POD, -0.44, 0.0012), target);
    }

    pub(super) fn emit_active_pod(self, center: Vec3, radius: f32, target: &mut dyn MeshTarget) {
        let r = self.emit_pod_outline(center, radius, (CYAN_WIRE, -0.82, 0.0017), target);
        let ux = self.scale_ux.1;
        let c = self.project(center);
        let fill_r = r * 0.72;
        target.push_quad(Quad::glowing(
            Vec3::new(c.x, c.y + fill_r, 0.0),
            Vec3::new(c.x + fill_r * ux, c.y, 0.0),
            Vec3::new(c.x, c.y - fill_r, 0.0),
            Vec3::new(c.x - fill_r * ux, c.y, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            CYAN_WIRE,
            -0.66,
        ));
    }

    fn emit_pod_outline(
        self,
        center: Vec3,
        radius: f32,
        style: (Vec3, f32, f32),
        target: &mut dyn MeshTarget,
    ) -> f32 {
        let ux = self.scale_ux.1;
        let c = self.project(center);
        let r = (radius * self.scale_ux.0).clamp(0.008, 0.014);
        let pts = [
            Vec2::new(c.x, c.y + r),
            Vec2::new(c.x + r * ux, c.y),
            Vec2::new(c.x, c.y - r),
            Vec2::new(c.x - r * ux, c.y),
        ];
        for i in 0..4 {
            self.emit_beam(pts[i], pts[(i + 1) & 3], style.2, style.0, style.1, target);
        }
        // Miniature cardinal RCS vent ticks around the pod housing
        let tick = r * 0.45;
        self.emit_beam(pts[0], Vec2::new(c.x, c.y + r + tick), style.2 * 0.75, style.0, style.1, target);
        self.emit_beam(pts[2], Vec2::new(c.x, c.y - r - tick), style.2 * 0.75, style.0, style.1, target);
        self.emit_beam(pts[1], Vec2::new(c.x + (r + tick) * ux, c.y), style.2 * 0.75, style.0, style.1, target);
        self.emit_beam(pts[3], Vec2::new(c.x - (r + tick) * ux, c.y), style.2 * 0.75, style.0, style.1, target);
        r
    }

    pub(super) fn emit_bell_nozzle(
        self,
        center: Vec3,
        half: Vec3,
        (col, glow): (Vec3, f32),
        target: &mut dyn MeshTarget,
    ) {
        let t_h = half.x * 0.52;
        let l_h = half.x * 0.94;
        let top = center.y + half.y;
        let bot = center.y - half.y;
        let tl = self.project_xy(center.x - t_h, top);
        let tr = self.project_xy(center.x + t_h, top);
        let br = self.project_xy(center.x + l_h, bot);
        let bl = self.project_xy(center.x - l_h, bot);
        let fill_glow = if glow > 0.0 { -0.84 } else { -0.18 };
        target.push_quad(Quad::glowing(
            Vec3::new(bl.x, bl.y, 0.0),
            Vec3::new(br.x, br.y, 0.0),
            Vec3::new(tr.x, tr.y, 0.0),
            Vec3::new(tl.x, tl.y, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            col,
            fill_glow,
        ));
        let w = if glow > 0.0 { 0.0026 } else { 0.0014 };
        self.emit_beam(tl, tr, w * 0.85, col, glow, target);
        self.emit_beam(tr, br, w, col, glow, target);
        self.emit_beam(br, bl, w, col, glow, target);
        self.emit_beam(bl, tl, w, col, glow, target);
        // Regenerative cooling rings across the diverging bell
        for frac in [0.36_f32, 0.68] {
            self.emit_beam(tl.lerp(bl, frac), tr.lerp(br, frac), w * 0.62, col, glow * 0.82, target);
        }
    }

    pub(super) fn emit_jet(
        self,
        tone: JetTone,
        mouth_local: Vec3,
        dir_local: Vec3,
        throttle: f32,
        bounds: (f32, f32, f32, f32),
        target: &mut dyn MeshTarget,
    ) {
        let min_thr = match tone {
            JetTone::VernierCyan => 0.28,
            JetTone::BellAmber | JetTone::FusionBlue => 0.02,
        };
        if throttle < min_thr {
            return;
        }
        let ux = self.scale_ux.1;
        let t = ((throttle - min_thr) / (1.0 - min_thr)).clamp(0.0, 1.0);
        let reach = match tone {
            JetTone::VernierCyan => 0.14 + 0.22 * t,
            JetTone::BellAmber | JetTone::FusionBlue => 0.42 + 0.44 * t,
        };
        let p0 = self.project(mouth_local);
        let flat = Vec2::new(dir_local.x + dir_local.z * 0.48, dir_local.y - dir_local.z * 0.24);
        let flat_dir = flat.normalize_or_zero();
        if flat_dir.length_squared() <= 1e-4 {
            return;
        }
        let raw_tip = self.project_xy(
            mouth_local.x + flat_dir.x * reach,
            mouth_local.y + flat_dir.y * reach,
        );
        let tip = Vec2::new(
            raw_tip.x.clamp(bounds.0 + 0.015 * ux, bounds.2 - 0.015 * ux),
            raw_tip.y.clamp(bounds.1 + 0.015, bounds.3 - 0.015),
        );
        let m = Vec2::new((tip.x - p0.x) / ux, tip.y - p0.y);
        let len = m.length();
        if len <= 0.008 {
            return;
        }
        let u = m / len;
        let base_w = match tone {
            JetTone::VernierCyan => 0.0075 + 0.0045 * t,
            JetTone::BellAmber | JetTone::FusionBlue => 0.015 + 0.009 * t,
        };
        let side = Vec2::new(-u.y * ux, u.x);
        let (sheath, core, spark) = match tone {
            JetTone::VernierCyan => (CYAN_WIRE, Vec3::new(0.94, 1.00, 1.00), Vec3::new(0.96, 1.00, 1.00)),
            JetTone::BellAmber => (AMBER_WIRE, Vec3::new(1.00, 0.96, 0.78), Vec3::new(1.00, 0.99, 0.90)),
            JetTone::FusionBlue => (FUSION_BLUE, Vec3::new(0.95, 0.99, 1.00), Vec3::ONE),
        };
        let sp = match tone {
            JetTone::VernierCyan => 0.0060 + 0.0028 * t,
            JetTone::BellAmber | JetTone::FusionBlue => 0.0095 + 0.0035 * t,
        };
        target.push_quad(Quad::glowing(
            Vec3::new(p0.x, p0.y + sp, 0.0),
            Vec3::new(p0.x + sp * ux, p0.y, 0.0),
            Vec3::new(p0.x, p0.y - sp, 0.0),
            Vec3::new(p0.x - sp * ux, p0.y, 0.0),
            Vec3::Z,
            spark,
            0.99,
        ));
        target.push_quad(Quad::glowing(
            Vec3::new(p0.x - side.x * base_w, p0.y - side.y * base_w, 0.0),
            Vec3::new(p0.x + side.x * base_w, p0.y + side.y * base_w, 0.0),
            Vec3::new(tip.x + side.x * base_w * 0.14, tip.y + side.y * base_w * 0.14, 0.0),
            Vec3::new(tip.x - side.x * base_w * 0.14, tip.y - side.y * base_w * 0.14, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            sheath,
            -0.94,
        ));
        let ctip = p0.lerp(tip, 0.78);
        let cw = base_w * 0.54;
        target.push_quad(Quad::glowing(
            Vec3::new(p0.x - side.x * cw, p0.y - side.y * cw, 0.0),
            Vec3::new(p0.x + side.x * cw, p0.y + side.y * cw, 0.0),
            Vec3::new(ctip.x, ctip.y, 0.0),
            Vec3::new(ctip.x, ctip.y, 0.0),
            Vec3::Z,
            core,
            0.99,
        ));
    }
}
