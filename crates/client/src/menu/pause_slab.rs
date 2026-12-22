use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, GlassSlab, SlabContour, SlabInk, TabletInk};
use super::glyph::{PixelStamp, TextInk};

const RIBBON_WELL_GLOW: f32 = -8.78;
const RIBBON_LINE_GLOW: f32 = -8.30;
const PILL_GLOW: f32 = -8.46;
const ACCENT_PILL_GLOW: f32 = -8.32;
const SCANLINE_GLOW: f32 = -8.08;
const HAIRLINE_GLOW: f32 = -8.34;
const SOLID_UI_GLOW: f32 = -1.0;
const SOLID_UI_NORMAL: Vec3 = Vec3::new(0.0, 1.0, 1.0);

const PHOSPHOR: Vec3 = Vec3::new(0.24, 0.98, 0.48);
const PHOSPHOR_MINT: Vec3 = Vec3::new(0.84, 1.00, 0.88);
const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.16);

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

/// Thick, sharp-mitered double-chevron (`<<`) cutout punched through a focused Nostromo button (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ChevronCutout {
    right_x: f32,
    center_y: f32,
    half_height: f32,
    depth: f32,
}

impl ChevronCutout {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(right_x: f32, center_y: f32, half_height: f32, depth: f32) -> Self {
        Self { right_x, center_y, half_height, depth }
    }

    pub(super) fn emit(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let hh = self.half_height;
        let dx = hh * 0.78;
        let thick = hh * 0.30;
        let pitch = thick * 2.65;
        let right_apex = self.right_x - dx - thick;
        let chevron_col = Vec3::ONE;
        for apex in [right_apex - pitch, right_apex] {
            let cy = self.center_y;
            let upper = [
                frame.point(apex, cy, self.depth),
                frame.point(apex + thick, cy, self.depth),
                frame.point(apex + dx + thick, cy + hh, self.depth),
                frame.point(apex + dx, cy + hh, self.depth),
            ];
            let lower = [
                frame.point(apex + dx, cy - hh, self.depth),
                frame.point(apex + dx + thick, cy - hh, self.depth),
                frame.point(apex + thick, cy, self.depth),
                frame.point(apex, cy, self.depth),
            ];
            for quad in [upper, lower] {
                target.push_quad(Quad::glowing(
                    quad[0],
                    quad[1],
                    quad[2],
                    quad[3],
                    SOLID_UI_NORMAL,
                    chevron_col,
                    SOLID_UI_GLOW,
                ));
            }
        }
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
            Vec3::new(0.28, 0.18, 0.04)
        } else {
            Vec3::new(0.05, 0.24, 0.11)
        };
        let pill_x0 = -rx + 0.062;
        let pill_x1 = rx - 0.060;
        for pane in [
            MenuSlabPane::new((-rx + 0.016, cy - 0.005, -rx + 0.025, cy + 0.005), 0.0150, PHOSPHOR_MINT, ACCENT_PILL_GLOW),
            MenuSlabPane::new((-rx + 0.030, cy - 0.005, -rx + 0.039, cy + 0.005), 0.0150, AMBER, ACCENT_PILL_GLOW),
            MenuSlabPane::new((-rx + 0.044, cy - 0.005, -rx + 0.053, cy + 0.005), 0.0150, self.accent, ACCENT_PILL_GLOW),
            MenuSlabPane::new((pill_x0, cy - 0.011, pill_x1, cy + 0.011), 0.0152, pill_col, PILL_GLOW),
            MenuSlabPane::new((pill_x0, cy + 0.0094, pill_x1, cy + 0.011), 0.0148, self.accent, RIBBON_LINE_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
        let banner = if self.hosted {
            "MU-TH-UR // PORTAL LIVE"
        } else {
            "MU-TH-UR // 2037"
        };
        DaylightInk::new(SlabInk::meta(PHOSPHOR_MINT)).center(banner, (pill_x0 + pill_x1) * 0.5, cy, frame, target);
    }
}

/// Compact `GlassSlab` stage layering the Nostromo CRT phosphor title ribbon (`3` private fields).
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
        MenuSlabPane::new((x0, y0, x1, y1), 0.0154, Vec3::new(0.012, 0.036, 0.020), RIBBON_WELL_GLOW)
            .emit(frame, normal, target);
        MenuSlabPane::new((x0, y1 - 0.0022, x1, y1), 0.0148, self.accent, RIBBON_LINE_GLOW)
            .emit(frame, normal, target);
        MenuSlabPane::new((x0, y1 - 0.0052, x1, y1 - 0.0040), 0.0148, self.accent * 0.65, HAIRLINE_GLOW)
            .emit(frame, normal, target);
        MenuSlabPane::new((x0, y0, x1, y0 + 0.0022), 0.0148, self.accent * 0.85, RIBBON_LINE_GLOW)
            .emit(frame, normal, target);
        let telemetry = if self.hosted {
            "SYS.LINK // PORTAL ACTIVE"
        } else {
            "SYS.LINK"
        };
        let tel_col = if self.hosted { PHOSPHOR } else { AMBER };
        DaylightInk::new(SlabInk::meta(tel_col)).center(telemetry, 0.0, 0.157, frame, target);
        DaylightInk::new(SlabInk::dossier(PHOSPHOR)).center("LOW CUBE", 0.0, 0.136, frame, target);
    }
}

/// Compact `GlassSlab` stage adding the Nostromo CRT scanline well, divider bars, and footer (`2` private fields).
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

    fn emit_footer(&self, y: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let segments = [
            ("[W/S] ", PHOSPHOR),
            ("NAV // ", Vec3::ONE),
            ("[ENTER] ", PHOSPHOR),
            ("SELECT", Vec3::ONE),
        ];
        let ruler = PixelStamp::new(0.00150, 0.00150, PHOSPHOR);
        let total_w: f32 = segments.iter().map(|(text, _)| ruler.width_of(text)).sum();
        let mut cursor_x = -total_w * 0.5;
        for (text, color) in segments {
            DaylightInk::new(SlabInk::meta(color)).left(text, cursor_x, y, frame, target);
            cursor_x += ruler.width_of(text);
        }
    }
}

impl GlassSlab for MainMenuDeckSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (_, ry) = self.contour.measure(|x, y| (x, y));
        let normal = self.contour.normal_on(frame);
        for pane in [
            MenuSlabPane::new((-0.134, 0.080, 0.134, 0.083), 0.0150, PHOSPHOR, SCANLINE_GLOW),
            MenuSlabPane::new((-0.134, 0.012, 0.134, 0.015), 0.0150, PHOSPHOR, SCANLINE_GLOW),
            MenuSlabPane::new((-0.134, -0.056, 0.134, -0.053), 0.0150, PHOSPHOR, SCANLINE_GLOW),
            MenuSlabPane::new((-0.134, -0.148, 0.134, -0.145), 0.0150, PHOSPHOR, SCANLINE_GLOW),
            MenuSlabPane::new((-0.124, 0.052, 0.124, 0.0538), 0.0146, self.accent * 0.85, HAIRLINE_GLOW),
            MenuSlabPane::new((-0.124, -0.129, 0.124, -0.1272), 0.0146, AMBER * 0.85, HAIRLINE_GLOW),
        ] {
            pane.emit(frame, normal, target);
        }
        self.emit_footer(-ry + 0.020, frame, target);
    }
}
