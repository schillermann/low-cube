use glam::Vec3;
use world::{MeshTarget, Quad, SatchelManifest};
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, SlabContour, SlabInk, TabletInk};
use super::catalog::{ChamberAtmosphere, SmeltRecipe};

const ORANGE: Vec3 = Vec3::new(0.98, 0.56, 0.16);
const CYAN: Vec3 = Vec3::new(0.26, 0.90, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);
const LOCK_RED: Vec3 = Vec3::new(0.96, 0.42, 0.24);

/// Axis-aligned rectangle inside the `ArcFurnace` glass tablet face (`4` private fields).
#[derive(Clone, Copy)]
pub(super) struct FurnaceRect {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

impl FurnaceRect {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub(super) fn chamber_banner(contour: SlabContour) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        Self::new(-rx + 0.022, ry - 0.070, rx - 0.022, ry - 0.044)
    }

    pub(super) fn row(contour: SlabContour, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y1 = ry - 0.080 - (idx as f32) * 0.056;
        Self::new(-rx + 0.022, y1 - 0.048, 0.032, y1)
    }

    pub(super) fn button(contour: SlabContour, close: bool) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y0 = -ry + 0.040;
        if close {
            Self::new(rx - 0.125, y0, rx - 0.022, y0 + 0.030)
        } else {
            Self::new(-rx + 0.022, y0, 0.032, y0 + 0.030)
        }
    }

    pub(super) fn contains(self, pt: (f32, f32)) -> bool {
        pt.0 >= self.x0 && pt.0 <= self.x1 && pt.1 >= self.y0 && pt.1 <= self.y1
    }

    pub(super) fn center(self) -> (f32, f32) {
        ((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }

    pub(super) fn emit_glow(
        self,
        slate: &LimbFrame,
        normal: Vec3,
        z: f32,
        col: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        target.push_quad(Quad::glowing(
            slate.point(self.x0, self.y0, z),
            slate.point(self.x1, self.y0, z),
            slate.point(self.x1, self.y1, z),
            slate.point(self.x0, self.y1, z),
            normal,
            col,
            glow,
        ));
    }

    pub(super) fn emit_row_labels(
        self,
        recipe: SmeltRecipe,
        manifest: &SatchelManifest,
        chamber: ChamberAtmosphere,
        focused: bool,
        slate: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let locked = recipe.vacuum_locked(chamber);
        let ready = recipe.ready_in(manifest, chamber);
        let title_col = if locked {
            Vec3::new(0.70, 0.58, 0.52)
        } else if focused {
            ORANGE
        } else {
            ICE
        };
        let label = format!("{}  (+{}X)", recipe.title(), recipe.batch_yield());
        DaylightInk::new(SlabInk::row(title_col))
            .left(&label, self.x0 + 0.012, self.y1 - 0.014, slate, target);
        let badge_col = if locked {
            LOCK_RED
        } else if ready {
            EMERALD
        } else {
            Vec3::new(0.56, 0.72, 0.84)
        };
        DaylightInk::new(SlabInk::meta(badge_col))
            .right(recipe.badge_caption(manifest, chamber), self.x1 - 0.008, self.y1 - 0.014, slate, target);
        DaylightInk::new(SlabInk::meta(CYAN))
            .left(&recipe.cost_caption(manifest), self.x0 + 0.012, self.y0 + 0.013, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.68, 0.82, 0.94)))
            .right(&recipe.stock_caption(manifest), self.x1 - 0.008, self.y0 + 0.013, slate, target);
    }

    pub(super) fn emit_centered_label(self, caption: &str, col: Vec3, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (cx, cy) = self.center();
        DaylightInk::new(SlabInk::body(col)).center(caption, cx, cy, slate, target);
    }
}
