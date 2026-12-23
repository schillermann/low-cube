use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad};
use super::hud_pen::HudPen;
use super::phosphor::PhosphorTone;

const ARC_INNER: f32 = 0.515;
const ARC_OUTER: f32 = 0.542;
const SEGMENTS: usize = 14;
const WELL_HUD: Vec3 = PhosphorTone::GlassTint.color();

/// Focused 1-method contract for composable curved HUD arc layers.
pub(super) trait ArcLayer {
    fn paint(&self, arc: ArcFrame, target: &mut dyn MeshTarget);
}

/// Composite `ArcLayer` painting an ordered slice of curved gauge layers (`1` field).
#[derive(Clone, Copy)]
pub(super) struct ArcLayers<'a> {
    layers: &'a [&'a dyn ArcLayer],
}

impl<'a> ArcLayers<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(layers: &'a [&'a dyn ArcLayer]) -> Self {
        Self { layers }
    }
}

impl ArcLayer for ArcLayers<'_> {
    fn paint(&self, arc: ArcFrame, target: &mut dyn MeshTarget) {
        for layer in self.layers {
            layer.paint(arc, target);
        }
    }
}

/// Immutable polar coordinate frame for curved HUD gauges concentric with the compass ring (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcFrame {
    pen: HudPen,
    center: Vec2,
    angles: (f32, f32),
}

impl ArcFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(pen: HudPen, center: Vec2, angles: (f32, f32)) -> Self {
        Self { pen, center, angles }
    }

    fn point(&self, angle: f32, radius: f32) -> Vec2 {
        self.pen.step_ndc(self.center, Vec2::new(angle.cos() * radius, angle.sin() * radius))
    }

    fn angle_at(&self, frac: f32) -> f32 {
        let f = frac.clamp(0.0, 1.0);
        self.angles.0 + (self.angles.1 - self.angles.0) * f
    }

    fn emit_beam(&self, a: Vec2, b: Vec2, w: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        self.pen.emit_beam(a, b, w, col, glow, target);
    }

    fn emit_wedge(&self, a0: f32, a1: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let p0 = self.point(a0, ARC_INNER);
        let p1 = self.point(a0, ARC_OUTER);
        let p2 = self.point(a1, ARC_OUTER);
        let p3 = self.point(a1, ARC_INNER);
        let norm = if glow < 0.0 { Vec3::new(0.0, 1.0, 1.0) } else { Vec3::Z };
        target.push_quad(Quad::glowing(
            Vec3::new(p0.x, p0.y, 0.0),
            Vec3::new(p1.x, p1.y, 0.0),
            Vec3::new(p2.x, p2.y, 0.0),
            Vec3::new(p3.x, p3.y, 0.0),
            norm,
            col,
            glow,
        ));
    }
}

/// Origin `ArcLayer` painting the inner phosphor rail and cardinal graduation ticks (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcRail {
    col: Vec3,
    glow: f32,
}

impl ArcRail {
    pub(super) const fn new(col: Vec3, glow: f32) -> Self {
        Self { col, glow }
    }
}

impl ArcLayer for ArcRail {
    fn paint(&self, arc: ArcFrame, target: &mut dyn MeshTarget) {
        for i in 0..SEGMENTS {
            let a0 = arc.angle_at((i as f32) / (SEGMENTS as f32));
            let a1 = arc.angle_at(((i + 1) as f32) / (SEGMENTS as f32));
            arc.emit_beam(arc.point(a0, ARC_INNER - 0.005), arc.point(a1, ARC_INNER - 0.005), 0.0012, self.col, self.glow, target);
        }
        for frac in [0.0_f32, 0.25, 0.50, 0.75, 1.0] {
            let a = arc.angle_at(frac);
            let end_cap = frac == 0.0 || frac == 1.0;
            let (r0, r1) = if end_cap { (ARC_INNER - 0.011, ARC_OUTER + 0.010) } else { (ARC_OUTER + 0.002, ARC_OUTER + 0.010) };
            arc.emit_beam(arc.point(a, r0), arc.point(a, r1), if end_cap { 0.0018 } else { 0.0011 }, self.col, self.glow, target);
        }
    }
}

