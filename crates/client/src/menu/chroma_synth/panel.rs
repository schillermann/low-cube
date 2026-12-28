use glam::Vec3;
use world::{MeshTarget, Quad, SatchelManifest};
use crate::attire::{
    LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation,
};
use crate::holo_slate::{
    BandedGlassSlab, CubeLogoSlab, DaylightInk, GlassSlab, SlabContour, SlabInk, SlabLayers,
    TabletInk,
};
use crate::menu::widget::{AspectCanvas, ScreenPoint};
use super::catalog::{ChromaRecipe, VialSelection};
use super::livery::{DockedLiveryBay, HullLivery};

const ACTION_PLANE_Z: f32 = 0.0142;
const FOCUS_GLOW: f32 = -8.36;
const IDLE_GLOW: f32 = -8.48;
const WELL_GLOW: f32 = -8.54;
const SWATCH_GLOW: f32 = -8.32;
const ORANGE: Vec3 = Vec3::new(0.96, 0.50, 0.16);
const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);

#[derive(Clone, Copy)]
pub(super) enum ChromaClick {
    Idle,
    Select(usize),
    SelectLivery(HullLivery),
    SprayHull,
    Synthesize,
    Close,
}

#[derive(Clone, Copy)]
struct ChromaRect {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

impl ChromaRect {
    const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    fn row(contour: SlabContour, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y1 = ry - 0.055 - (idx as f32) * 0.050;
        Self::new(-rx + 0.022, y1 - 0.043, 0.032, y1)
    }

    fn button(contour: SlabContour, close: bool) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y0 = -ry + 0.040;
        if close {
            Self::new(rx - 0.125, y0, rx - 0.022, y0 + 0.030)
        } else {
            Self::new(-rx + 0.022, y0, 0.032, y0 + 0.030)
        }
    }

    fn livery_chip(contour: SlabContour, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let span = (rx - 0.022 - 0.048) / 4.0;
        let x0 = 0.048 + (idx as f32) * span;
        Self::new(x0, -ry + 0.072, x0 + span - 0.004, -ry + 0.096)
    }

    fn spray_button(contour: SlabContour) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        Self::new(0.048, -ry + 0.040, rx - 0.132, -ry + 0.070)
    }

    fn contains(self, pt: (f32, f32)) -> bool {
        pt.0 >= self.x0 && pt.0 <= self.x1 && pt.1 >= self.y0 && pt.1 <= self.y1
    }

    fn center(self) -> (f32, f32) {
        ((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }

    fn swatch_strip(self) -> Self {
        Self::new(self.x0 + 0.005, self.y0 + 0.005, self.x0 + 0.016, self.y1 - 0.005)
    }

    fn emit_glow(self, slate: &LimbFrame, normal: Vec3, z: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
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

    fn emit_row_labels(
        self,
        recipe: ChromaRecipe,
        manifest: &SatchelManifest,
        focused: bool,
        slate: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let ready = recipe.affordable_in(manifest);
        DaylightInk::new(SlabInk::row(if focused { ORANGE } else { ICE }))
            .left(recipe.label(), self.x0 + 0.023, self.y1 - 0.013, slate, target);
        let badge = if ready { "READY" } else { "NEED MATS" };
        DaylightInk::new(SlabInk::meta(if ready { EMERALD } else { Vec3::new(0.56, 0.72, 0.84) }))
            .right(badge, self.x1 - 0.008, self.y1 - 0.013, slate, target);
        DaylightInk::new(SlabInk::meta(CYAN))
            .left(&recipe.cost_caption(manifest), self.x0 + 0.023, self.y0 + 0.012, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.68, 0.82, 0.94)))
            .right(&recipe.stock_caption(manifest), self.x1 - 0.008, self.y0 + 0.012, slate, target);
    }

    fn emit_centered_label(self, caption: &str, col: Vec3, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (cx, cy) = self.center();
        DaylightInk::new(SlabInk::body(col)).center(caption, cx, cy, slate, target);
    }
}

