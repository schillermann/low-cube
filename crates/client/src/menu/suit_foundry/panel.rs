use glam::Vec3;
use world::{BlockMold, MeshTarget, Quad, SatchelManifest};
use crate::attire::{
    LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation,
};
use crate::holo_slate::{
    BandedGlassSlab, CubeLogoSlab, DaylightInk, GlassSlab, SlabContour, SlabInk, SlabLayers,
    TabletInk,
};
use crate::menu::widget::{AspectCanvas, ScreenPoint};
use super::catalog::FoundryRecipe;

const ACTION_PLANE_Z: f32 = 0.0142;
const FOCUS_GLOW: f32 = -8.36;
const BASE_GLOW: f32 = -8.48;
const WELL_GLOW: f32 = -8.54;
const ORANGE: Vec3 = Vec3::new(0.96, 0.50, 0.16);
const CYAN: Vec3 = Vec3::new(0.24, 0.88, 1.00);
const ICE: Vec3 = Vec3::new(0.92, 0.98, 1.00);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.62);

#[derive(Clone, Copy)]
pub(super) enum FoundryClick {
    Idle,
    Select(usize),
    Craft,
    Close,
}

#[derive(Clone, Copy)]
struct FoundryRect {
    bounds: (f32, f32, f32, f32),
}

impl FoundryRect {
    const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { bounds: (x0, y0, x1, y1) }
    }

    fn row(contour: SlabContour, idx: usize) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y1 = ry - 0.062 - (idx as f32) * 0.064;
        Self::new(-rx + 0.022, y1 - 0.054, 0.028, y1)
    }

    fn button(contour: SlabContour, close: bool) -> Self {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        let y0 = -ry + 0.040;
        if close {
            Self::new(rx - 0.125, y0, rx - 0.022, y0 + 0.030)
        } else {
            Self::new(-rx + 0.022, y0, 0.028, y0 + 0.030)
        }
    }

    fn contains(self, pt: (f32, f32)) -> bool {
        let (x0, y0, x1, y1) = self.bounds;
        pt.0 >= x0 && pt.0 <= x1 && pt.1 >= y0 && pt.1 <= y1
    }

    fn center(self) -> (f32, f32) {
        let (x0, y0, x1, y1) = self.bounds;
        ((x0 + x1) * 0.5, (y0 + y1) * 0.5)
    }

    fn emit_glow(self, slate: &LimbFrame, normal: Vec3, z: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.bounds;
        target.push_quad(Quad::glowing(
            slate.point(x0, y0, z),
            slate.point(x1, y0, z),
            slate.point(x1, y1, z),
            slate.point(x0, y1, z),
            normal,
            col,
            glow,
        ));
    }
}

struct FoundryContentSlab<'a> {
    contour: SlabContour,
    manifest: &'a SatchelManifest,
    cursor_spin: (usize, f32),
    pointer: (f32, f32),
}

impl<'a> FoundryContentSlab<'a> {
    const fn new(
        contour: SlabContour,
        manifest: &'a SatchelManifest,
        cursor_spin: (usize, f32),
        pointer: (f32, f32),
    ) -> Self {
        Self { contour, manifest, cursor_spin, pointer }
    }
}

