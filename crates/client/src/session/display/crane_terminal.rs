use glam::Vec3;
use world::{ClampReadout, CraneMetrics, CraneTerminal, DeskFocus, MeshTarget, RigJoystick};
use super::digital_screen::{DigitalCanvas, GlowingBezel, ObsidianWell, ScreenLayer, ScreenLayers};

const MAX_TERMINAL_TEXT_SQ: f32 = 28.0 * 28.0;
const WELL_DARK: Vec3 = Vec3::new(0.018, 0.046, 0.078);
const COL_IDLE: Vec3 = Vec3::new(0.025, 0.062, 0.100);
const ICE_INK: Vec3 = Vec3::new(0.90, 0.97, 1.00);
const MUTED_INK: Vec3 = Vec3::new(0.58, 0.74, 0.86);
const AMBER: Vec3 = Vec3::new(1.00, 0.74, 0.20);
const CYAN: Vec3 = Vec3::new(0.24, 0.90, 1.00);
const EMERALD: Vec3 = Vec3::new(0.26, 0.96, 0.58);

struct StickColumn {
    stick: RigJoystick,
    labels: (&'static str, &'static str),
    value: String,
    accent: Vec3,
}

impl StickColumn {
    fn new(stick: RigJoystick, title: &'static str, action: &'static str, value: String, accent: Vec3) -> Self {
        Self { stick, labels: (title, action), value, accent }
    }
}

/// `ScreenLayer` painting the three joystick columns aligned vertically over the physical crane sticks (`2` fields).
struct CraneColumnsLayer {
    metrics: CraneMetrics,
    focus: DeskFocus,
}

impl CraneColumnsLayer {
    const fn new(metrics: CraneMetrics, focus: DeskFocus) -> Self {
        Self { metrics, focus }
    }
}

impl ScreenLayer for CraneColumnsLayer {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget) {
        let (hoist_m, reach_m, slew_deg, hoist_on_right) = self.metrics.transfer(|h, r, s, rev| (h, r, s, rev));
        let hoist = StickColumn::new(RigJoystick::Hoist, "HOIST", "UP / DOWN", format!("{hoist_m:.1}M"), AMBER);
        let reach = StickColumn::new(RigJoystick::Reach, "REACH", "EXT / RET", format!("{reach_m:.1}M"), CYAN);
        let slew = StickColumn::new(RigJoystick::Slew, "SLEW", "ROT 90 DEG", format!("{slew_deg:03} DEG"), EMERALD);
        let columns = if hoist_on_right { [slew, reach, hoist] } else { [hoist, reach, slew] };

        let (hw, hh) = canvas.half_span();
        let inner_w = hw - 0.018;
        let col_gap = 0.012;
        let col_w = (inner_w * 2.0 - col_gap * 2.0) / 3.0;
        let top_y = hh - 0.020;
        let split_y = -hh + 0.095;

        for (idx, col) in columns.iter().enumerate() {
            let x0 = -inner_w + (idx as f32) * (col_w + col_gap);
            let x1 = x0 + col_w;
            let cx = (x0 + x1) * 0.5;
            let focused = self.focus.focused_on(col.stick);
            let bg = if focused { col.accent * 0.24 } else { COL_IDLE };
            let border = if focused { col.accent } else { col.accent * 0.42 };
            let glow = if focused { 0.98 } else { 0.68 };
            canvas.fill_rect([x0, split_y, x1, top_y], 0.0020, bg, 0.82, target);
            canvas.outline_rect([x0, split_y, x1, top_y], if focused { 0.006 } else { 0.003 }, 0.0028, border, glow, target);

            let text_w = col_w - 0.018;
            let title_col = if focused { ICE_INK } else { col.accent };
            let sub_col = if focused { ICE_INK } else { MUTED_INK };
            canvas.stamp_fitted(col.labels.0, cx, top_y - 0.036, text_w, 0.0044, title_col, target);
            canvas.stamp_fitted(&col.value, cx, (top_y + split_y) * 0.5 + 0.004, text_w, 0.0048, ICE_INK, target);
            canvas.stamp_fitted(col.labels.1, cx, split_y + 0.052, text_w, 0.0030, sub_col, target);
            canvas.stamp_fitted("LMB / WHEEL", cx, split_y + 0.020, text_w, 0.0025, col.accent * 0.85, target);
        }
    }
}