struct ChromaContentSlab<'a> {
    contour: SlabContour,
    manifest: &'a SatchelManifest,
    selection: (VialSelection, DockedLiveryBay),
    pointer: (f32, f32),
}

impl<'a> ChromaContentSlab<'a> {
    const fn new(
        contour: SlabContour,
        manifest: &'a SatchelManifest,
        selection: (VialSelection, DockedLiveryBay),
        pointer: (f32, f32),
    ) -> Self {
        Self { contour, manifest, selection, pointer }
    }
}

impl GlassSlab for ChromaContentSlab<'_> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(slate);
        let (vial, bay) = self.selection;
        DaylightInk::new(SlabInk::heading(ICE))
            .center("HULL COAT UNIT // CS-05  -  CERAMIC-POLYMER", -0.024, ry - 0.022, slate, target);

        for (idx, &recipe) in ChromaRecipe::CATALOG.iter().enumerate() {
            let rect = ChromaRect::row(self.contour, idx);
            let focused = vial.matches(idx) || rect.contains(self.pointer);
            let bg = if focused { Vec3::new(0.18, 0.42, 0.68) } else { Vec3::new(0.05, 0.14, 0.24) };
            rect.emit_glow(slate, normal, 0.0138, bg, if focused { FOCUS_GLOW } else { IDLE_GLOW }, target);
            rect.swatch_strip()
                .emit_glow(slate, normal, 0.0145, recipe.swatch_rgb(), SWATCH_GLOW, target);
            rect.emit_row_labels(recipe, self.manifest, focused, slate, target);
        }

        // Right preview well with rotating 3D pigment canister and live coat tone swatch
        let selected = vial.recipe();
        let preview_well = ChromaRect::new(0.048, -ry + 0.102, rx - 0.022, ry - 0.055);
        preview_well.emit_glow(slate, normal, 0.0144, Vec3::new(0.02, 0.06, 0.11), WELL_GLOW, target);
        let (pcx, pcy) = preview_well.center();
        let stage = slate.shifted(pcx, pcy + 0.032, -0.028).yawed(vial.spin()).scaled(1.62);
        selected.emit_showcase(&stage, target);
        ChromaRect::new(0.064, -ry + 0.146, rx - 0.038, -ry + 0.164)
            .emit_glow(slate, normal, 0.0147, selected.swatch_rgb(), SWATCH_GLOW, target);
        let batch = format!("COAT CARTRIDGE  //  +32 ML {}", selected.label());
        DaylightInk::new(SlabInk::meta(CYAN)).center(&batch, pcx, -ry + 0.130, slate, target);
        selected.emit_brief(pcx, -ry + 0.116, slate, target);

        if let DockedLiveryBay::Linked { paintable_parts, selected: livery, .. } = bay {
            for (idx, &preset) in HullLivery::ALL.iter().enumerate() {
                let chip = ChromaRect::livery_chip(self.contour, idx);
                let active = preset == livery;
                let bg = if active { Vec3::new(0.20, 0.44, 0.66) } else { Vec3::new(0.05, 0.14, 0.24) };
                chip.emit_glow(slate, normal, 0.0142, bg, if active { FOCUS_GLOW } else { IDLE_GLOW }, target);
                chip.emit_centered_label(preset.label().split(' ').next().unwrap_or("COAT"), if active { ORANGE } else { ICE }, slate, target);
            }
            let spray_btn = ChromaRect::spray_button(self.contour);
            let ready = livery.affordable_in(paintable_parts, self.manifest);
            let ml = livery.ml_required(paintable_parts);
            let cap = format!("SPRAY {ml}ML [L]");
            spray_btn.emit_glow(slate, normal, 0.0142, Vec3::new(0.08, 0.26, 0.36), if spray_btn.contains(self.pointer) { FOCUS_GLOW } else { IDLE_GLOW }, target);
            spray_btn.emit_centered_label(&cap, if ready { EMERALD } else { Vec3::new(0.46, 0.62, 0.74) }, slate, target);
        }

        let craft_btn = ChromaRect::button(self.contour, false);
        let close_btn = ChromaRect::button(self.contour, true);
        let craft_col = if selected.affordable_in(self.manifest) { EMERALD } else { Vec3::new(0.46, 0.62, 0.74) };
        craft_btn.emit_glow(slate, normal, 0.0142, Vec3::new(0.08, 0.26, 0.36), if craft_btn.contains(self.pointer) { FOCUS_GLOW } else { IDLE_GLOW }, target);
        close_btn.emit_glow(slate, normal, 0.0142, Vec3::new(0.08, 0.20, 0.34), if close_btn.contains(self.pointer) { FOCUS_GLOW } else { IDLE_GLOW }, target);
        craft_btn.emit_centered_label("SYNTHESIZE +32 ML", craft_col, slate, target);
        close_btn.emit_centered_label("CLOSE", ICE, slate, target);
        let footer = if bay.linked() {
            "W/S: CARTRIDGE  ENTER: +32ML  A/D: SHIP LIVERY  L: SPRAY HULL  ESC: CLOSE"
        } else {
            "W/S: SELECT COAT   ENTER: SYNTHESIZE +32 ML   MOUNT COAT NOZZLE [N]   ESC: CLOSE"
        };
        DaylightInk::new(SlabInk::meta(Vec3::new(0.56, 0.90, 1.0))).center(footer, 0.0, -ry + 0.017, slate, target);
    }
}

