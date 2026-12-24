use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::holo_slate::{DaylightInk, GlassSlab, SlabContour, SlabInk, TabletInk};
use super::limb::LimbFrame;
use super::tray_state::InventoryTab;

const PILL_GLOW: f32 = -8.38;
const ACCENT_PILL_GLOW: f32 = -8.30;
const MUTED_PILL_GLOW: f32 = -8.48;
const FOOTER_WELL_GLOW: f32 = -8.52;

/// Immutable glowing glass rectangle positioned in local tablet coordinates (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct GlassTile {
    rect: (f32, f32, f32, f32),
    depth: f32,
    color: Vec3,
    glow: f32,
}

impl GlassTile {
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

/// `GlassSlab` layer painting top-left status pips and the dual `CARGO | EVA SUIT` header tabs (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct InventoryHeaderSlab {
    contour: SlabContour,
    accent: Vec3,
    tab: InventoryTab,
}

impl InventoryHeaderSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn with_tab(contour: SlabContour, accent: Vec3, tab: InventoryTab) -> Self {
        Self { contour, accent, tab }
    }

    #[cfg(test)]
    pub(super) const fn new(contour: SlabContour, accent: Vec3) -> Self {
        Self::with_tab(contour, accent, InventoryTab::Cargo)
    }
}

impl GlassSlab for InventoryHeaderSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let top_mid = ry - 0.027;
        for tile in [
            GlassTile::new((-rx + 0.018, top_mid - 0.007, -rx + 0.032, top_mid + 0.007), 0.0152, Vec3::new(0.76, 0.90, 1.0), ACCENT_PILL_GLOW),
            GlassTile::new((-rx + 0.038, top_mid - 0.007, -rx + 0.052, top_mid + 0.007), 0.0152, Vec3::new(1.0, 0.62, 0.20), ACCENT_PILL_GLOW),
            GlassTile::new((-rx + 0.058, top_mid - 0.007, -rx + 0.072, top_mid + 0.007), 0.0152, self.accent, ACCENT_PILL_GLOW),
        ] {
            tile.emit(frame, normal, target);
        }
        let (left_x0, left_x1) = (-rx + 0.084, -0.006);
        let (right_x0, right_x1) = (0.006, rx - 0.076);
        let cargo_on = !self.tab.eva_suit();
        let (c_bg, c_glow, c_ink) = if cargo_on {
            (Vec3::new(0.14, 0.46, 0.80), PILL_GLOW, Vec3::new(0.95, 0.99, 1.0))
        } else {
            (Vec3::new(0.05, 0.14, 0.24), MUTED_PILL_GLOW, Vec3::new(0.54, 0.76, 0.90))
        };
        let (s_bg, s_glow, s_ink) = if !cargo_on {
            (Vec3::new(0.14, 0.50, 0.76), PILL_GLOW, Vec3::new(0.95, 0.99, 1.0))
        } else {
            (Vec3::new(0.05, 0.14, 0.24), MUTED_PILL_GLOW, Vec3::new(0.54, 0.76, 0.90))
        };
        GlassTile::new((left_x0, top_mid - 0.013, left_x1, top_mid + 0.013), 0.0152, c_bg, c_glow).emit(frame, normal, target);
        GlassTile::new((right_x0, top_mid - 0.013, right_x1, top_mid + 0.013), 0.0152, s_bg, s_glow).emit(frame, normal, target);
        DaylightInk::new(SlabInk::heading(c_ink)).center("CARGO MANIFEST", (left_x0 + left_x1) * 0.5, top_mid, frame, target);
        DaylightInk::new(SlabInk::heading(s_ink)).center("EVA SUIT", (right_x0 + right_x1) * 0.5, top_mid, frame, target);
    }
}

/// `GlassSlab` layer painting the bottom Expanse control strip and quick-tag pill (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct InventoryFooterSlab {
    contour: SlabContour,
    tab: InventoryTab,
}

impl InventoryFooterSlab {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn with_tab(contour: SlabContour, tab: InventoryTab) -> Self {
        Self { contour, tab }
    }

    #[cfg(test)]
    pub(super) const fn new(contour: SlabContour) -> Self {
        Self::with_tab(contour, InventoryTab::Cargo)
    }
}

impl GlassSlab for InventoryFooterSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(frame);
        let (foot_y0, foot_y1) = (-ry + 0.010, -ry + 0.034);
        GlassTile::new((-rx + 0.024, foot_y0, rx - 0.048, foot_y1), 0.0154, Vec3::new(0.02, 0.05, 0.09), FOOTER_WELL_GLOW)
            .emit(frame, normal, target);
        GlassTile::new((-rx + 0.024, foot_y0, -rx + 0.080, foot_y1), 0.0151, Vec3::new(0.20, 0.64, 0.96), ACCENT_PILL_GLOW)
            .emit(frame, normal, target);
        let foot_mid = (foot_y0 + foot_y1) * 0.5;
        DaylightInk::new(SlabInk::meta(Vec3::new(0.95, 0.99, 1.0))).center("TAB", -rx + 0.052, foot_mid, frame, target);
        let hint = if self.tab.eva_suit() {
            "W/S: SLOT   A/D: TURN   ENTER: EQUIP   TAB: CARGO   ESC: CLOSE"
        } else {
            "WASD: SELECT   ENTER: EQUIP   TAB: EVA SUIT   ESC: CLOSE"
        };
        DaylightInk::new(SlabInk::body(Vec3::new(0.56, 0.92, 1.0))).left(hint, -rx + 0.090, foot_mid, frame, target);
    }
}
