use glam::Vec3;
use world::{DisplayTone, MeshTarget, Quad, MAX_SIGN_CHARS, MAX_SIGN_LINES};
use crate::surface::DisplayFrame;
use super::super::glyph::PixelStamp;
use super::super::widget::{ScreenBounds, ScreenPoint};

const PANEL_BG: Vec3 = Vec3::new(0.035, 0.055, 0.088);
const ICE_INK: Vec3 = Vec3::new(0.90, 0.97, 1.00);
const MUTED_INK: Vec3 = Vec3::new(0.62, 0.76, 0.88);
const ALL_TONES: [DisplayTone; 4] = [
    DisplayTone::Cyan,
    DisplayTone::Amber,
    DisplayTone::Emerald,
    DisplayTone::Crimson,
];

/// Hit-tested interactive button outcome from `SignDialogPanel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SignAction {
    Idle,
    SelectTone(DisplayTone),
    Clear,
    Save,
    Cancel,
}

/// Stateful HUD drawing brush emitting filled translucent rectangles and borders into a `MeshTarget` (`1` field).
struct DialogInk<'a> {
    target: &'a mut dyn MeshTarget,
}

impl<'a> DialogInk<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(target: &'a mut dyn MeshTarget) -> Self {
        Self { target }
    }

    fn fill(&mut self, bounds: [f32; 4], color: Vec3, alpha: f32) {
        let [x0, y0, x1, y1] = bounds;
        self.target.push_quad(Quad::glowing(
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x1, y0, 0.0),
            Vec3::new(x1, y1, 0.0),
            Vec3::new(x0, y1, 0.0),
            Vec3::new(0.0, 0.0001, 1.0),
            color,
            -alpha.clamp(0.05, 0.98),
        ));
    }

    fn frame(&mut self, bounds: [f32; 4], t: f32, color: Vec3) {
        let [x0, y0, x1, y1] = bounds;
        self.fill([x0, y0, x1, y0 + t], color, 0.94);
        self.fill([x0, y1 - t, x1, y1], color, 0.94);
        self.fill([x0, y0, x0 + t, y1], color, 0.94);
        self.fill([x1 - t, y0, x1, y1], color, 0.94);
    }

    fn stamp(&mut self, stamp: PixelStamp, text: &str, cx: f32, cy: f32) {
        stamp.emit_centered(text, cx, cy, self.target);
    }
}

/// Crisp Nostromo HUD dialog for authoring multi-line colored `WallDisplay` signage (`4` private fields).
pub(super) struct SignDialogPanel<'a> {
    draft: &'a str,
    tone: DisplayTone,
    cursor: ScreenPoint,
    frame: DisplayFrame,
}

