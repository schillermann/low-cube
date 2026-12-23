use glam::Vec3;
use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::{LimbFrame, ReadingTabletFrame};
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use super::pause_slab::{ChevronCutout, MenuSlabPane};
use super::widget::ScreenBounds;

pub(crate) const BUTTON_PLANE_Z: f32 = 0.0144;
pub(crate) const COBALT: Vec3 = Vec3::new(0.24, 0.84, 1.00);
pub(crate) const ICE_BLUE: Vec3 = Vec3::new(0.86, 0.97, 1.00);
pub(crate) const MUTED_BLUE: Vec3 = Vec3::new(0.82, 0.95, 1.00);
pub(crate) const AMBER: Vec3 = Vec3::new(1.00, 0.68, 0.16);
pub(crate) const HAZARD_RED: Vec3 = Vec3::new(0.96, 0.28, 0.20);

/// Visual role of an opaque Nostromo command button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NostromoStyle {
    Hero,
    Command,
    Hazard,
}

impl NostromoStyle {
    fn resting_fill(self, active: bool) -> Vec3 {
        match self {
            Self::Hero => Vec3::new(0.048, 0.195, 0.265),
            Self::Command if active => Vec3::new(0.155, 0.092, 0.018),
            Self::Command => Vec3::new(0.032, 0.130, 0.180),
            Self::Hazard => Vec3::new(0.145, 0.028, 0.024),
        }
    }

    fn hovered_fill(self, accent: Vec3) -> Vec3 {
        match self {
            Self::Hero => Vec3::new(0.085, 0.305, 0.405),
            Self::Command => accent * 0.16 + Vec3::new(0.045, 0.195, 0.260),
            Self::Hazard => Vec3::new(0.280, 0.052, 0.044),
        }
    }

    const fn chevron_half_height(self) -> f32 {
        match self {
            Self::Hero => 0.0053,
            Self::Command | Self::Hazard => 0.0046,
        }
    }

    const fn label_scale(self) -> f32 {
        match self {
            Self::Hero => 0.00210,
            Self::Command | Self::Hazard => 0.00180,
        }
    }

    fn emit_accent_strip(
        self,
        rect: (f32, f32, f32, f32),
        accent: Vec3,
        lit: bool,
        frame: &LimbFrame,
        normal: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let (x0, y0, x1, y1) = rect;
        let strip = match self {
            Self::Hero | Self::Hazard => (x0, y0, x1, y0 + 0.0024),
            Self::Command => (x0, y1 - 0.0022, x1, y1),
        };
        if lit || matches!(self, Self::Hero | Self::Hazard) {
            MenuSlabPane::new(strip, 0.0140, accent, 1.0).emit(frame, normal, target);
        } else {
            MenuSlabPane::solid(strip, 0.0140, accent * 0.52).emit_solid(frame, target);
        }
    }
}

/// Converts normalized 16:9 `ScreenBounds` into local 3D tablet meters matching the 65° human-eye lens.
pub(crate) fn bounds_to_tablet_rect(bounds: ScreenBounds) -> (f32, f32, f32, f32) {
    let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
    bounds.transfer(|nx0, ny0, nx1, ny1| (nx0 * half_w, ny0 * half_h, nx1 * half_w, ny1 * half_h))
}

/// Converts a normalized 16:9 `(nx, ny)` point into local 3D tablet meters.
pub(crate) fn point_to_tablet(nx: f32, ny: f32) -> (f32, f32) {
    let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
    (nx * half_w, ny * half_h)
}

/// Interactive opaque 1979 Nostromo MU-TH-UR command row shared by Main Menu and all tablet submenus (`4` fields).
#[derive(Clone, Copy)]
pub(crate) struct NostromoButton<'a> {
    caption: (&'a str, &'a str),
    bounds: ScreenBounds,
    accent_and_badge: (Vec3, &'a str),
    style: NostromoStyle,
}