/// Expanse handheld crystal glass tablet for the placed `ChromaSynth` pigment bench (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ChromaSynthPanel {
    manifest: SatchelManifest,
    selection: (VialSelection, DockedLiveryBay),
    cursor: ScreenPoint,
    canvas: AspectCanvas,
}

impl ChromaSynthPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        manifest: SatchelManifest,
        selection: (VialSelection, DockedLiveryBay),
        cursor: ScreenPoint,
        canvas: AspectCanvas,
    ) -> Self {
        Self { manifest, selection, cursor, canvas }
    }

    fn tablet_pointer(&self) -> (f32, f32) {
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
        self.canvas.unproject(self.cursor).transfer(|x, y| (x * half_w, y * half_h))
    }

    pub(super) fn resolve_click(&self) -> ChromaClick {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        for idx in 0..ChromaRecipe::CATALOG.len() {
            if ChromaRect::row(contour, idx).contains(pt) {
                return ChromaClick::Select(idx);
            }
        }
        if self.selection.1.linked() {
            for (idx, &livery) in HullLivery::ALL.iter().enumerate() {
                if ChromaRect::livery_chip(contour, idx).contains(pt) {
                    return ChromaClick::SelectLivery(livery);
                }
            }
            if ChromaRect::spray_button(contour).contains(pt) {
                return ChromaClick::SprayHull;
            }
        }
        if ChromaRect::button(contour, false).contains(pt) {
            return ChromaClick::Synthesize;
        }
        if ChromaRect::button(contour, true).contains(pt) {
            return ChromaClick::Close;
        }
        ChromaClick::Idle
    }

    pub(super) fn emit(&self, presentation: TabletPresentation, target: &mut dyn MeshTarget) {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        let glass = BandedGlassSlab::expanse(CYAN);
        let logo = CubeLogoSlab::in_header_band(contour);
        let content = ChromaContentSlab::new(contour, &self.manifest, self.selection, pt);
        let layers: [&dyn GlassSlab; 3] = [&glass, &logo, &content];
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, self.canvas, ACTION_PLANE_Z);
        let slate = LiftedTabletFrame::new(resting, presentation).frame();
        SlabLayers::new(&layers).emit(&slate, target);
    }
}
