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
const SOLID_UI_GLOW: f32 = -1.0;
const SOLID_UI_NORMAL: Vec3 = Vec3::new(0.0, 1.0, 1.0);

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

    /// Opaque (`alpha = 1.0`) unshaded UI rectangle positioned in local tablet coordinates.
    pub(super) const fn solid(rect: (f32, f32, f32, f32), depth: f32, color: Vec3) -> Self {
        Self::new(rect, depth, color, SOLID_UI_GLOW)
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

    pub(super) fn emit_solid(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.emit(frame, SOLID_UI_NORMAL, target);
    }
}

/// `GlassSlab` decorator layering compact top-left status pips and the Expanse header pill (`4` private fields).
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
        let pill_x0 = -rx + 0.062;
        let pill_x1 = rx - 0.060;
        for pane in [
            MenuSlabPane::new((-rx + 0.016, cy - 0.005, -rx + 0.025, cy + 0.005), 0.0150, ICE, ACCENT_PILL_GLOW),
            MenuSlabPane::new((-rx + 0.030, cy - 0.005, -rx + 0.039, cy + 0.005), 0.0150, AMBER, ACCENT_PILL_GLOW),
            MenuSlabPane::new((-rx + 0.044, cy - 0.005, -rx + 0.053, cy + 0.005), 0.0150, self.accent, ACCENT_PILL_GLOW),
            MenuSlabPane::new((pill_x0, cy - 0.011, pill_x1, cy + 0.011), 0.0152, pill_col, PILL_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
        let banner = if self.hosted {
            "LOW CUBE // PORTAL LIVE"
        } else {
            "LOW CUBE // TERMINAL"
        };
        DaylightInk::new(SlabInk::meta(ICE)).center(banner, (pill_x0 + pill_x1) * 0.5, cy, frame, target);
    }
}

/// Compact `GlassSlab` stage layering the centered dark obsidian identity ribbon with top/bottom hairlines (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct MainMenuRibbonSlab {
    contour: SlabContour,
    accent: Vec3,
    hosted: bool,
}

impl MainMenuRibbonSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(contour: SlabContour, accent: Vec3, hosted: bool) -> Self {
        Self { contour, accent, hosted }
    }
}

impl GlassSlab for MainMenuRibbonSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, _) = self.contour.measure(|x, y| (x, y));
        let normal = self.contour.normal_on(frame);
        let (x0, y0, x1, y1) = (-rx + 0.014, 0.120, rx - 0.014, 0.174);
        MenuSlabPane::new((x0, y0, x1, y1), 0.0154, Vec3::new(0.012, 0.022, 0.038), RIBBON_WELL_GLOW)
            .emit(frame, normal, target);
        MenuSlabPane::new((x0, y1 - 0.0018, x1, y1), 0.0148, self.accent, RIBBON_LINE_GLOW)
            .emit(frame, normal, target);
        MenuSlabPane::new((x0, y0, x1, y0 + 0.0018), 0.0148, self.accent * 0.80, -8.28)
            .emit(frame, normal, target);
        let telemetry = if self.hosted {
            "SYS.LINK // PORTAL ACTIVE"
        } else {
            "SYS.LINK"
        };
        let tel_col = if self.hosted { EMERALD } else { AMBER };
        DaylightInk::new(SlabInk::meta(tel_col)).center(telemetry, 0.0, 0.158, frame, target);
        DaylightInk::new(SlabInk::dossier(CYAN)).center("LOW CUBE", 0.0, 0.137, frame, target);
    }
}

/// Compact `GlassSlab` stage adding the smoky vertical button-deck well, divider hairlines, and centered footer (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct MainMenuDeckSlab {
    contour: SlabContour,
    accent: Vec3,
}

impl MainMenuDeckSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(contour: SlabContour, accent: Vec3) -> Self {
        Self { contour, accent }
    }
}

impl GlassSlab for MainMenuDeckSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (_, ry) = self.contour.measure(|x, y| (x, y));
        let normal = self.contour.normal_on(frame);
        for pane in [
            MenuSlabPane::new((-0.136, -0.182, 0.136, 0.112), 0.0152, Vec3::new(0.02, 0.05, 0.09), CARD_GLOW),
            MenuSlabPane::new((-0.124, 0.052, 0.124, 0.0536), 0.0146, self.accent * 0.78, HAIRLINE_GLOW),
            MenuSlabPane::new((-0.124, -0.129, 0.124, -0.1274), 0.0146, self.accent * 0.78, HAIRLINE_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
        DaylightInk::new(SlabInk::meta(Vec3::new(0.62, 0.90, 1.0)))
            .center("[W/S] NAV // [ENTER] SELECT", 0.0, -ry + 0.020, frame, target);
    }
}
