use std::f32::consts::TAU as TAU_F32;
use std::f64::consts::TAU;
use glam::{DVec3, Vec2, Vec3};
use world::{MeshTarget, Quad};
use crate::menu::glyph::PixelStamp;
use crate::menu::widget::{ScreenBounds, ScreenPoint};
use super::viewport::ChartViewport;

const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1), (1, 2), (2, 3), (3, 0),
    (4, 5), (5, 6), (6, 7), (7, 4),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

/// Focused 1-method contract for composable 3D Solar Chart hologram decorators.
pub(super) trait ChartLayer {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget);
}

/// Instance-based 3D holographic vector pen projecting lines, cubes, grids, and drop-stems (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ChartPen {
    viewport: ChartViewport,
    inv_aspect: f32,
}

impl ChartPen {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(viewport: ChartViewport, inv_aspect: f32) -> Self {
        Self { viewport, inv_aspect }
    }

    pub(super) const fn inv_aspect(self) -> f32 {
        self.inv_aspect
    }

    pub(super) fn transfer_frame<R>(self, f: impl FnOnce(DVec3, f64) -> R) -> R {
        self.viewport.transfer_frame(f)
    }

    pub(super) fn present_pulse<R>(self, f: impl FnOnce(Vec3, f32, f32, f32) -> R) -> R {
        self.viewport.present_pulse(f)
    }

    pub(super) fn inside_canvas(&self, x: f32, y: f32) -> bool {
        ChartViewport::canvas_bounds().contains(ScreenPoint::new(x, y))
    }

    pub(super) fn project(self, pt: DVec3) -> (f32, f32) {
        self.viewport.project(pt, self.inv_aspect)
    }

    pub(super) fn line_2d(
        self,
        a: (f32, f32),
        b: (f32, f32),
        half_w: f32,
        col: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        if !self.inside_canvas(a.0, a.1) && !self.inside_canvas(b.0, b.1) {
            return;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy);
        if len < 1e-5 {
            return;
        }
        let (nx, ny) = (-dy / len * half_w, dx / len * half_w);
        target.push_quad(Quad::glowing(
            Vec3::new(a.0 - nx, a.1 - ny, 0.0),
            Vec3::new(b.0 - nx, b.1 - ny, 0.0),
            Vec3::new(b.0 + nx, b.1 + ny, 0.0),
            Vec3::new(a.0 + nx, a.1 + ny, 0.0),
            Vec3::Z,
            col,
            glow,
        ));
    }

    pub(super) fn line_3d(
        self,
        a: DVec3,
        b: DVec3,
        half_w: f32,
        col: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        self.line_2d(self.project(a), self.project(b), half_w, col, glow, target);
    }

    pub(super) fn ring_2d(
        self,
        center: (f32, f32),
        radius: f32,
        segments: usize,
        half_w: f32,
        col: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let ux = self.inv_aspect;
        let n = segments.max(8);
        for i in 0..n {
            let a0 = (i as f32) * TAU_F32 / (n as f32);
            let a1 = ((i + 1) as f32) * TAU_F32 / (n as f32);
            let p0 = (center.0 + a0.cos() * radius * ux, center.1 + a0.sin() * radius);
            let p1 = (center.0 + a1.cos() * radius * ux, center.1 + a1.sin() * radius);
            self.line_2d(p0, p1, half_w, col, glow, target);
        }
    }

