use glam::Vec3;
use world::{BlockMold, MeshTarget, Quad, SatchelManifest};
use crate::attire::{LimbFrame, TabletPresentation};
use super::catalog::{BlueprintEntry, SlateCategory};
use super::cube_logo::CubeLogoSlab;
use super::handheld::{BandedGlassSlab, DaylightInk, PresentedSlab, SlabInk, SlabLayers, TabletInk};
use super::slab::{GlassSlab, SlabContour};

const FOCUS_PILL_GLOW: f32 = -8.38;

/// Immutable focus cursor and showcase turntable angle for the Glass Slate (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SlateFocus {
    cursor: usize,
    spin: f32,
}

impl SlateFocus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(cursor: usize, spin: f32) -> Self {
        Self { cursor, spin }
    }

    const fn selected(self, len: usize) -> usize {
        self.cursor % len
    }

    const fn scroll_offset(self, len: usize) -> usize {
        self.selected(len).saturating_sub(7)
    }

    fn showcase_frame(self, slate: &LimbFrame) -> LimbFrame {
        slate.shifted(0.160, 0.036, -0.022).yawed(self.spin).scaled(1.25)
    }
}

/// View-space 3D projection rendering the frameless Expanse glass slab, tabs, recipes, and rotating 3D item preview (`4` fields).
pub(super) struct SlateProjection<'a> {
    category: SlateCategory,
    entries: &'a [BlueprintEntry],
    focus: SlateFocus,
    manifest: &'a SatchelManifest,
}

