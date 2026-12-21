use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, GlassSlab, SlabContour, SlabInk, TabletInk};

const RIBBON_WELL_GLOW: f32 = -8.72;
const RIBBON_LINE_GLOW: f32 = -8.24;
const PILL_GLOW: f32 = -8.38;
const ACCENT_PILL_GLOW: f32 = -8.28;
const CARD_GLOW: f32 = -8.42;
const HAIRLINE_GLOW: f32 = -8.32;

const CYAN: Vec3 = Vec3::new(0.28, 0.90, 1.00);
const ICE: Vec3 = Vec3::new(0.94, 0.99, 1.00);
const EMERALD: Vec3 = Vec3::new(0.24, 0.96, 0.72);
const AMBER: Vec3 = Vec3::new(1.00, 0.64, 0.20);

/// Immutable glowing glass rectangle positioned in local tablet coordinates (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct MenuSlabPane {
    rect: (f32, f32, f32, f32),
    depth: f32,
    color: Vec3,
    glow: f32,
}

impl MenuSlabPane {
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

/// `GlassSlab` decorator layering top-left status pips and the rectangular blue Expanse header pill (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct MainMenuHeaderSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
    hosted: bool,
}

impl<S> MainMenuHeaderSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3, hosted: bool) -> Self {
        Self { origin, contour, accent, hosted }
    }
}

impl<S: GlassSlab> GlassSlab for MainMenuHeaderSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|x, y| (x, y));
        let normal = self.contour.normal_on(frame);
        let cy = ry - 0.024;
        let pill_col = if self.hosted {
            Vec3::new(0.08, 0.46, 0.52)
        } else {
            Vec3::new(0.14, 0.44, 0.76)
        };
        for pane in [
            MenuSlabPane::new((-rx + 0.022, cy - 0.0055, -rx + 0.033, cy + 0.0055), 0.0150, ICE, ACCENT_PILL_GLOW),
            MenuSlabPane::new((-rx + 0.039, cy - 0.0055, -rx + 0.050, cy + 0.0055), 0.0150, AMBER, ACCENT_PILL_GLOW),
            MenuSlabPane::new((-rx + 0.056, cy - 0.0055, -rx + 0.067, cy + 0.0055), 0.0150, self.accent, ACCENT_PILL_GLOW),
            MenuSlabPane::new((-rx + 0.082, cy - 0.012, 0.130, cy + 0.012), 0.0152, pill_col, PILL_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
        let banner = if self.hosted {
            "LOW CUBE // PORTAL LIVE"
        } else {
            "LOW CUBE // TERMINAL"
        };
        DaylightInk::new(SlabInk::body(ICE)).center(banner, -0.050, cy, frame, target);
    }
}

/// `GlassSlab` decorator layering the sleek upper dark obsidian ribbon with top/bottom cyan hairlines (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct MainMenuRibbonSlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
    hosted: bool,
}

impl<S> MainMenuRibbonSlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3, hosted: bool) -> Self {
        Self { origin, contour, accent, hosted }
    }
}

impl<S: GlassSlab> GlassSlab for MainMenuRibbonSlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, _) = self.contour.measure(|x, y| (x, y));
        let normal = self.contour.normal_on(frame);
        let (x0, y0, x1, y1) = (-rx + 0.018, 0.036, rx - 0.020, 0.136);
        MenuSlabPane::new((x0, y0, x1, y1), 0.0154, Vec3::new(0.012, 0.022, 0.038), RIBBON_WELL_GLOW)
            .emit(frame, normal, target);
        MenuSlabPane::new((x0, y1 - 0.0018, x1, y1), 0.0148, self.accent, RIBBON_LINE_GLOW)
            .emit(frame, normal, target);
        MenuSlabPane::new((x0, y0, x1, y0 + 0.0018), 0.0148, self.accent * 0.80, -8.28)
            .emit(frame, normal, target);
        let telemetry = if self.hosted {
            "SYS.LINK // PORTAL ACTIVE"
        } else {
            "SYS.LINK // FLIGHT OS ONLINE"
        };
        let tel_col = if self.hosted { EMERALD } else { AMBER };
        DaylightInk::new(SlabInk::meta(tel_col)).left(telemetry, -rx + 0.032, 0.112, frame, target);
        DaylightInk::new(SlabInk::dossier(CYAN)).left("LOW CUBE", -rx + 0.032, 0.072, frame, target);
    }
}

/// `GlassSlab` decorator adding the lower-right cobalt telemetry card and bottom footer prompt (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct MainMenuTelemetrySlab<S> {
    origin: S,
    contour: SlabContour,
    accent: Vec3,
}

impl<S> MainMenuTelemetrySlab<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, contour: SlabContour, accent: Vec3) -> Self {
        Self { origin, contour, accent }
    }
}

impl<S: GlassSlab> GlassSlab for MainMenuTelemetrySlab<S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        let (rx, ry) = self.contour.measure(|x, y| (x, y));
        let normal = self.contour.normal_on(frame);
        let (cx0, cy0, cx1, cy1) = (0.118, -0.136, rx - 0.044, 0.016);
        for pane in [
            MenuSlabPane::new((cx0, cy0, cx1, cy1), 0.0150, Vec3::new(0.08, 0.24, 0.44), CARD_GLOW),
            MenuSlabPane::new((cx0 + 0.018, -0.026, cx0 + 0.056, -0.008), 0.0144, self.accent, RIBBON_LINE_GLOW),
            MenuSlabPane::new((cx1 - 0.056, -0.026, cx1 - 0.018, -0.008), 0.0144, self.accent, RIBBON_LINE_GLOW),
            MenuSlabPane::new((cx0 + 0.018, -0.046, cx1 - 0.018, -0.040), 0.0144, Vec3::new(0.32, 0.86, 1.0), HAIRLINE_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
        DaylightInk::new(SlabInk::meta(Vec3::new(0.62, 0.90, 1.0)))
            .left("[ESC] RESUME   //   SELECT MODULE", -rx + 0.026, -ry + 0.024, frame, target);
    }
}