/// `ArcLayer` painting the 14 outer segmented phosphor cells without `Option` (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SegmentedArc {
    fill_glow: (f32, f32),
    fill_col: Vec3,
    cap_col: Vec3,
}

impl SegmentedArc {
    pub(super) const fn new(fill_glow: (f32, f32), fill_col: Vec3, cap_col: Vec3) -> Self {
        Self { fill_glow, fill_col, cap_col }
    }
}

impl ArcLayer for SegmentedArc {
    fn paint(&self, arc: ArcFrame, target: &mut dyn MeshTarget) {
        let (fill_frac, fill_glow) = self.fill_glow;
        let clamped = fill_frac.clamp(0.0, 1.0);
        let step = 1.0 / (SEGMENTS as f32);
        let pad = step * 0.14;
        for i in 0..SEGMENTS {
            let f0 = (i as f32) * step + pad;
            let f1 = ((i + 1) as f32) * step - pad;
            let lit = clamped >= f0 && clamped > 0.01;
            let (col, glow) = if lit {
                if i + 1 == SEGMENTS { (self.cap_col, 0.99) } else { (self.fill_col, fill_glow) }
            } else {
                (WELL_HUD, -0.44)
            };
            arc.emit_wedge(arc.angle_at(f0), arc.angle_at(f1), col, glow, target);
        }
    }
}

/// `ArcLayer` painting the concentric inner dual-track counter-arc (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct InnerTrackArc {
    span: (f32, f32),
    col: Vec3,
    glow: f32,
}

impl InnerTrackArc {
    pub(super) const fn new(span: (f32, f32), col: Vec3, glow: f32) -> Self {
        Self { span, col, glow }
    }
}

impl ArcLayer for InnerTrackArc {
    fn paint(&self, arc: ArcFrame, target: &mut dyn MeshTarget) {
        let (lo, hi) = (self.span.0.clamp(0.0, 1.0), self.span.1.clamp(0.0, 1.0));
        let steps = 16usize;
        let r = ARC_INNER - 0.014;
        for i in 0..steps {
            let f0 = (i as f32) / (steps as f32);
            let f1 = ((i + 1) as f32) / (steps as f32);
            let active = hi > lo + 0.01 && f0 >= lo && f0 < hi;
            let (c, w, g) = if active { (self.col, 0.0024, self.glow) } else { (WELL_HUD, 0.0010, -0.32) };
            arc.emit_beam(arc.point(arc.angle_at(f0), r), arc.point(arc.angle_at(f1), r), w, c, g, target);
        }
    }
}

/// `ArcLayer` painting a radial threshold tick across the arc (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ThresholdTickArc {
    frac: f32,
    col: Vec3,
    glow: f32,
}

impl ThresholdTickArc {
    pub(super) const fn new(frac: f32, col: Vec3, glow: f32) -> Self {
        Self { frac, col, glow }
    }
}

impl ArcLayer for ThresholdTickArc {
    fn paint(&self, arc: ArcFrame, target: &mut dyn MeshTarget) {
        let a = arc.angle_at(self.frac);
        arc.emit_beam(arc.point(a, ARC_INNER - 0.014), arc.point(a, ARC_OUTER + 0.016), 0.0024, self.col, self.glow, target);
    }
}

/// `ArcLayer` painting the top and bottom callout captions flanking an arc (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcCaptions<'a> {
    top: (&'a str, Vec3),
    bot: (&'a str, Vec3),
}

impl<'a> ArcCaptions<'a> {
    pub(super) const fn new(top: (&'a str, Vec3), bot: (&'a str, Vec3)) -> Self {
        Self { top, bot }
    }
}

impl ArcLayer for ArcCaptions<'_> {
    fn paint(&self, arc: ArcFrame, target: &mut dyn MeshTarget) {
        let delta = arc.angles.1 - arc.angles.0;
        let top_ang = arc.angles.1 + delta.signum() * 0.085;
        let bot_ang = arc.angles.0 - delta.signum() * 0.085;
        arc.pen.emit_caption(self.top.0, arc.point(top_ang, ARC_OUTER + 0.016), (0.0036, 0.0052), self.top.1, target);
        arc.pen.emit_caption(self.bot.0, arc.point(bot_ang, ARC_OUTER + 0.016), (0.0039, 0.0056), self.bot.1, target);
    }
}