impl<'a> SlateProjection<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        category: SlateCategory,
        entries: &'a [BlueprintEntry],
        focus: SlateFocus,
        manifest: &'a SatchelManifest,
    ) -> Self {
        Self { category, entries, focus, manifest }
    }

    pub(super) fn emit_for_canvas(
        &self,
        view_frame: &LimbFrame,
        canvas: crate::menu::AspectCanvas,
        presentation: TabletPresentation,
        armed_mold: BlockMold,
        target: &mut dyn MeshTarget,
    ) {
        let contour = SlabContour::handheld();
        let accent = self.category.accent_tint();
        let glass = BandedGlassSlab::expanse(accent);
        let logo = CubeLogoSlab::in_header_band(contour);
        let content = SlateContentSlab::new(self, contour, armed_mold);
        let layers: [&dyn GlassSlab; 3] = [&glass, &logo, &content];
        let slab = SlabLayers::new(&layers);
        PresentedSlab::new(&slab, presentation).present_for(view_frame, canvas, target);
    }

    fn emit_content(
        &self,
        slate: &LimbFrame,
        contour: &SlabContour,
        armed_mold: BlockMold,
        target: &mut dyn MeshTarget,
    ) {
        let (rx, ry) = contour.measure(|rx, ry| (rx, ry));
        self.emit_tabs(slate, contour, rx, ry, target);
        self.emit_rows(slate, contour, rx, ry, target);
        self.emit_preview(slate, armed_mold, target);
        DaylightInk::new(SlabInk::body(Vec3::new(0.42, 0.90, 1.0))).center(
            "A/D: CATEGORY   W/S: SELECT   ENTER: CONFIRM   C/ESC: STOW",
            -0.012,
            -ry + 0.018,
            slate,
            target,
        );
    }

    fn emit_tabs(&self, slate: &LimbFrame, contour: &SlabContour, rx: f32, ry: f32, target: &mut dyn MeshTarget) {
        let tabs = SlateCategory::all();
        let step = (rx * 1.66) / (tabs.len() as f32);
        let start_x = -rx * 0.92 + step * 0.5;
        let tab_y = ry - 0.022;
        let normal = contour.normal_on(slate);
        for (idx, tab) in tabs.iter().enumerate() {
            let cx = start_x + (idx as f32) * step;
            let active = *tab == self.category;
            let ink_color = if active {
                Vec3::new(0.46, 0.96, 1.0)
            } else {
                Vec3::new(0.48, 0.72, 0.86)
            };
            DaylightInk::new(SlabInk::heading(ink_color)).center(tab.tab_label(), cx, tab_y, slate, target);
            if active {
                target.push_quad(Quad::glowing(
                    slate.point(cx - step * 0.42, ry - 0.039, 0.0144),
                    slate.point(cx + step * 0.42, ry - 0.039, 0.0144),
                    slate.point(cx + step * 0.42, ry - 0.036, 0.0144),
                    slate.point(cx - step * 0.42, ry - 0.036, 0.0144),
                    normal,
                    tab.accent_tint(),
                    1.0,
                ));
            }
        }
    }

    fn emit_rows(&self, slate: &LimbFrame, contour: &SlabContour, rx: f32, ry: f32, target: &mut dyn MeshTarget) {
        if self.entries.is_empty() {
            return;
        }
        let sel = self.focus.selected(self.entries.len());
        let scroll = self.focus.scroll_offset(self.entries.len());
        let normal = contour.normal_on(slate);
        for (slot, (idx, entry)) in self.entries.iter().enumerate().skip(scroll).take(8).enumerate() {
            let row_y = ry - 0.064 - (slot as f32) * 0.034;
            let ready = entry.affordable_in(self.manifest);
            let focused = idx == sel;
            if focused {
                target.push_quad(Quad::glowing(
                    slate.point(-rx + 0.018, row_y - 0.013, 0.0150),
                    slate.point(0.018, row_y - 0.013, 0.0150),
                    slate.point(0.018, row_y + 0.013, 0.0150),
                    slate.point(-rx + 0.018, row_y + 0.013, 0.0150),
                    normal,
                    Vec3::new(0.14, 0.54, 0.78),
                    FOCUS_PILL_GLOW,
                ));
            }
            let ink_color = if focused && ready {
                Vec3::new(0.42, 0.96, 1.0)
            } else if focused {
                Vec3::new(1.0, 0.68, 0.24)
            } else if ready {
                Vec3::new(0.76, 0.92, 0.98)
            } else {
                Vec3::new(0.46, 0.58, 0.68)
            };
            let line = entry.row_caption(self.manifest);
            DaylightInk::new(SlabInk::row(ink_color)).center(&line, -0.140, row_y, slate, target);
        }
    }

    fn emit_preview(&self, slate: &LimbFrame, armed_mold: BlockMold, target: &mut dyn MeshTarget) {
        if self.entries.is_empty() {
            return;
        }
        let entry = self.entries[self.focus.selected(self.entries.len())];
        let ready = entry.affordable_in(self.manifest);
        let preview_frame = self.focus.showcase_frame(slate);
        entry.emit_showcase(&preview_frame, armed_mold, target);
        entry.emit_mode_badge(0.156, -0.060, slate, target);
        entry.emit_brief(0.156, -0.078, slate, target);
        let req = entry.requirement_caption(self.manifest);
        let req_ink = if ready {
            Vec3::new(0.34, 0.96, 0.64)
        } else {
            Vec3::new(1.0, 0.58, 0.22)
        };
        DaylightInk::new(SlabInk::body(req_ink)).center(&req, 0.156, -0.120, slate, target);
        let yield_text = entry.yield_caption();
        DaylightInk::new(SlabInk::meta(Vec3::new(0.84, 0.94, 1.0))).center(&yield_text, 0.156, -0.144, slate, target);
    }
}

/// `GlassSlab` layer emitting category tabs, recipe rows, and rotating 3D preview onto the Crafting tablet (`3` private fields).
struct SlateContentSlab<'a> {
    projection: &'a SlateProjection<'a>,
    contour: SlabContour,
    armed_mold: BlockMold,
}

impl<'a> SlateContentSlab<'a> {
    const fn new(
        projection: &'a SlateProjection<'a>,
        contour: SlabContour,
        armed_mold: BlockMold,
    ) -> Self {
        Self { projection, contour, armed_mold }
    }
}

impl GlassSlab for SlateContentSlab<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.projection.emit_content(frame, &self.contour, self.armed_mold, target);
    }
}
