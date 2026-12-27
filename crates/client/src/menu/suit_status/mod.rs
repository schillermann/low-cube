mod state;

use glam::Vec3;
use world::MeshTarget;
use crate::controls::{ActionBindings, ControlAction};
use crate::surface::DisplayFrame;
use super::glyph::{FittedInk, PixelStamp, TextInk};
use super::nostromo_button::MUTED_BLUE;
use super::visor_box::{
    FrostedGlass, FrostedHeader, RowInk, RowRule, VisorAperture, VisorBox, VisorContent, VisorRow,
    VisorSpan,
};

pub use self::state::{SuitBootsState, SuitTelemetry, VisorBoot};

const WELL_COL: Vec3 = Vec3::new(0.010, 0.034, 0.052);
const HEAD_COL: Vec3 = Vec3::new(0.014, 0.048, 0.072);
const RIM_COL: Vec3 = Vec3::new(0.16, 0.50, 0.64);
const CORNER_COL: Vec3 = Vec3::new(0.22, 0.68, 0.84);
const HEADER_SPLIT_Y: f32 = -0.708;

/// Named `VisorContent` object rendering the header and three EVA status rows via `VisorRow` (`4` fields).
#[derive(Clone, Copy)]
struct SuitStatusBody<'a> {
    telemetry: SuitTelemetry,
    bindings: &'a ActionBindings,
    span: VisorSpan,
    frame: DisplayFrame,
}

impl<'a> SuitStatusBody<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        telemetry: SuitTelemetry,
        bindings: &'a ActionBindings,
        span: VisorSpan,
        frame: DisplayFrame,
    ) -> Self {
        Self { telemetry, bindings, span, frame }
    }

    fn emit_header(&self, aperture: VisorAperture, target: &mut dyn MeshTarget) {
        let head_fade = aperture.cascade_fade(0.14, 0.35);
        if head_fade <= 0.0 {
            return;
        }
        let ux = self.frame.inv_aspect();
        let gain = self.frame.hud_text_gain(0.0054, 12.0);
        let (left_x, right_x, avail) = self.span.horizontal_margins(ux);
        let head_y = self.span.top_band_mid_y(HEADER_SPLIT_Y);
        let head_h = 0.0049 * gain;
        let (tag_col, title_col) = SuitTelemetry::header_tones();
        FittedInk::new(PixelStamp::metric(head_h, ux, tag_col * head_fade), avail * 0.52)
            .emit_left("SYS.STATUS", left_x, head_y, target);
        FittedInk::new(PixelStamp::metric(head_h, ux, title_col * head_fade), avail * 0.44)
            .emit_right(self.telemetry.suit_tag(), right_x, head_y, target);
    }
}

impl VisorContent for SuitStatusBody<'_> {
    fn emit(&self, aperture: VisorAperture, target: &mut dyn MeshTarget) {
        self.emit_header(aperture, target);
        let label_ink = MUTED_BLUE * 0.86;
        self.telemetry.transfer(|boots, lamp_lit, nozzle| {
            let (boots_text, boots_col) = boots.readout();
            let boots_band = aperture.row_band(-0.740, 0.32, 0.35, RowRule::Hairline(RIM_COL));
            VisorRow::new(self.span, self.frame, boots_band, RowInk::new(label_ink, boots_col)).emit(
                self.bindings.badge_for(ControlAction::MagBoots),
                "MAG BOOTS",
                boots_text,
                target,
            );

            let (lamp_text, lamp_col) = SuitTelemetry::lamp_readout(lamp_lit);
            let lamp_band = aperture.row_band(-0.796, 0.52, 0.32, RowRule::Hairline(RIM_COL));
            VisorRow::new(self.span, self.frame, lamp_band, RowInk::new(label_ink, lamp_col)).emit(
                self.bindings.badge_for(ControlAction::HelmetLamp),
                "HELM LAMP",
                lamp_text,
                target,
            );

            let (nozzle_text, nozzle_col) = SuitTelemetry::nozzle_readout(nozzle);
            let nozzle_band = aperture.row_band(-0.852, 0.72, 0.28, RowRule::Absent);
            VisorRow::new(self.span, self.frame, nozzle_band, RowInk::new(label_ink, nozzle_col)).emit(
                self.bindings.badge_for(ControlAction::NozzleCycle),
                "NOZZLE",
                nozzle_text,
                target,
            );
        });
    }
}

/// Persistent bottom-right EVA suit status panel framed via the unified `VisorBox` (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct SuitStatusPanel<'a> {
    telemetry: SuitTelemetry,
    bindings: &'a ActionBindings,
    frame: DisplayFrame,
    boot: VisorBoot,
}