impl GlassSlab for FoundryContentSlab<'_> {
    fn emit(&self, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = self.contour.measure(|rx, ry| (rx, ry));
        let normal = self.contour.normal_on(slate);
        let (cursor, spin) = self.cursor_spin;
        DaylightInk::new(SlabInk::heading(ICE))
            .center("EVA SUIT FOUNDRY  //  EQUIPMENT FABRICATION", -0.024, ry - 0.022, slate, target);

        for (idx, &recipe) in FoundryRecipe::CATALOG.iter().enumerate() {
            let rect = FoundryRect::row(self.contour, idx);
            let focused = idx == cursor || rect.contains(self.pointer);
            let ready = recipe.affordable_in(self.manifest);
            let bg = if focused { Vec3::new(0.18, 0.42, 0.68) } else { Vec3::new(0.05, 0.14, 0.24) };
            rect.emit_glow(slate, normal, 0.0138, bg, if focused { FOCUS_GLOW } else { BASE_GLOW }, target);
            let (x0, y0, x1, y1) = rect.bounds;
            DaylightInk::new(SlabInk::row(if focused { ORANGE } else { ICE }))
                .left(recipe.product().title(), x0 + 0.010, y1 - 0.015, slate, target);
            let badge = if ready { "READY" } else { "NEED ORE" };
            DaylightInk::new(SlabInk::meta(if ready { EMERALD } else { Vec3::new(0.56, 0.72, 0.84) }))
                .right(badge, x1 - 0.010, y1 - 0.015, slate, target);
            DaylightInk::new(SlabInk::meta(CYAN))
                .left(&recipe.cost_caption(self.manifest), x0 + 0.010, y0 + 0.015, slate, target);
            DaylightInk::new(SlabInk::meta(Vec3::new(0.68, 0.82, 0.94)))
                .right(recipe.slot_tag(), x1 - 0.010, y0 + 0.015, slate, target);
        }

        // Right preview well with rotating 3D miniature of selected EVA gear
        let selected = FoundryRecipe::CATALOG[cursor % FoundryRecipe::CATALOG.len()];
        let preview_well = FoundryRect::new(0.044, -ry + 0.082, rx - 0.022, ry - 0.062);
        preview_well.emit_glow(slate, normal, 0.0144, Vec3::new(0.02, 0.06, 0.11), WELL_GLOW, target);
        let (pcx, pcy) = preview_well.center();
        let stage = slate.shifted(pcx, pcy + 0.024, -0.028).yawed(spin).scaled(1.65);
        selected.product().figure(BlockMold::cube()).emit_showcase(&stage, target);
        selected.product().dossier().emit_slate_brief(pcx, -ry + 0.116, slate, target);

        let craft_btn = FoundryRect::button(self.contour, false);
        let close_btn = FoundryRect::button(self.contour, true);
        let ready = selected.affordable_in(self.manifest);
        let craft_col = if ready { EMERALD } else { Vec3::new(0.46, 0.62, 0.74) };
        craft_btn.emit_glow(slate, normal, 0.0142, Vec3::new(0.08, 0.26, 0.36), if craft_btn.contains(self.pointer) { FOCUS_GLOW } else { BASE_GLOW }, target);
        close_btn.emit_glow(slate, normal, 0.0142, Vec3::new(0.08, 0.20, 0.34), if close_btn.contains(self.pointer) { FOCUS_GLOW } else { BASE_GLOW }, target);
        let (cx, cy) = craft_btn.center();
        DaylightInk::new(SlabInk::body(craft_col)).center("FABRICATE TO INVENTORY", cx, cy, slate, target);
        let (kx, ky) = close_btn.center();
        DaylightInk::new(SlabInk::body(ICE)).center("CLOSE", kx, ky, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.56, 0.90, 1.0))).center(
            "W/S: SELECT   ENTER: FABRICATE   EQUIP IN INVENTORY [TAB -> EVA SUIT]   ESC: CLOSE",
            0.0,
            -ry + 0.017,
            slate,
            target,
        );
    }
}

/// Expanse handheld crystal glass tablet for the placed `SuitFoundry` machine (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SuitFoundryPanel {
    manifest: SatchelManifest,
    cursor_spin: (usize, f32),
    cursor: ScreenPoint,
    canvas: AspectCanvas,
}

impl SuitFoundryPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        manifest: SatchelManifest,
        cursor_spin: (usize, f32),
        cursor: ScreenPoint,
        canvas: AspectCanvas,
    ) -> Self {
        Self { manifest, cursor_spin, cursor, canvas }
    }

    fn tablet_pointer(&self) -> (f32, f32) {
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
        self.canvas.unproject(self.cursor).transfer(|x, y| (x * half_w, y * half_h))
    }

    pub(super) fn resolve_click(&self) -> FoundryClick {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        for idx in 0..FoundryRecipe::CATALOG.len() {
            if FoundryRect::row(contour, idx).contains(pt) {
                return FoundryClick::Select(idx);
            }
        }
        if FoundryRect::button(contour, false).contains(pt) {
            return FoundryClick::Craft;
        }
        if FoundryRect::button(contour, true).contains(pt) {
            return FoundryClick::Close;
        }
        FoundryClick::Idle
    }

    pub(super) fn emit(&self, presentation: TabletPresentation, target: &mut dyn MeshTarget) {
        let contour = SlabContour::handheld();
        let pt = self.tablet_pointer();
        let glass = BandedGlassSlab::expanse(ORANGE);
        let logo = CubeLogoSlab::in_header_band(contour);
        let content = FoundryContentSlab::new(contour, &self.manifest, self.cursor_spin, pt);
        let layers: [&dyn GlassSlab; 3] = [&glass, &logo, &content];
        let view_frame = LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let resting = ReadingTabletFrame::centered_for(view_frame, self.canvas, ACTION_PLANE_Z);
        let slate = LiftedTabletFrame::new(resting, presentation).frame();
        SlabLayers::new(&layers).emit(&slate, target);
    }
}