    /// Emits a true 3D projected wireframe cube with shaded core and optional 3D equatorial ring.
    pub(super) fn cube_3d(
        self,
        center: DVec3,
        screen_r: f32,
        col: Vec3,
        ringed: bool,
        target: &mut dyn MeshTarget,
    ) {
        let (cx, cy, depth) = self.viewport.project_depth(center, self.inv_aspect);
        if !self.inside_canvas(cx, cy) {
            return;
        }
        let span = self.transfer_frame(|_, s| s.max(1.0));
        let world_r = f64::from(screen_r / (0.74 * depth.max(0.25))) * span;
        let corners: [(f32, f32); 8] = [
            DVec3::new(-world_r, -world_r, -world_r),
            DVec3::new(world_r, -world_r, -world_r),
            DVec3::new(world_r, world_r, -world_r),
            DVec3::new(-world_r, world_r, -world_r),
            DVec3::new(-world_r, -world_r, world_r),
            DVec3::new(world_r, -world_r, world_r),
            DVec3::new(world_r, world_r, world_r),
            DVec3::new(-world_r, world_r, world_r),
        ]
        .map(|off| self.project(center + off));

        let core_r = (screen_r * 0.68).clamp(0.004, 0.24);
        let ux = self.inv_aspect;
        ScreenBounds::new(cx - core_r * ux, cy - core_r, cx + core_r * ux, cy + core_r)
            .emit_fill(col * 0.42, target);
        for (i, j) in CUBE_EDGES {
            self.line_2d(corners[i], corners[j], 0.0020, col, 0.94, target);
        }
        if ringed {
            let ring_r = world_r * 2.15;
            let ring_col = Vec3::new(0.92, 0.84, 0.62);
            for step in 0..16usize {
                let a0 = (step as f64) * TAU / 16.0;
                let a1 = ((step + 1) as f64) * TAU / 16.0;
                let p0 = center + DVec3::new(a0.cos() * ring_r, a0.sin() * ring_r * 0.22, a0.sin() * ring_r);
                let p1 = center + DVec3::new(a1.cos() * ring_r, a1.sin() * ring_r * 0.22, a1.sin() * ring_r);
                self.line_3d(p0, p1, 0.0018, ring_col, 0.90, target);
            }
        }
    }

    /// Emits a vertical 3D altitude drop-line from `pt` down/up to `ecliptic_y` with a plane foot cross.
    pub(super) fn altitude_stem(self, pt: DVec3, ecliptic_y: f64, col: Vec3, target: &mut dyn MeshTarget) {
        let foot = DVec3::new(pt.x, ecliptic_y, pt.z);
        let top = self.project(pt);
        let base = self.project(foot);
        if (top.0 - base.0).hypot(top.1 - base.1) < 0.010 {
            return;
        }
        self.line_2d(top, base, 0.0012, col * 0.72, -0.35, target);
        let ux = self.inv_aspect;
        let tick = 0.0055;
        self.line_2d((base.0 - tick * ux, base.1), (base.0 + tick * ux, base.1), 0.0011, col * 0.80, -0.30, target);
        self.line_2d((base.0, base.1 - tick), (base.0, base.1 + tick), 0.0011, col * 0.80, -0.30, target);
    }

    /// Emits a small directional chevron halfway along a 3D trajectory segment `a -> b`.
    pub(super) fn direction_chevron(self, a: DVec3, b: DVec3, col: Vec3, target: &mut dyn MeshTarget) {
        let pa = self.project(a);
        let pb = self.project(b);
        let tip = ((pa.0 + pb.0) * 0.5, (pa.1 + pb.1) * 0.5);
        if !self.inside_canvas(tip.0, tip.1) {
            return;
        }
        let ux = self.inv_aspect;
        let dir = Vec2::new((pb.0 - pa.0) / ux.max(0.25), pb.1 - pa.1).normalize_or_zero();
        if dir.length_squared() < 0.25 {
            return;
        }
        let side = Vec2::new(-dir.y, dir.x);
        let sz = 0.015;
        let w0 = (tip.0 + (-dir.x * sz + side.x * sz * 0.62) * ux, tip.1 - dir.y * sz + side.y * sz * 0.62);
        let w1 = (tip.0 + (-dir.x * sz - side.x * sz * 0.62) * ux, tip.1 - dir.y * sz - side.y * sz * 0.62);
        self.line_2d(w0, tip, 0.0022, col, 0.96, target);
        self.line_2d(w1, tip, 0.0022, col, 0.96, target);
    }
}

/// `ChartLayer` decorator emitting the blinking 3D rocket chevron, pulsing sonar ring, and altitude stem (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct RocketBeaconLayer<L> {
    origin: L,
    ship_pos: Vec3,
    motion: (Vec3, Vec3),
    ecliptic_y: f64,
}

impl<L> RocketBeaconLayer<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L, ship_pos: Vec3, motion: (Vec3, Vec3), ecliptic_y: f64) -> Self {
        Self { origin, ship_pos, motion, ecliptic_y }
    }
}

