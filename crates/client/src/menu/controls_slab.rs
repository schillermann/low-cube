use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;
use crate::holo_slate::{GlassSlab, SlabContour};

const VIEWPORT_WELL_GLOW: f32 = -8.68;
const VIEWPORT_FRAME_GLOW: f32 = -8.26;
const PILL_GLOW: f32 = -8.38;
const ACCENT_PILL_GLOW: f32 = -8.30;
const FOOTER_WELL_GLOW: f32 = -8.52;
const HAIRLINE_GLOW: f32 = -8.40;

/// Immutable glowing glass rectangle positioned in local tablet coordinates (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SlabPane {
    rect: (f32, f32, f32, f32),
    depth: f32,
    color: Vec3,
    glow: f32,
}

impl SlabPane {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(rect: (f32, f32, f32, f32), depth: f32, color: Vec3, glow: f32) -> Self {
        Self { rect, depth, color, glow }
    }

    pub(super) fn emit(self, frame: &LimbFrame, normal: Vec3, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.rect;
        target.push_quad(Quad::glowing(
            frame.point(x0, y0, self.depth),
            frame.point(x1, y0, self.depth),
            frame.point(x1, y1, self.depth),
            frame.point(x0, y1, self.depth),
            normal,
            self.color,
            self.glow,
        ));
    }
}

/// `GlassSlab` decorator layering top-left geometric status badges and the translucent blue header pill (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct StatusHeaderSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
}

impl<S> StatusHeaderSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3) -> Self {
        Self { origin, contour, accent }
    }
}

impl<S: GlassSlab> GlassSlab for StatusHeaderSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let normal = self.contour.normal_on(frame);
        let blue_pill = Vec3::new(0.14, 0.46, 0.80);
        for pane in [
            SlabPane::new((-0.288, 0.160, -0.271, 0.176), 0.0152, Vec3::new(0.76, 0.90, 1.0), ACCENT_PILL_GLOW),
            SlabPane::new((-0.264, 0.160, -0.248, 0.176), 0.0152, Vec3::new(1.0, 0.62, 0.20), ACCENT_PILL_GLOW),
            SlabPane::new((-0.240, 0.160, -0.224, 0.176), 0.0152, self.accent, ACCENT_PILL_GLOW),
            SlabPane::new((-0.204, 0.155, 0.176, 0.181), 0.0152, blue_pill, PILL_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
    }
}

/// `GlassSlab` decorator stamping the upper-right geometric circular seal emblem (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct EmblemSlab<S> {
    origin: S,
    contour: SlabContour,
    center: (f32, f32),
    accent: Vec3,
}

impl<S> EmblemSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, center: (f32, f32), accent: Vec3) -> Self {
        Self { origin, contour, center, accent }
    }
}

impl<S: GlassSlab> GlassSlab for EmblemSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let normal = self.contour.normal_on(frame);
        let (cx, cy) = self.center;
        let (segments, r_in, r_out) = (8usize, 0.017_f32, 0.022_f32);
        for i in 0..segments {
            let a0 = (i as f32) * std::f32::consts::TAU / (segments as f32);
            let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (segments as f32);
            let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
            target.push_quad(Quad::glowing(
                frame.point(cx + c0 * r_in, cy + s0 * r_in, 0.0150),
                frame.point(cx + c0 * r_out, cy + s0 * r_out, 0.0150),
                frame.point(cx + c1 * r_out, cy + s1 * r_out, 0.0150),
                frame.point(cx + c1 * r_in, cy + s1 * r_in, 0.0150),
                normal,
                self.accent * 0.88,
                VIEWPORT_FRAME_GLOW,
            ));
        }
        SlabPane::new((cx - 0.006, cy - 0.006, cx + 0.006, cy + 0.006), 0.0148, Vec3::new(0.76, 0.94, 1.0), ACCENT_PILL_GLOW)
            .emit(frame, normal, target);
    }
}

/// `GlassSlab` decorator layering the dark obsidian smoky console viewport, glowing cyan border, and hairlines (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ConsoleViewportSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
    split_columns: bool,
}

impl<S> ConsoleViewportSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3, split_columns: bool) -> Self {
        Self { origin, contour, accent, split_columns }
    }
}

impl<S: GlassSlab> GlassSlab for ConsoleViewportSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let normal = self.contour.normal_on(frame);
        let (vx0, vy0, vx1, vy1, t) = (-0.290, -0.092, 0.228, 0.140, 0.0020);
        SlabPane::new((vx0, vy0, vx1, vy1), 0.0155, Vec3::new(0.014, 0.022, 0.036), VIEWPORT_WELL_GLOW)
            .emit(frame, normal, target);
        for edge in [
            (vx0, vy1 - t, vx1, vy1),
            (vx0, vy0, vx1, vy0 + t),
            (vx0, vy0, vx0 + t, vy1),
            (vx1 - t, vy0, vx1, vy1),
        ] {
            SlabPane::new(edge, 0.0150, self.accent, VIEWPORT_FRAME_GLOW).emit(frame, normal, target);
        }
        if self.split_columns {
            SlabPane::new((-0.032, -0.048, -0.030, 0.114), 0.0150, self.accent * 0.70, HAIRLINE_GLOW)
                .emit(frame, normal, target);
        }
        SlabPane::new((vx0 + 0.012, -0.053, vx1 - 0.012, -0.051), 0.0150, self.accent * 0.72, HAIRLINE_GLOW)
            .emit(frame, normal, target);
    }
}

/// `GlassSlab` decorator adding the lower quick-access bar, stow footer capsule, and right telemetry card (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct DeckConsoleSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
}

impl<S> DeckConsoleSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3) -> Self {
        Self { origin, contour, accent }
    }
}

impl<S: GlassSlab> GlassSlab for DeckConsoleSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let normal = self.contour.normal_on(frame);
        let blue_pill = Vec3::new(0.14, 0.46, 0.80);
        for pane in [
            SlabPane::new((-0.290, -0.134, 0.105, -0.106), 0.0154, blue_pill, PILL_GLOW),
            SlabPane::new((-0.290, -0.134, -0.226, -0.106), 0.0151, Vec3::new(0.20, 0.64, 0.96), ACCENT_PILL_GLOW),
            SlabPane::new((-0.290, -0.180, 0.105, -0.146), 0.0154, Vec3::new(0.02, 0.05, 0.09), FOOTER_WELL_GLOW),
            SlabPane::new((0.048, -0.175, 0.099, -0.151), 0.0150, Vec3::new(0.20, 0.68, 0.96), ACCENT_PILL_GLOW),
            SlabPane::new((0.120, -0.180, 0.264, -0.106), 0.0154, Vec3::new(0.12, 0.36, 0.62), PILL_GLOW),
            SlabPane::new((0.136, -0.154, 0.186, -0.138), 0.0150, self.accent, ACCENT_PILL_GLOW),
            SlabPane::new((0.198, -0.154, 0.248, -0.138), 0.0150, self.accent, ACCENT_PILL_GLOW),
            SlabPane::new((0.136, -0.171, 0.248, -0.163), 0.0150, Vec3::new(0.24, 0.78, 0.96), HAIRLINE_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
    }
}
