use glam::Vec3;
use world::{DeskControlCue, MeshTarget, Quad};
use crate::surface::DisplayFrame;
use super::glyph::{FittedInk, PixelStamp, TextInk};

const WELL_COL: Vec3 = Vec3::new(0.012, 0.036, 0.056);
const RIM_COL: Vec3 = Vec3::new(0.20, 0.62, 0.78);
const SUB_COL: Vec3 = Vec3::new(0.76, 0.88, 0.96);
const AMBER_INK: Vec3 = Vec3::new(1.00, 0.76, 0.24);
const CYAN_INK: Vec3 = Vec3::new(0.36, 0.94, 1.00);
const EMERALD_INK: Vec3 = Vec3::new(0.34, 0.96, 0.64);
const MUTED_INK: Vec3 = Vec3::new(0.58, 0.70, 0.80);

/// Polymorphic helmet-visor readout indicating whether the pilot aims at a crane operator desk control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeskAimReadout {
    Absent,
    Aimed(DeskControlCue),
}

impl DeskAimReadout {
    pub const fn from_option(cue: Option<DeskControlCue>) -> Self {
        match cue {
            Some(c) => Self::Aimed(c),
            None => Self::Absent,
        }
    }
}

/// Helmet-visor label displaying the aimed crane desk joystick or Mag-Lock button below the crosshair (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct DeskControlHud {
    readout: DeskAimReadout,
    frame: DisplayFrame,
}

impl DeskControlHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(readout: DeskAimReadout, frame: DisplayFrame) -> Self {
        Self { readout, frame }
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

    pub fn emit(self, target: &mut dyn MeshTarget) {
        let DeskAimReadout::Aimed(cue) = self.readout else {
            return;
        };
        let (title, hint, accent) = match cue {
            DeskControlCue::HoistStick => ("HOIST JOYSTICK", "CLICK / WHEEL: UP / DOWN", AMBER_INK),
            DeskControlCue::ReachStick => ("REACH JOYSTICK", "CLICK / WHEEL: EXTEND / RETRACT", CYAN_INK),
            DeskControlCue::SlewStick => ("SLEW JOYSTICK", "CLICK / WHEEL: ROTATE 90 DEG", EMERALD_INK),
            DeskControlCue::MagLockDock => ("DOCK BUTTON", "CLICK: DOCK CRAFT TO CRANE", EMERALD_INK),
            DeskControlCue::MagLockUndock => ("UNDOCK BUTTON", "CLICK: RELEASE CRAFT FROM CRANE", AMBER_INK),
            DeskControlCue::MagLockNoTarget => ("DOCK BUTTON", "NO CRAFT WITHIN 8.5M", MUTED_INK),
        };
        let ux = self.frame.inv_aspect();
        let gain = self.frame.hud_text_gain(0.0054, 12.0);
        let half_w = (0.34 * ux).min(0.42);
        let (x0, x1) = (-half_w, half_w);
        let (y0, y1) = (-0.215, -0.105);
        let (rail_h, rail_w) = (0.0018, 0.0018 * ux);

        Self::emit_rect(x0, y0, x1, y1, WELL_COL, -0.36, target);
        Self::emit_rect(x0, y1 - rail_h, x1, y1, accent, -0.45, target);
        Self::emit_rect(x0, y0, x1, y0 + rail_h, RIM_COL, -0.30, target);
        Self::emit_rect(x0, y0, x0 + rail_w, y1, RIM_COL, -0.25, target);
        Self::emit_rect(x1 - rail_w, y0, x1, y1, RIM_COL, -0.25, target);

        let avail = (x1 - x0 - 0.036 * ux).max(0.08);
        FittedInk::new(PixelStamp::metric(0.0056 * gain, ux, accent), avail)
            .emit_centered(title, 0.0, -0.140, target);
        FittedInk::new(PixelStamp::metric(0.0044 * gain, ux, SUB_COL), avail)
            .emit_centered(hint, 0.0, -0.184, target);
    }
}

#[cfg(test)]
mod tests {
    use world::{DeskControlCue, MeshTarget, Quad};
    use crate::surface::DisplayFrame;
    use super::{DeskAimReadout, DeskControlHud};

    struct Tally(usize);
    impl MeshTarget for Tally {
        fn push_quad(&mut self, _: Quad) {
            self.0 += 1;
        }
    }

    #[test]
    fn desk_control_hud_emits_label_for_every_aimed_joystick_and_button() {
        let mut absent = Tally(0);
        DeskControlHud::new(DeskAimReadout::Absent, DisplayFrame::hd()).emit(&mut absent);
        assert_eq!(absent.0, 0);

        for cue in [
            DeskControlCue::HoistStick,
            DeskControlCue::ReachStick,
            DeskControlCue::SlewStick,
            DeskControlCue::MagLockDock,
            DeskControlCue::MagLockUndock,
            DeskControlCue::MagLockNoTarget,
        ] {
            let mut tally = Tally(0);
            DeskControlHud::new(DeskAimReadout::Aimed(cue), DisplayFrame::hd()).emit(&mut tally);
            assert!(tally.0 > 20, "Aimed {cue:?} must emit framed helmet-visor label quads");
        }
    }
}
