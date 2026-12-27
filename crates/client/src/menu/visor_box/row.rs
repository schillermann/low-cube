use glam::Vec3;
use world::MeshTarget;
use crate::surface::DisplayFrame;
use super::super::glyph::{FittedInk, PixelStamp, TextInk};
use super::span::VisorSpan;

/// Polymorphic hairline separator beneath a `VisorRow` (no boolean flags).
#[derive(Clone, Copy, Debug)]
pub enum RowRule {
    Absent,
    Hairline(Vec3),
}

/// Vertical placement, fade visibility, and optional divider rule for one `VisorRow` (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct RowBand {
    y: f32,
    fade: f32,
    rule: RowRule,
}

impl RowBand {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(y: f32, fade: f32, rule: RowRule) -> Self {
        Self { y, fade, rule }
    }
}

/// Foreground ink pair for left label and right status value inside a `VisorRow` (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct RowInk {
    label: Vec3,
    value: Vec3,
}

impl RowInk {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(label: Vec3, value: Vec3) -> Self {
        Self { label, value }
    }
}

/// Reusable flush-aligned key-value telemetry row rendered inside any `VisorSpan` (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct VisorRow {
    span: VisorSpan,
    frame: DisplayFrame,
    band: RowBand,
    ink: RowInk,
}

impl VisorRow {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(span: VisorSpan, frame: DisplayFrame, band: RowBand, ink: RowInk) -> Self {
        Self { span, frame, band, ink }
    }

    pub fn emit(self, key: &str, label: &str, value: &str, target: &mut dyn MeshTarget) {
        if self.band.fade <= 0.0 {
            return;
        }
        let ux = self.frame.inv_aspect();
        let gain = self.frame.hud_text_gain(0.0054, 12.0);
        let (left_x, right_x, avail) = self.span.horizontal_margins(ux);
        let cell_h = 0.0052 * gain;
        let tagged = format!("[{key}] {label}");
        FittedInk::new(PixelStamp::metric(cell_h, ux, self.ink.label * self.band.fade), avail * 0.64)
            .emit_left(&tagged, left_x, self.band.y, target);
        FittedInk::new(PixelStamp::metric(cell_h, ux, self.ink.value * self.band.fade), avail * 0.33)
            .emit_right(value, right_x, self.band.y, target);
        if let RowRule::Hairline(rim_col) = self.band.rule {
            let inset = (left_x - self.span.left_anchor_at(self.band.y).x) * 0.3;
            VisorSpan::from_edges(left_x - inset, self.band.y - 0.0285, right_x + inset, self.band.y - 0.0273)
                .emit_pane(rim_col, -0.18 * self.band.fade, target);
        }
    }
}