impl<'a> NostromoButton<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(
        code: &'a str,
        label: &'a str,
        bounds: ScreenBounds,
        accent: Vec3,
        style: NostromoStyle,
    ) -> Self {
        Self { caption: (code, label), bounds, accent_and_badge: (accent, ""), style }
    }

    pub(crate) const fn with_badge(mut self, badge: &'a str) -> Self {
        self.accent_and_badge = (self.accent_and_badge.0, badge);
        self
    }

    pub(crate) fn emit(self, frame: &LimbFrame, focused: bool, active: bool, target: &mut dyn MeshTarget) {
        let rect = bounds_to_tablet_rect(self.bounds);
        let (x0, y0, x1, y1) = rect;
        let cy = (y0 + y1) * 0.5;
        let (accent, badge) = self.accent_and_badge;
        let normal = Vec3::NEG_Z;
        let fill = if focused { self.style.hovered_fill(accent) } else { self.style.resting_fill(active) };
        MenuSlabPane::solid(rect, BUTTON_PLANE_Z, fill).emit_solid(frame, target);

        let rail_col = if focused { ICE_BLUE } else { accent * 0.85 };
        MenuSlabPane::solid((x0, y0, x0 + 0.006, y1), 0.0142, rail_col).emit_solid(frame, target);

        let (code, label) = self.caption;
        let numbered = !code.is_empty();
        if numbered {
            MenuSlabPane::solid((x0 + 0.036, y0 + 0.005, x0 + 0.0376, y1 - 0.005), 0.0142, accent * 0.45)
                .emit_solid(frame, target);
        }
        self.style.emit_accent_strip(rect, accent, focused || active, frame, normal, target);

        if focused {
            let t = 0.0016;
            for edge in [
                (x0, y1 - t, x1, y1),
                (x0, y0, x1, y0 + t),
                (x0, y0, x0 + t, y1),
                (x1 - t, y0, x1, y1),
            ] {
                MenuSlabPane::solid(edge, 0.0140, accent).emit_solid(frame, target);
            }
        }

        let code_col = if matches!(self.style, NostromoStyle::Hazard) {
            if focused { Vec3::new(1.0, 0.78, 0.72) } else { HAZARD_RED }
        } else if focused {
            ICE_BLUE
        } else {
            COBALT
        };
        let ink_col = match self.style {
            NostromoStyle::Hazard if !focused => Vec3::new(1.0, 0.72, 0.64),
            _ if focused => Vec3::ONE,
            _ if active => AMBER,
            NostromoStyle::Hero => ICE_BLUE,
            _ => Vec3::new(0.72, 0.88, 1.00),
        };
        let show_badge = !badge.is_empty();
        let badge_ink = SlabInk::fitted(badge, 0.00165, 0.068, AMBER);
        let badge_w = if show_badge { badge_ink.width_of(badge) } else { 0.0 };
        let right_pad = if focused && show_badge {
            0.036 + badge_w
        } else if show_badge {
            0.018 + badge_w
        } else if focused {
            0.028
        } else {
            0.010
        };
        if numbered {
            DaylightInk::new(SlabInk::row(code_col)).center(code, x0 + 0.021, cy, frame, target);
            let label_x = x0 + 0.046;
            let avail = (x1 - right_pad - label_x).max(0.024);
            let label_ink = SlabInk::fitted(label, self.style.label_scale(), avail, ink_col);
            DaylightInk::new(label_ink).left(label, label_x, cy, frame, target);
        } else {
            let avail = (x1 - x0 - 0.020).max(0.020);
            let label_ink = SlabInk::fitted(label, self.style.label_scale(), avail, ink_col);
            DaylightInk::new(label_ink).center(label, (x0 + x1) * 0.5 + 0.003, cy, frame, target);
        }
        if show_badge {
            let badge_x = if focused { x1 - 0.028 } else { x1 - 0.010 };
            DaylightInk::new(badge_ink).right(badge, badge_x, cy, frame, target);
        }
        if focused && (x1 - x0) >= 0.085 {
            ChevronCutout::new(x1 - 0.012, cy, self.style.chevron_half_height(), 0.0141).emit(frame, target);
        }
    }
}

/// Dark smoked Nostromo CRT text-input or hero code well matching `NostromoButton` (`3` fields).
#[derive(Clone, Copy)]
pub(crate) struct NostromoField<'a> {
    bounds: ScreenBounds,
    text: &'a str,
    focused: bool,
}

impl<'a> NostromoField<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(bounds: ScreenBounds, text: &'a str, focused: bool) -> Self {
        Self { bounds, text, focused }
    }

    pub(crate) fn emit(self, accent: Vec3, ink: Vec3, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = bounds_to_tablet_rect(self.bounds);
        let cy = (y0 + y1) * 0.5;
        let fill = if self.focused { Vec3::new(0.030, 0.125, 0.175) } else { Vec3::new(0.016, 0.070, 0.100) };
        MenuSlabPane::solid((x0, y0, x1, y1), BUTTON_PLANE_Z, fill).emit_solid(frame, target);
        let t = if self.focused { 0.0018 } else { 0.0012 };
        let rim = if self.focused { accent } else { accent * 0.55 };
        for edge in [
            (x0, y1 - t, x1, y1),
            (x0, y0, x1, y0 + t),
            (x0, y0, x0 + t, y1),
            (x1 - t, y0, x1, y1),
        ] {
            MenuSlabPane::solid(edge, 0.0141, rim).emit_solid(frame, target);
        }
        let avail = (x1 - x0 - 0.022).max(0.03);
        let text_ink = SlabInk::fitted(self.text, 0.00195, avail, ink);
        DaylightInk::new(text_ink).center(self.text, (x0 + x1) * 0.5, cy, frame, target);
    }
}

/// Pressed keyboard digit (`1`–`9` on top row or numpad) activating a numbered `NostromoButton` (`1` field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeypadDigit {
    slot: u8,
}

impl KeypadDigit {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(slot: u8) -> Self {
        Self { slot }
    }

    pub(crate) const fn from_key(code: KeyCode) -> Option<Self> {
        let slot = match code {
            KeyCode::Digit1 | KeyCode::Numpad1 => 1,
            KeyCode::Digit2 | KeyCode::Numpad2 => 2,
            KeyCode::Digit3 | KeyCode::Numpad3 => 3,
            KeyCode::Digit4 | KeyCode::Numpad4 => 4,
            KeyCode::Digit5 | KeyCode::Numpad5 => 5,
            KeyCode::Digit6 | KeyCode::Numpad6 => 6,
            KeyCode::Digit7 | KeyCode::Numpad7 => 7,
            KeyCode::Digit8 | KeyCode::Numpad8 => 8,
            KeyCode::Digit9 | KeyCode::Numpad9 => 9,
            _ => return None,
        };
        Some(Self::new(slot))
    }

    pub(crate) const fn ordinal(self) -> u8 {
        self.slot
    }
}