/// `ScreenLayer` painting the bottom live Mag-Lock clamp readiness strip (`2` private fields).
struct MagLockStripLayer {
    clamp: ClampReadout,
    focused: bool,
}

impl MagLockStripLayer {
    const fn new(clamp: ClampReadout, focused: bool) -> Self {
        Self { clamp, focused }
    }
}

impl ScreenLayer for MagLockStripLayer {
    fn paint(&self, canvas: &DigitalCanvas, target: &mut dyn MeshTarget) {
        let (hw, hh) = canvas.half_span();
        let inner_w = hw - 0.018;
        let bar_y0 = -hh + 0.018;
        let bar_y1 = -hh + 0.083;
        let (bar_accent, bar_text) = match self.clamp {
            ClampReadout::Docked => (AMBER, "MAG-LOCK: CLAMPED   |   CLICK: UNDOCK"),
            ClampReadout::TargetInRange => (EMERALD, "MAG-LOCK: READY   |   CLICK: DOCK"),
            ClampReadout::NoTarget => (MUTED_INK, "MAG-LOCK: STANDBY   |   NO CRAFT < 8.5M"),
        };
        let bar_bg = if self.focused { bar_accent * 0.26 } else { COL_IDLE };
        canvas.fill_rect([-inner_w, bar_y0, inner_w, bar_y1], 0.0020, bar_bg, 0.84, target);
        canvas.outline_rect(
            [-inner_w, bar_y0, inner_w, bar_y1],
            if self.focused { 0.006 } else { 0.003 },
            0.0028,
            if self.focused { bar_accent } else { bar_accent * 0.55 },
            if self.focused { 0.98 } else { 0.72 },
            target,
        );
        canvas.stamp_fitted(
            bar_text,
            0.0,
            (bar_y0 + bar_y1) * 0.5,
            inner_w * 1.90,
            0.0034,
            if self.focused { ICE_INK } else { bar_accent },
            target,
        );
    }
}

/// Named Domain Envelope composing the eye-level shipyard crane terminal from flat `ScreenLayer` decorators (`2` fields).
pub(super) struct CraneTerminalFace {
    terminal: CraneTerminal,
    viewer: Vec3,
}

impl CraneTerminalFace {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(terminal: CraneTerminal, viewer: Vec3) -> Self {
        Self { terminal, viewer }
    }

    pub(super) fn emit(&self, target: &mut dyn MeshTarget) {
        self.terminal.transfer(|screen, metrics, readout| {
            readout.transfer(|focus, clamp| {
                let bezel_accent = match clamp {
                    ClampReadout::Docked => AMBER,
                    ClampReadout::TargetInRange => EMERALD,
                    ClampReadout::NoTarget => CYAN,
                };
                let canvas = DigitalCanvas::from_screen(screen);
                let bezel = GlowingBezel::new(ObsidianWell::new(WELL_DARK), bezel_accent);
                if (screen.center() - self.viewer).length_squared() > MAX_TERMINAL_TEXT_SQ {
                    canvas.paint_with(&bezel, target);
                    return;
                }
                let columns = CraneColumnsLayer::new(metrics, focus);
                let maglock = MagLockStripLayer::new(clamp, readout.focused_on(RigJoystick::MagLock));
                let layers: [&dyn ScreenLayer; 3] = [&bezel, &columns, &maglock];
                canvas.paint_with(&ScreenLayers::new(&layers), target);
            });
        });
    }
}