impl<'a> SuitStatusPanel<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        telemetry: SuitTelemetry,
        bindings: &'a ActionBindings,
        frame: DisplayFrame,
        boot: VisorBoot,
    ) -> Self {
        Self { telemetry, bindings, frame, boot }
    }

    pub fn emit(&self, target: &mut dyn MeshTarget) {
        let ux = self.frame.inv_aspect();
        let x1 = 0.945;
        let span = VisorSpan::from_edges((x1 - 0.78 * ux).max(0.42), -0.885, x1, -0.660);
        let skin = FrostedGlass::new(WELL_COL, FrostedHeader::new(HEAD_COL, HEADER_SPLIT_Y), RIM_COL, CORNER_COL);
        let body = SuitStatusBody::new(self.telemetry, self.bindings, span, self.frame);
        VisorBox::new(span, self.boot.aperture(), &skin, ux).emit(&body, target);
    }
}

#[cfg(test)]
mod tests {
    use winit::keyboard::KeyCode;
    use world::{MeshTarget, Quad};
    use crate::attire::ToolNozzle;
    use crate::controls::{ActionBindings, ControlAction};
    use crate::surface::DisplayFrame;
    use super::{SuitBootsState, SuitStatusPanel, SuitTelemetry, VisorBoot};

    struct PanelAudit {
        quads: usize,
        min_x: f32,
        max_x: f32,
        amber_rows: usize,
        cobalt_rows: usize,
        emissive_frame: usize,
    }

    impl MeshTarget for PanelAudit {
        fn push_quad(&mut self, quad: Quad) {
            let glow = quad.radiate(|g| g);
            let is_glyph = glow <= engine::SDF_GLOW_BASE + 0.5;
            quad.transfer(|v0, _, v2, _, _, col| {
                let c = (v0 + v2) * 0.5;
                assert!(
                    c.x > 0.38 && c.y >= -0.895 && c.y <= -0.650,
                    "SuitStatusPanel must stay bottom-right above [H]elp: {c:?}"
                );
                self.quads += 1;
                self.min_x = self.min_x.min(v0.x.min(v2.x));
                self.max_x = self.max_x.max(v0.x.max(v2.x));
                if !is_glyph && glow > 0.0 {
                    self.emissive_frame += 1;
                }
                if is_glyph && c.y < -0.710 {
                    if col.x > 0.85 && col.y > 0.55 && col.z < 0.30 {
                        self.amber_rows += 1;
                    }
                    if col.z > 0.85 && col.x < 0.35 {
                        self.cobalt_rows += 1;
                    }
                }
            });
        }
    }

    fn audit(telemetry: SuitTelemetry, bindings: &ActionBindings, boot: VisorBoot) -> PanelAudit {
        let mut probe = PanelAudit {
            quads: 0,
            min_x: f32::INFINITY,
            max_x: f32::NEG_INFINITY,
            amber_rows: 0,
            cobalt_rows: 0,
            emissive_frame: 0,
        };
        SuitStatusPanel::new(telemetry, bindings, DisplayFrame::hd(), boot).emit(&mut probe);
        probe
    }

    #[test]
    fn suit_status_panel_sweeps_corners_outward_then_fades_in_subtly() {
        let bindings = ActionBindings::seeded();
        let suit = SuitTelemetry::new(SuitBootsState::Armed, true, ToolNozzle::RegolithNozzle);
        let early = audit(suit, &bindings, VisorBoot::Booting(0.06));
        assert_eq!(early.quads, 8, "Initial boot must emit only the 4 expanding corner brackets");

        let mid = audit(suit, &bindings, VisorBoot::Booting(0.68));
        assert!(
            (mid.max_x - mid.min_x) > (early.max_x - early.min_x) + 0.12 && mid.quads > 30,
            "Brackets must expand outward while header & first rows cascade in"
        );

        let settled = audit(suit, &bindings, VisorBoot::Online);
        assert!(settled.quads > mid.quads && settled.emissive_frame == 0, "Settled frame must stay quiet without neon bloom");
    }

    #[test]
    fn suit_status_panel_uses_tablet_palette_and_reflects_live_toggle_states() {
        let bindings = ActionBindings::seeded();
        let off = audit(SuitTelemetry::new(SuitBootsState::Off, false, ToolNozzle::PigmentNozzle), &bindings, VisorBoot::Online);
        let armed = audit(SuitTelemetry::new(SuitBootsState::Armed, false, ToolNozzle::PigmentNozzle), &bindings, VisorBoot::Online);
        let locked = audit(SuitTelemetry::new(SuitBootsState::Locked, true, ToolNozzle::RegolithNozzle), &bindings, VisorBoot::Online);

        assert!(off.quads > 60 && off.amber_rows == 0 && off.cobalt_rows == 0);
        assert!(armed.amber_rows > 0, "Armed Mag Boots must highlight in soft tablet AMBER");
        assert!(locked.cobalt_rows > 0 && locked.amber_rows == 0, "Locked boots + lamp ON must highlight in soft tablet COBALT");

        let custom = bindings.with_key_binding(ControlAction::MagBoots, KeyCode::Space);
        let rebound = audit(SuitTelemetry::new(SuitBootsState::Off, false, ToolNozzle::PigmentNozzle), &custom, VisorBoot::Online);
        assert!(rebound.quads > off.quads, "Longer rebound key badge [SPACE] must emit more glyph quads than [B]");
    }
}
