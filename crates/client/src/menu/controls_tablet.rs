use glam::Vec3;
use world::MeshTarget;
use crate::attire::{LiftedTabletFrame, LimbFrame, ReadingTabletFrame, TabletFrame, TabletPresentation};
use crate::controls::{ActionBindings, ControlAction};
use crate::holo_slate::{
    BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour, SteadyInkTarget,
    SteadyPaneTarget, SteadyRadianceTarget,
};
use super::controls_slab::{
    ConsoleViewportSlab, DeckConsoleSlab, EmblemSlab, SlabPane, StatusHeaderSlab,
};
use super::controls_slate::SlateContext;
use super::glyph::{HaloInkTarget, PixelStamp};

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

    pub fn emit(self, view_frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut glass = SteadyInkTarget::new(SteadyPaneTarget::new(
            SteadyRadianceTarget::new(target),
        ));
        let target: &mut dyn MeshTarget = &mut glass;
        let slate = LiftedTabletFrame::new(
            ReadingTabletFrame::new(*view_frame, Vec3::new(0.0, 0.005, 0.44)),
            self.presentation,
        )
        .frame();

        let contour = SlabContour::expanse(0.310, 0.195);
        let accent = Vec3::new(0.28, 0.88, 1.0);
        let rows = self.context.shortcut_rows(self.bindings);
        let split_columns = rows.len() > 5;

        DeckConsoleSlab::new(
            ConsoleViewportSlab::new(
                EmblemSlab::new(
                    StatusHeaderSlab::new(
                        EdgeDiodeSlab::new(
                            BeveledEdgeSlab::new(
                                CrystalPlate::expanse(contour),
                                contour,
                                Vec3::new(0.82, 0.95, 1.0),
                            ),
                            contour,
                            accent,
                        ),
                        contour,
                        accent,
                    ),
                    contour,
                    (0.262, 0.146),
                    accent,
                ),
                contour,
                accent,
                split_columns,
            ),
            contour,
            accent,
        )
        .emit(&slate, target);

        let normal = contour.normal_on(&slate);
        self.emit_rows(&slate, normal, &rows, split_columns, target);
        self.emit_chrome_ink(&slate, rows.len(), target);
    }

    fn emit_rows(
        self,
        slate: &LimbFrame,
        normal: Vec3,
        rows: &[(&str, String)],
        split_columns: bool,
        target: &mut dyn MeshTarget,
    ) {
        let label_stamp = PixelStamp::new(0.00175, 0.00175, Vec3::new(1.0, 0.62, 0.22));
        let key_stamp = PixelStamp::new(0.00175, 0.00175, Vec3::new(0.32, 0.96, 1.0));
        let pill_color = Vec3::new(0.08, 0.24, 0.40);

        for (idx, (label, keys)) in rows.iter().enumerate() {
            let (left_x, right_x, pill_x0, row_y) = if split_columns {
                let col = idx / 5;
                let row = idx % 5;
                let (lx, rx, px0) = if col == 0 {
                    (-0.278, -0.044, -0.146)
                } else {
                    (-0.018, 0.216, 0.114)
                };
                (lx, rx, px0, 0.096 - (row as f32) * 0.032)
            } else {
                (-0.220, 0.158, 0.012, 0.086 - (idx as f32) * 0.036)
            };

            SlabPane::new((pill_x0, row_y - 0.011, right_x + 0.004, row_y + 0.011), 0.0151, pill_color, KEY_PILL_GLOW)
                .emit(slate, normal, target);

            let mut ink = HaloInkTarget::daylight(target);
            label_stamp.emit_left_on_frame(label, left_x, row_y, 0.014, slate, &mut ink);
            key_stamp.emit_right_on_frame(keys, right_x, row_y, 0.014, slate, &mut ink);
        }
    }

    fn emit_chrome_ink(self, slate: &LimbFrame, row_count: usize, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        let pill_title = format!("{row_count} ACTIVE SHORTCUTS");
        PixelStamp::new(0.0019, 0.0019, Vec3::new(0.92, 0.98, 1.0))
            .emit_on_frame(&pill_title, -0.014, 0.168, 0.014, slate, &mut ink);

        PixelStamp::new(0.00145, 0.00145, Vec3::new(0.54, 0.78, 0.92))
            .emit_left_on_frame("EVA HAND TERMINAL // LIVE KEYBINDINGS", -0.278, 0.125, 0.014, slate, &mut ink);

        PixelStamp::new(0.00245, 0.00245, Vec3::new(0.24, 0.94, 1.0))
            .emit_on_frame(self.context.banner_title(), -0.031, -0.072, 0.014, slate, &mut ink);

        PixelStamp::new(0.00155, 0.00155, Vec3::new(0.95, 0.99, 1.0))
            .emit_on_frame("QUICK", -0.258, -0.120, 0.014, slate, &mut ink);
        let summary = self.context.quick_summary(self.bindings);
        PixelStamp::new(0.00155, 0.00155, Vec3::new(0.88, 0.96, 1.0))
            .emit_on_frame(&summary, -0.060, -0.120, 0.014, slate, &mut ink);

        let help_key = self.bindings.label_for(ControlAction::ControlsLegend);
        let stow_hint = format!("[{help_key}] / [ESC]  STOW TABLET");
        PixelStamp::new(0.00165, 0.00165, Vec3::new(0.56, 0.90, 1.0))
            .emit_left_on_frame(&stow_hint, -0.278, -0.163, 0.014, slate, &mut ink);
        PixelStamp::new(0.0017, 0.0017, Vec3::new(0.95, 0.99, 1.0))
            .emit_on_frame(help_key, 0.0735, -0.163, 0.014, slate, &mut ink);

        PixelStamp::new(0.0018, 0.0018, Vec3::new(0.76, 0.96, 1.0))
            .emit_on_frame(self.context.telemetry_tag(), 0.192, -0.120, 0.014, slate, &mut ink);
    }
}
