mod state;

use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::controls::{ActionBindings, ControlAction};
use crate::surface::DisplayFrame;
use super::glyph::{FittedInk, PixelStamp, TextInk};
use super::nostromo_button::MUTED_BLUE;

pub use self::state::{SuitBootsState, SuitTelemetry, VisorBoot};

const WELL_COL: Vec3 = Vec3::new(0.010, 0.034, 0.052);
const HEAD_COL: Vec3 = Vec3::new(0.014, 0.048, 0.072);
const RIM_COL: Vec3 = Vec3::new(0.16, 0.50, 0.64);
const CORNER_COL: Vec3 = Vec3::new(0.22, 0.68, 0.84);

/// Persistent bottom-right EVA suit status panel with quiet frosted-tablet framing and startup bracket sweep (`4` fields).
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

    fn emit_rect(x0: f32, y0: f32, x1: f32, y1: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        target.push_quad(Quad::glowing(
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x1, y0, 0.0),
            Vec3::new(x1, y1, 0.0),
            Vec3::new(x0, y1, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            col,
            glow,
        ));
    }

    fn emit_corners(bounds: (f32, f32, f32, f32), expand: f32, ux: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = bounds;
        let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (hx, hy) = ((x1 - x0) * 0.5 * expand, (y1 - y0) * 0.5 * expand);
        let (cx, cy) = (0.020 * ux * (0.45 + 0.55 * expand), 0.018 * (0.45 + 0.55 * expand));
        let (thick_x, thick_y) = (0.0020 * ux, 0.0020);
        let alpha = if expand < 0.99 { -0.64 } else { -0.40 };
        for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let (px, py) = (mx + sx * hx, my + sy * hy);
            let (hx0, hx1) = (px.min(px - sx * cx), px.max(px - sx * cx));
            let (hy0, hy1) = (py.min(py - sy * thick_y), py.max(py - sy * thick_y));
            Self::emit_rect(hx0, hy0, hx1, hy1, CORNER_COL, alpha, target);
            let (vx0, vx1) = (px.min(px - sx * thick_x), px.max(px - sx * thick_x));
            let (vy0, vy1) = (py.min(py - sy * cy), py.max(py - sy * cy));
            Self::emit_rect(vx0, vy0, vx1, vy1, CORNER_COL, alpha, target);
        }
    }

    fn emit_glass(bounds: (f32, f32, f32, f32), head_y0: f32, fade: f32, ux: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = bounds;
        let (rail_h, rail_w) = (0.0014, 0.0014 * ux);
        Self::emit_rect(x0, y0, x1, head_y0, WELL_COL, -0.30 * fade, target);
        Self::emit_rect(x0, head_y0, x1, y1, HEAD_COL, -0.38 * fade, target);
        Self::emit_rect(x0, y1 - rail_h, x1, y1, RIM_COL, -0.32 * fade, target);
        Self::emit_rect(x0, head_y0 - 0.0012, x1, head_y0, RIM_COL, -0.30 * fade, target);
        Self::emit_rect(x0, y0, x1, y0 + rail_h, RIM_COL, -0.28 * fade, target);
        Self::emit_rect(x0, y0, x0 + rail_w, y1, RIM_COL, -0.22 * fade, target);
        Self::emit_rect(x1 - rail_w, y0, x1, y1, RIM_COL, -0.22 * fade, target);
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_row(
        &self,
        bounds: (f32, f32, f32, f32),
        y: f32,
        divider: bool,
        fade: f32,
        key: &str,
        label: &str,
        status: (&str, Vec3),
        target: &mut dyn MeshTarget,
    ) {
        let ux = self.frame.inv_aspect();
        let gain = self.frame.hud_text_gain(0.0054, 12.0);
        let inner_w = (bounds.2 - bounds.0).max(0.10);
        let pad = (0.022 * ux).min(inner_w * 0.07);
        let avail = (inner_w - pad * 2.0).max(0.06);
        let cell_h = 0.0052 * gain;
        let tagged = format!("[{key}] {label}");
        FittedInk::new(PixelStamp::metric(cell_h, ux, MUTED_BLUE * (0.86 * fade)), avail * 0.64)
            .emit_left(&tagged, bounds.0 + pad, y, target);
        FittedInk::new(PixelStamp::metric(cell_h, ux, status.1 * fade), avail * 0.33)
            .emit_right(status.0, bounds.2 - pad, y, target);
        if divider {
            Self::emit_rect(
                bounds.0 + pad * 0.7,
                y - 0.0285,
                bounds.2 - pad * 0.7,
                y - 0.0273,
                RIM_COL,
                -0.18 * fade,
                target,
            );
        }
    }

    pub fn emit(&self, target: &mut dyn MeshTarget) {
        let (expand, fade) = self.boot.expansion_and_fade();
        let ux = self.frame.inv_aspect();
        let gain = self.frame.hud_text_gain(0.0054, 12.0);
        let x1 = 0.945;
        let bounds = ((x1 - 0.78 * ux).max(0.42), -0.885, x1, -0.660);
        let head_y0 = -0.708;

        if fade > 0.02 {
            Self::emit_glass(bounds, head_y0, fade, ux, target);
        }
        if fade > 0.14 {
            let inner_w = (bounds.2 - bounds.0).max(0.10);
            let pad = (0.022 * ux).min(inner_w * 0.07);
            let avail = (inner_w - pad * 2.0).max(0.06);
            let head_y = (head_y0 + bounds.3) * 0.5;
            let head_h = 0.0049 * gain;
            let (tag_col, title_col) = SuitTelemetry::header_tones();
            let head_fade = ((fade - 0.14) / 0.35).clamp(0.0, 1.0);
            FittedInk::new(PixelStamp::metric(head_h, ux, tag_col * head_fade), avail * 0.52)
                .emit_left("SYS.STATUS", bounds.0 + pad, head_y, target);
            let suit_tag = if self.telemetry.jetpack_equipped() { "EVA // JET" } else { "EVA SUIT" };
            FittedInk::new(PixelStamp::metric(head_h, ux, title_col * head_fade), avail * 0.44)
                .emit_right(suit_tag, bounds.2 - pad, head_y, target);
        }

        self.telemetry.transfer(|boots, lamp_lit, nozzle| {
            if fade > 0.32 {
                let row_fade = ((fade - 0.32) / 0.35).clamp(0.0, 1.0);
                let k_boots = self.bindings.badge_for(ControlAction::MagBoots);
                self.emit_row(bounds, -0.740, true, row_fade, k_boots, "MAG BOOTS", boots.readout(), target);
            }
            if fade > 0.52 {
                let row_fade = ((fade - 0.52) / 0.32).clamp(0.0, 1.0);
                let k_lamp = self.bindings.badge_for(ControlAction::HelmetLamp);
                self.emit_row(
                    bounds,
                    -0.796,
                    true,
                    row_fade,
                    k_lamp,
                    "HELM LAMP",
                    SuitTelemetry::lamp_readout(lamp_lit),
                    target,
                );
            }
            if fade > 0.72 {
                let row_fade = ((fade - 0.72) / 0.28).clamp(0.0, 1.0);
                let k_nozzle = self.bindings.badge_for(ControlAction::NozzleCycle);
                self.emit_row(
                    bounds,
                    -0.852,
                    false,
                    row_fade,
                    k_nozzle,
                    "NOZZLE",
                    SuitTelemetry::nozzle_readout(nozzle),
                    target,
                );
            }
        });
        Self::emit_corners(bounds, expand, ux, target);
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