impl<L: ChartLayer> ChartLayer for RocketBeaconLayer<L> {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget) {
        self.origin.paint(pen, target);
        let ship_3d = self.ship_pos.as_dvec3();
        let (nose_axis, velocity) = self.motion;
        pen.present_pulse(|col, blink, sonar_r, sonar_fade| {
            pen.altitude_stem(ship_3d, self.ecliptic_y, col, target);
            let (sx, sy) = pen.project(ship_3d);
            if !pen.inside_canvas(sx, sy) {
                return;
            }
            let ux = pen.inv_aspect();
            pen.ring_2d((sx, sy), sonar_r, 20, 0.0018, col * sonar_fade, 0.94 * sonar_fade, target);

            let step_world = pen.transfer_frame(|_, span| span.max(16.0) * 0.05);
            let nose_u = if nose_axis.length_squared() > 1e-4 { nose_axis.normalize() } else { Vec3::Y };
            let tip_proj = pen.project(ship_3d + nose_u.as_dvec3() * step_world);
            let heading = Vec2::new((tip_proj.0 - sx) / ux.max(0.25), tip_proj.1 - sy);
            let dir = if heading.length_squared() > 1e-5 { heading.normalize() } else { Vec2::Y };
            let side = Vec2::new(-dir.y, dir.x);
            let scale = 0.015 + 0.005 * blink;
            let nose = (sx + dir.x * scale * 1.45 * ux, sy + dir.y * scale * 1.45);
            let port = (sx + (-dir.x * scale * 0.90 + side.x * scale * 0.92) * ux, sy - dir.y * scale * 0.90 + side.y * scale * 0.92);
            let stbd = (sx + (-dir.x * scale * 0.90 - side.x * scale * 0.92) * ux, sy - dir.y * scale * 0.90 - side.y * scale * 0.92);
            let glow = 0.72 + 0.28 * blink;
            pen.line_2d(nose, port, 0.0028, col, glow, target);
            pen.line_2d(port, stbd, 0.0024, col, glow, target);
            pen.line_2d(stbd, nose, 0.0028, col, glow, target);

            let core = 0.0055 + 0.0030 * blink;
            ScreenBounds::new(sx - core * ux, sy - core, sx + core * ux, sy + core).emit_fill(col, target);
            if velocity.length_squared() > 1.0 {
                let v_tip = pen.project(ship_3d + velocity.normalize().as_dvec3() * (step_world * 1.35));
                pen.line_2d((sx, sy), v_tip, 0.0018, Vec3::new(0.32, 0.96, 0.56), 0.92, target);
            }
            PixelStamp::new(0.0044 * ux, 0.0062, col).emit_centered("SHIP", sx, sy + 0.030, target);
        });
    }
}

/// `ChartLayer` decorator stamping the color-coded 3D map legend in the bottom-left canvas corner (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct ChartLegendLayer<L> {
    origin: L,
}

impl<L> ChartLegendLayer<L> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: L) -> Self {
        Self { origin }
    }
}

impl<L: ChartLayer> ChartLayer for ChartLegendLayer<L> {
    fn paint(&self, pen: ChartPen, target: &mut dyn MeshTarget) {
        self.origin.paint(pen, target);
        let ux = pen.inv_aspect();
        pen.present_pulse(|ship_col, _, _, _| {
            let items = [
                ("SHIP (LIVE)", ship_col),
                ("COAST DRIFT", Vec3::new(0.32, 0.92, 0.56)),
                ("PLOTTED COURSE", Vec3::new(0.30, 0.94, 1.00)),
                ("50% FLIP POINT", Vec3::new(1.00, 0.86, 0.24)),
            ];
            for (idx, (label, col)) in items.into_iter().enumerate() {
                let y = -0.57 - (idx as f32) * 0.042;
                ScreenBounds::new(-0.895, y - 0.007, -0.895 + 0.016 * ux, y + 0.007).emit_fill(col, target);
                PixelStamp::new(0.0036 * ux, 0.0052, col).emit_left(label, -0.895 + 0.028 * ux, y, target);
            }
        });
    }
}
