use glam::Vec3;
use world::{MeshTarget, Quad, SatchelManifest};
use crate::attire::{LimbFrame, TabletPresentation};
use crate::holo_slate::{DaylightInk, SlabContour, SlabInk, TabletInk};
use crate::menu::ScreenPoint;
use super::catalog::{ShopCategory, ShopRecipe, ShopSelection};

const SHOP_LIFT_ORIGIN: f32 = 0.45;
pub(super) const ORANGE: Vec3 = Vec3::new(0.96, 0.56, 0.18);
pub(super) const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
pub(super) const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
pub(super) const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);

/// Polymorphic open/closed state of `AssemblyBenchOverlay` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum ShopModalState {
    Closed(ScreenPoint),
    Open(ShopSelection, ScreenPoint, TabletPresentation),
}

impl ShopModalState {
    const fn pointer(self) -> ScreenPoint {
        match self {
            Self::Closed(pt) | Self::Open(_, pt, _) => pt,
        }
    }

    pub(super) const fn closed(self) -> Self { Self::Closed(self.pointer()) }

    pub(super) const fn opened(self) -> Self {
        Self::Open(ShopSelection::initial(), self.pointer(), TabletPresentation::new(SHOP_LIFT_ORIGIN))
    }

    pub(super) const fn with_pointer(self, point: ScreenPoint) -> Self {
        match self {
            Self::Closed(_) => Self::Closed(point),
            Self::Open(sel, _, lift) => Self::Open(sel, point, lift),
        }
    }

    pub(super) const fn with_selection(self, selection: ShopSelection) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(_, pt, lift) => Self::Open(selection, pt, lift),
        }
    }

    pub(super) fn stepped(self, dt: f32) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(sel, pt, lift) => Self::Open(sel.advanced(dt), pt, lift.step_toward(true, dt)),
        }
    }
}

/// Polymorphic pointer click target on the `AssemblyBench` Machine Shop tablet.
#[derive(Clone, Copy)]
pub(super) enum ShopClick {
    Idle,
    Tab(ShopCategory),
    Select(usize),
    Fabricate,
    Close,
}

/// Bounded interactive hit-box on the `AssemblyBench` glass tablet (`4` fields).
#[derive(Clone, Copy)]
pub(super) struct ShopRect {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

impl ShopRect {
    pub(super) const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub(super) fn tab(contour: SlabContour, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let count = ShopCategory::ALL.len() as f32;
        let span = (0.032 - (-rx + 0.022)) / count;
        let x0 = -rx + 0.022 + (idx as f32) * span;
        Self::new(x0, ry - 0.070, x0 + span - 0.004, ry - 0.044)
    }

    pub(super) fn row(contour: SlabContour, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y1 = ry - 0.078 - (idx as f32) * 0.0355;
        Self::new(-rx + 0.022, y1 - 0.0315, 0.032, y1)
    }

    pub(super) fn fabricate_button(contour: SlabContour) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y0 = -ry + 0.036;
        Self::new(-rx + 0.022, y0, 0.032, y0 + 0.028)
    }

    pub(super) fn close_button(contour: SlabContour) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y0 = -ry + 0.036;
        Self::new(rx - 0.125, y0, rx - 0.022, y0 + 0.028)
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
        recipe: ShopRecipe,
        manifest: &SatchelManifest,
        focused: bool,
        slate: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let ready = recipe.affordable_in(manifest);
        DaylightInk::new(SlabInk::meta(if focused { ORANGE } else { ICE }))
            .left(recipe.label(), self.x0 + 0.008, self.y1 - 0.009, slate, target);
        let badge = if ready { "READY" } else { "NEED MATS" };
        DaylightInk::new(SlabInk::meta(if ready { EMERALD } else { Vec3::new(0.56, 0.70, 0.82) }))
            .right(badge, self.x1 - 0.006, self.y1 - 0.009, slate, target);
        DaylightInk::new(SlabInk::meta(CYAN))
            .left(&recipe.cost_caption(manifest), self.x0 + 0.008, self.y0 + 0.008, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.68, 0.82, 0.94)))
            .right(&recipe.stock_caption(manifest), self.x1 - 0.006, self.y0 + 0.008, slate, target);
    }

    pub(super) fn emit_centered_label(self, caption: &str, col: Vec3, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (cx, cy) = self.center();
        DaylightInk::new(SlabInk::meta(col)).center(caption, cx, cy, slate, target);
    }
}
