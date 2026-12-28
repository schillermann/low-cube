use glam::Vec3;
use world::{MeshTarget, SatchelManifest};
use crate::attire::{
    LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation,
};
use crate::holo_slate::{
    BandedGlassSlab, CubeLogoSlab, DaylightInk, GlassSlab, SlabContour, SlabInk, SlabLayers,
    TabletInk,
};
use crate::menu::widget::{AspectCanvas, ScreenPoint};
use super::catalog::{ShopCategory, ShopSelection};
use super::state::{ShopClick, ShopRect};

const ACTION_PLANE_Z: f32 = 0.0142;
const FOCUS_GLOW: f32 = -8.36;
const IDLE_GLOW: f32 = -8.48;
const WELL_GLOW: f32 = -8.54;
const ORANGE: Vec3 = Vec3::new(0.96, 0.56, 0.18);
const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);

struct ShopContentSlab<'a> {
    contour: SlabContour,
    manifest: &'a SatchelManifest,
    selection: ShopSelection,
    pointer: (f32, f32),
}

impl<'a> ShopContentSlab<'a> {
    const fn new(
        contour: SlabContour,
        manifest: &'a SatchelManifest,
        selection: ShopSelection,
        pointer: (f32, f32),
    ) -> Self {
        Self { contour, manifest, selection, pointer }
    }
}

impl GlassSlab for ShopContentSlab<'_> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(slate);
        DaylightInk::new(SlabInk::heading(ICE))
            .center("MACHINE SHOP // FAB-01  -  CNC & METAL FAB", -0.024, ry - 0.022, slate, target);

        for (idx, &cat) in ShopCategory::ALL.iter().enumerate() {
            let rect = ShopRect::tab(self.contour, idx);
            let active = self.selection.category() == cat;
            let bg = if active { Vec3::new(0.20, 0.44, 0.64) } else { Vec3::new(0.05, 0.13, 0.22) };
            rect.emit_glow(slate, normal, 0.0140, bg, if active { FOCUS_GLOW } else { IDLE_GLOW }, target);
            rect.emit_centered_label(cat.label(), if active { ORANGE } else { ICE }, slate, target);
        }

        let recipes = self.selection.category().recipes();
        for (idx, &recipe) in recipes.iter().enumerate() {
            let rect = ShopRect::row(self.contour, idx);
            let focused = self.selection.matches_row(idx) || rect.contains(self.pointer);
            let bg = if focused { Vec3::new(0.18, 0.40, 0.62) } else { Vec3::new(0.05, 0.13, 0.22) };
            rect.emit_glow(slate, normal, 0.0138, bg, if focused { FOCUS_GLOW } else { IDLE_GLOW }, target);
            rect.emit_row_labels(recipe, self.manifest, focused, slate, target);
        }

        let selected = self.selection.recipe();
        let preview = ShopRect::new(0.048, -ry + 0.076, rx - 0.022, ry - 0.044);
        preview.emit_glow(slate, normal, 0.0144, Vec3::new(0.02, 0.06, 0.11), WELL_GLOW, target);
        let (pcx, pcy) = preview.center();
        let stage = slate.shifted(pcx, pcy + 0.036, -0.028).yawed(self.selection.spin()).scaled(1.65);
        selected.emit_showcase(&stage, target);
        let yield_line = format!("CNC OUTPUT  //  +{} {}", selected.batch_yield(), selected.label());
        DaylightInk::new(SlabInk::meta(CYAN)).center(&yield_line, pcx, -ry + 0.116, slate, target);
        selected.emit_brief(pcx, -ry + 0.098, slate, target);

        let fab_btn = ShopRect::button(self.contour, false);
        let close_btn = ShopRect::button(self.contour, true);
        let fab_col = if selected.affordable_in(self.manifest) { EMERALD } else { Vec3::new(0.46, 0.62, 0.74) };
        fab_btn.emit_glow(
            slate,
            normal,
            0.0142,
            Vec3::new(0.08, 0.26, 0.36),
            if fab_btn.contains(self.pointer) { FOCUS_GLOW } else { IDLE_GLOW },
            target,
        );
        close_btn.emit_glow(
            slate,
            normal,
            0.0142,
            Vec3::new(0.08, 0.20, 0.34),
            if close_btn.contains(self.pointer) { FOCUS_GLOW } else { IDLE_GLOW },
            target,
        );
        fab_btn.emit_centered_label("FABRICATE PART", fab_col, slate, target);
        close_btn.emit_centered_label("CLOSE", ICE, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.56, 0.90, 1.0))).center(
            "A/D: DIVISION   W/S: SELECT PART   ENTER: FABRICATE   ESC: CLOSE",
            0.0,
            -ry + 0.015,
            slate,
            target,
        );
    }
}

/// Expanse glass tablet panel for the stationary `AssemblyBench` Machine Shop (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct AssemblyBenchPanel {
    manifest: SatchelManifest,
    selection: ShopSelection,
    cursor: ScreenPoint,
    canvas: AspectCanvas,
}

impl AssemblyBenchPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        manifest: SatchelManifest,
        selection: ShopSelection,
        cursor: ScreenPoint,
        canvas: AspectCanvas,
    ) -> Self {
        Self { manifest, selection, cursor, canvas }
    }

    fn tablet_pointer(&self) -> (f32, f32) {
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
        self.canvas.unproject(self.cursor).transfer(|x, y| (x * half_w, y * half_h))
    }

    pub(super) fn resolve_click(&self) -> ShopClick {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        for (idx, &cat) in ShopCategory::ALL.iter().enumerate() {
            if ShopRect::tab(contour, idx).contains(pt) {
                return ShopClick::Tab(cat);
            }
        }
        for idx in 0..self.selection.category().recipes().len() {
            if ShopRect::row(contour, idx).contains(pt) {
                return ShopClick::Select(idx);
            }
        }
        if ShopRect::button(contour, false).contains(pt) {
            return ShopClick::Fabricate;
        }
        if ShopRect::button(contour, true).contains(pt) {
            return ShopClick::Close;
        }
        ShopClick::Idle
    }

    pub(super) fn emit(&self, presentation: TabletPresentation, target: &mut dyn MeshTarget) {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        let glass = BandedGlassSlab::expanse(CYAN);
        let logo = CubeLogoSlab::in_header_band(contour);
        let content = ShopContentSlab::new(contour, &self.manifest, self.selection, pt);
        let layers: [&dyn GlassSlab; 3] = [&glass, &logo, &content];
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, self.canvas, ACTION_PLANE_Z);
        let slate = LiftedTabletFrame::new(resting, presentation).frame();
        SlabLayers::new(&layers).emit(&slate, target);
    }
}