impl<'a> SignDialogPanel<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        draft: &'a str,
        tone: DisplayTone,
        cursor: ScreenPoint,
        frame: DisplayFrame,
    ) -> Self {
        Self { draft, tone, cursor, frame }
    }

    fn span(&self) -> (f32, f32, f32, f32) {
        let (sx, sy) = self.frame.dialog_canvas().scale();
        let hw = (0.58 * sx).min(0.86);
        let hh = (0.46 * sy).min(0.80);
        (-hw, -hh, hw, hh)
    }

    fn tone_buttons(&self) -> [(DisplayTone, ScreenBounds); 4] {
        let (x0, y0, x1, y1) = self.span();
        let pad = (x1 - x0) * 0.04;
        let gap = pad * 0.45;
        let row_h = (y1 - y0) * 0.11;
        let by0 = y0 + (y1 - y0) * 0.24;
        let btn_w = ((x1 - x0) - pad * 2.0 - gap * 3.0) * 0.25;
        std::array::from_fn(|i| {
            let bx0 = x0 + pad + (i as f32) * (btn_w + gap);
            (ALL_TONES[i], ScreenBounds::new(bx0, by0, bx0 + btn_w, by0 + row_h))
        })
    }

    fn action_buttons(&self) -> [(SignAction, &'static str, ScreenBounds); 3] {
        let (x0, y0, x1, y1) = self.span();
        let pad = (x1 - x0) * 0.04;
        let gap = pad * 0.55;
        let row_h = (y1 - y0) * 0.115;
        let by0 = y0 + (y1 - y0) * 0.095;
        let btn_w = ((x1 - x0) - pad * 2.0 - gap * 2.0) / 3.0;
        let mk = |i: usize| {
            let bx0 = x0 + pad + (i as f32) * (btn_w + gap);
            ScreenBounds::new(bx0, by0, bx0 + btn_w, by0 + row_h)
        };
        [
            (SignAction::Clear, "CLEAR", mk(0)),
            (SignAction::Save, "SAVE [F2]", mk(1)),
            (SignAction::Cancel, "CANCEL [ESC]", mk(2)),
        ]
    }

    pub(super) fn hit_action(&self) -> SignAction {
        for (tone, rect) in self.tone_buttons() {
            if rect.contains(self.cursor) {
                return SignAction::SelectTone(tone);
            }
        }
        for (action, _, rect) in self.action_buttons() {
            if rect.contains(self.cursor) {
                return action;
            }
        }
        SignAction::Idle
    }

    pub(super) fn emit(&self, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.span();
        let (sx, sy) = self.frame.dialog_canvas().scale();
        let (accent, well, ink) = self.tone.palette();
        let mut brush = DialogInk::new(target);

        brush.fill([-1.0, -1.0, 1.0, 1.0], Vec3::new(0.01, 0.015, 0.025), 0.50);
        brush.fill([x0, y0, x1, y1], PANEL_BG, 0.92);
        brush.frame([x0, y0, x1, y1], 0.005 * sy, accent);
        brush.stamp(PixelStamp::new(0.0050 * sx, 0.0086 * sy, accent), "DIGITAL WALL DISPLAY", 0.0, y1 - (y1 - y0) * 0.085);

        let pad = (x1 - x0) * 0.04;
        let box_y0 = y0 + (y1 - y0) * 0.39;
        let box_y1 = y1 - (y1 - y0) * 0.16;
        brush.fill([x0 + pad, box_y0, x1 - pad, box_y1], well * 1.45, 0.94);
        brush.frame([x0 + pad, box_y0, x1 - pad, box_y1], 0.004 * sy, accent);

        let preview = if self.draft.is_empty() { "TYPE MESSAGE_|".to_owned() } else { format!("{}_", self.draft) };
        let lines: Vec<&str> = preview.split('\n').collect();
        let line_pitch = ((box_y1 - box_y0) * 0.82) / (MAX_SIGN_LINES as f32);
        let text_ink = PixelStamp::new(0.0040 * sx, 0.0068 * sy, if self.draft.is_empty() { MUTED_INK } else { ink });
        let top_line_y = (box_y0 + box_y1) * 0.5 + ((lines.len().saturating_sub(1)) as f32) * 0.5 * line_pitch;
        for (i, line) in lines.iter().enumerate() {
            brush.stamp(text_ink, line, 0.0, top_line_y - (i as f32) * line_pitch);
        }

        let (btn_w, btn_h) = (0.0034 * sx, 0.0058 * sy);
        for (tone, rect) in self.tone_buttons() {
            let (ta, tw, _) = tone.palette();
            let active = tone == self.tone;
            let hovered = rect.contains(self.cursor);
            let b = rect.transfer(|a, b, c, d| [a, b, c, d]);
            brush.fill(b, if active { ta * 0.34 } else if hovered { tw * 2.2 } else { tw }, 0.92);
            brush.frame(b, if active { 0.005 * sy } else { 0.003 * sy }, ta);
            brush.stamp(PixelStamp::new(btn_w, btn_h, if active { ICE_INK } else { ta }), tone.title(), (b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5);
        }

        for (action, label, rect) in self.action_buttons() {
            let hovered = rect.contains(self.cursor);
            let b = rect.transfer(|a, b, c, d| [a, b, c, d]);
            let col = match action {
                SignAction::Save => Vec3::new(0.24, 0.96, 0.58),
                SignAction::Clear => Vec3::new(1.00, 0.72, 0.20),
                _ => MUTED_INK,
            };
            brush.fill(b, if hovered { col * 0.30 } else { Vec3::new(0.05, 0.08, 0.13) }, 0.92);
            brush.frame(b, 0.0035 * sy, col);
            brush.stamp(PixelStamp::new(btn_w, btn_h, if hovered { ICE_INK } else { col }), label, (b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5);
        }

        let used = self.draft.chars().count();
        let hint = format!("ENTER: NEW LINE  |  TAB: COLOR  |  {used}/{MAX_SIGN_CHARS} CHARS");
        brush.stamp(PixelStamp::new(0.0028 * sx, 0.0048 * sy, MUTED_INK), &hint, 0.0, y0 + (y1 - y0) * 0.042);
    }
}
