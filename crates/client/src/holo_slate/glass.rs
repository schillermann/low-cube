use glam::Vec3;
use world::{BlockMold, MeshTarget, Quad, SatchelManifest};
use crate::attire::{LimbFrame, TabletPresentation};
use super::catalog::{BlueprintEntry, SlateCategory};
use super::cube_logo::CubeLogoSlab;
use super::handheld::{DaylightInk, HandheldGlassSlab, PresentedSlab, SlabInk, TabletInk};
use super::slab::{GlassSlab, SlabContour, SmokyWellSlab};
use super::slab_bands::{FooterBandSlab, HeaderBandSlab};

const FOCUS_PILL_GLOW: f32 = -8.38;

/// View-space 3D projection rendering the frameless Expanse glass slab, tabs, recipes, and rotating 3D item preview (`4` fields).
pub(super) struct SlateProjection<'a> {
    category: SlateCategory,
    entries: &'a [BlueprintEntry],
    cursor_and_spin: (usize, f32),
    manifest: &'a SatchelManifest,
}

impl<'a> SlateProjection<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        category: SlateCategory,
        entries: &'a [BlueprintEntry],
        cursor_and_spin: (usize, f32),
        manifest: &'a SatchelManifest,
    ) -> Self {
        Self { category, entries, cursor_and_spin, manifest }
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
        let slab = SlateContentSlab::new(
            CubeLogoSlab::in_header_band(
                FooterBandSlab::new(
                    HeaderBandSlab::new(
                        SmokyWellSlab::new(HandheldGlassSlab::expanse(accent), contour, accent),
                        contour,
                    ),
                    contour,
                ),
                contour,
            ),
            self,
            contour,
            armed_mold,
        );
        PresentedSlab::new(slab, presentation).present_for(view_frame, canvas, target);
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
        let sel = self.cursor_and_spin.0 % self.entries.len();
        let normal = contour.normal_on(slate);
        for (idx, entry) in self.entries.iter().take(8).enumerate() {
            let row_y = ry - 0.064 - (idx as f32) * 0.034;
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
            let badge = if ready { "+" } else { "-" };
            let ink_color = if focused && ready {
                Vec3::new(0.42, 0.96, 1.0)
            } else if focused {
                Vec3::new(1.0, 0.68, 0.24)
            } else if ready {
                Vec3::new(0.76, 0.92, 0.98)
            } else {
                Vec3::new(0.46, 0.58, 0.68)
            };
            let line = format!("{badge} {}", entry.product().title());
            DaylightInk::new(SlabInk::row(ink_color)).center(&line, -0.140, row_y, slate, target);
        }
    }

    fn emit_preview(&self, slate: &LimbFrame, armed_mold: BlockMold, target: &mut dyn MeshTarget) {
        if self.entries.is_empty() {
            return;
        }
        let entry = self.entries[self.cursor_and_spin.0 % self.entries.len()];
        let ready = entry.affordable_in(self.manifest);
        let preview_frame = slate.shifted(0.160, 0.036, -0.022).yawed(self.cursor_and_spin.1).scaled(1.25);
        entry.product().figure(entry.print_mold(armed_mold)).emit_showcase(&preview_frame, target);

        let mode_caption = if entry.world_printable() {
            "MULTI-TOOL HOLO PRINT"
        } else {
            "DIRECT FABRICATION"
        };
        DaylightInk::new(SlabInk::body(Vec3::new(0.46, 0.94, 1.0))).center(mode_caption, 0.156, -0.060, slate, target);
        entry.product().dossier().emit_slate_brief(0.156, -0.078, slate, target);
        let req = entry.requirement_caption(self.manifest);
        let req_ink = if ready {
            Vec3::new(0.34, 0.96, 0.64)
        } else {
            Vec3::new(1.0, 0.58, 0.22)
        };
        DaylightInk::new(SlabInk::body(req_ink)).center(&req, 0.156, -0.120, slate, target);
        let yield_text = format!("YIELD: {}X", entry.batch_yield());
        DaylightInk::new(SlabInk::meta(Vec3::new(0.84, 0.94, 1.0))).center(&yield_text, 0.156, -0.144, slate, target);
    }
}

/// `GlassSlab` decorator layering category tabs, recipe rows, and rotating 3D preview onto the Crafting glass slab (`4` private fields).
struct SlateContentSlab<'a, S> {
    origin: S,
    projection: &'a SlateProjection<'a>,
    contour: SlabContour,
    armed_mold: BlockMold,
}

impl<'a, S> SlateContentSlab<'a, S> {
    const fn new(
        origin: S,
        projection: &'a SlateProjection<'a>,
        contour: SlabContour,
        armed_mold: BlockMold,
    ) -> Self {
        Self { origin, projection, contour, armed_mold }
    }
}

impl<S: GlassSlab> GlassSlab for SlateContentSlab<'_, S> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(frame, target);
        self.projection.emit_content(frame, &self.contour, self.armed_mold, target);
    }
}
