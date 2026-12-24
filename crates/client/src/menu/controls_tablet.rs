use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LimbFrame, TabletPresentation};
use crate::controls::{ActionBindings, ControlAction};
use crate::holo_slate::{
    CubeLogoSlab, DaylightInk, GlassSlab, HandheldGlassSlab, PresentedSlab, SlabContour, SlabInk,
    SlabLayers, TabletInk,
};
use super::controls_slab::{
    ConsoleViewportSlab, DeckConsoleSlab, SlabPane, StatusHeaderSlab,
};
use super::controls_slate::SlateContext;

const KEY_PILL_GLOW: f32 = -8.44;

/// View-space 3D projection rendering the Expanse glass Controls tablet lifted into the player's hand (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct ControlsTablet<'a> {
    bindings: &'a ActionBindings,
    context: SlateContext,
    presentation: TabletPresentation,
}

impl<'a> ControlsTablet<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        bindings: &'a ActionBindings,
        context: SlateContext,
        presentation: TabletPresentation,
    ) -> Self {
        Self { bindings, context, presentation }
    }

    #[cfg(test)]
    pub fn emit(self, view_frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.emit_for_canvas(
            view_frame,
            super::widget::AspectCanvas::new(super::widget::AspectCanvas::REFERENCE_ASPECT),
            target,
        );
    }

    pub fn emit_for_canvas(self, view_frame: &LimbFrame, canvas: super::widget::AspectCanvas, target: &mut dyn MeshTarget) {
        let contour = SlabContour::handheld();
        let accent = Vec3::new(0.28, 0.88, 1.0);
        let rows = self.context.shortcut_rows(self.bindings);
        let split_columns = rows.len() > 5;
        let glass = HandheldGlassSlab::expanse(accent);
        let header = StatusHeaderSlab::new(contour, accent);
        let logo = CubeLogoSlab::top_right(contour);
        let viewport = ConsoleViewportSlab::new(contour, accent, split_columns);
        let deck = DeckConsoleSlab::new(contour, accent);
        let chrome = ControlsChromeSlab::new(self, contour, rows);
        let legend = HudLegendSlab::new(self.context);
        let layers: [&dyn GlassSlab; 7] = [&glass, &header, &logo, &viewport, &deck, &chrome, &legend];
        let slab = SlabLayers::new(&layers);
        PresentedSlab::new(&slab, self.presentation).present_for(view_frame, canvas, target);
    }

    fn emit_rows(
        self,
        slate: &LimbFrame,
        normal: Vec3,
        rows: &[(&str, String)],
        split_columns: bool,
        target: &mut dyn MeshTarget,
    ) {
        let label_ink = DaylightInk::new(SlabInk::row(Vec3::new(1.0, 0.62, 0.22)));
        let key_ink = DaylightInk::new(SlabInk::row(Vec3::new(0.32, 0.96, 1.0)));
        let pill_color = Vec3::new(0.08, 0.24, 0.40);

        let rows_per_col = rows.len().div_ceil(2).max(5);
        let row_step = if rows_per_col <= 5 { 0.032 } else { 0.128 / ((rows_per_col - 1) as f32) };
        let pill_half = if rows_per_col <= 5 { 0.011 } else { 0.0095 };
        for (idx, (label, keys)) in rows.iter().enumerate() {
            let (left_x, right_x, pill_x0, row_y) = if split_columns {
                let col = idx / rows_per_col;
                let row = idx % rows_per_col;
                let (lx, rx, px0) = if col == 0 {
                    (-0.278, -0.044, -0.146)
                } else {
                    (-0.018, 0.216, 0.114)
                };
                let top_y = if rows_per_col <= 5 { 0.096 } else { 0.098 };
                (lx, rx, px0, top_y - (row as f32) * row_step)
            } else {
                (-0.220, 0.158, 0.012, 0.086 - (idx as f32) * 0.036)
            };

            SlabPane::new(
                (pill_x0, row_y - pill_half, right_x + 0.004, row_y + pill_half),
                0.0151,
                pill_color,
                KEY_PILL_GLOW,
            )
            .emit(slate, normal, target);

            label_ink.left(label, left_x, row_y, slate, target);
            key_ink.right(keys, right_x, row_y, slate, target);
        }
    }

    fn emit_chrome_ink(self, slate: &LimbFrame, row_count: usize, target: &mut dyn MeshTarget) {
        let pill_title = format!("{row_count} ACTIVE SHORTCUTS");
        DaylightInk::new(SlabInk::heading(Vec3::new(0.92, 0.98, 1.0))).center(&pill_title, -0.014, 0.168, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.54, 0.78, 0.92))).left(self.context.subtitle_banner(), -0.278, 0.125, slate, target);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.95, 0.99, 1.0))).center("QUICK", -0.258, -0.120, slate, target);
        let summary = self.context.quick_summary(self.bindings);
        DaylightInk::new(SlabInk::body(Vec3::new(0.88, 0.96, 1.0))).center(&summary, -0.060, -0.120, slate, target);
        let help_key = self.bindings.label_for(ControlAction::ControlsLegend);
        let stow_hint = format!("[{help_key}] / [ESC]  STOW TABLET");
        DaylightInk::new(SlabInk::body(Vec3::new(0.56, 0.90, 1.0))).left(&stow_hint, -0.278, -0.163, slate, target);
        DaylightInk::new(SlabInk::row(Vec3::new(0.95, 0.99, 1.0))).center(help_key, 0.0735, -0.163, slate, target);
        DaylightInk::new(SlabInk::row(Vec3::new(0.76, 0.96, 1.0))).center(self.context.telemetry_tag(), 0.192, -0.120, slate, target);
    }
}

/// `GlassSlab` layer painting the context-specific lower viewport legend or title band (`1` private field).
struct HudLegendSlab {
    context: SlateContext,
}

impl HudLegendSlab {
    const fn new(context: SlateContext) -> Self {
        Self { context }
    }
}

impl GlassSlab for HudLegendSlab {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.context.emit_viewport_footer(frame, target);
    }
}

/// `GlassSlab` layer painting live keybinding rows and chrome typography onto the Controls glass slab (`3` private fields).
struct ControlsChromeSlab<'a> {
    tablet: ControlsTablet<'a>,
    contour: SlabContour,
    rows: Vec<(&'static str, String)>,
}

impl<'a> ControlsChromeSlab<'a> {
    const fn new(
        tablet: ControlsTablet<'a>,
        contour: SlabContour,
        rows: Vec<(&'static str, String)>,
    ) -> Self {
        Self { tablet, contour, rows }
    }
}

impl GlassSlab for ControlsChromeSlab<'_> {
    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let normal = self.contour.normal_on(frame);
        self.tablet.emit_rows(frame, normal, &self.rows, self.rows.len() > 5, target);
        self.tablet.emit_chrome_ink(frame, self.rows.len(), target);
    }
}
