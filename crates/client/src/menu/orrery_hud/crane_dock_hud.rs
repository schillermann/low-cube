use glam::Vec3;
use world::MeshTarget;
use crate::drive::CraneDockStatus;
use crate::menu::glyph::PixelStamp;
use crate::surface::DisplayFrame;
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;

const DOCK_KEY_INK: Vec3 = Vec3::new(0.42, 0.98, 0.72);
const DOCK_TEXT_INK: Vec3 = PhosphorTone::StationLabel.color();
const UNDOCK_KEY_INK: Vec3 = Vec3::new(1.00, 0.76, 0.24);
const UNDOCK_TEXT_INK: Vec3 = Vec3::new(1.00, 0.88, 0.56);
const SHADOW_INK: Vec3 = Vec3::new(0.04, 0.06, 0.10);

/// Bottom-left Rocket-Cam shortcut badge showing `[K] DOCK CRANE` within realistic range or `[K] UNDOCK CRANE` when clamped (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct CraneDockHud {
    status: CraneDockStatus,
    dock_key: &'static str,
    frame: DisplayFrame,
}

impl CraneDockHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(status: CraneDockStatus, dock_key: &'static str, frame: DisplayFrame) -> Self {
        Self { status, dock_key, frame }
    }
}

impl OpticOverlay for CraneDockHud {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let (prefix, suffix, key_col, text_col) = match self.status {
            CraneDockStatus::Unavailable
            | CraneDockStatus::GateInRange(_, _)
            | CraneDockStatus::GateDocked(_) => return,
            CraneDockStatus::InRange(dist_m) => (
                format!("[{}]", self.dock_key),
                format!(" DOCK CRANE {:.1}M", dist_m.max(0.0)),
                DOCK_KEY_INK,
                DOCK_TEXT_INK,
            ),
            CraneDockStatus::Clamped => (
                format!("[{}]", self.dock_key),
                " UNDOCK CRANE".to_owned(),
                UNDOCK_KEY_INK,
                UNDOCK_TEXT_INK,
            ),
        };
        let (sx, sy) = self.frame.dialog_canvas().scale();
        let x0 = -0.980;
        let y0 = -0.970;
        PixelStamp::caption(SHADOW_INK)
            .scaled(sx, sy)
            .emit_bottom_left_pair(&prefix, SHADOW_INK, &suffix, x0 + 0.003 * sx, y0 - 0.006 * sy, target);
        PixelStamp::caption(text_col)
            .scaled(sx, sy)
            .emit_bottom_left_pair(&prefix, key_col, &suffix, x0, y0, target);
    }
}

#[cfg(test)]
mod tests {
    use world::{MeshTarget, Quad};
    use crate::drive::CraneDockStatus;
    use crate::surface::DisplayFrame;
    use super::super::overlays::OpticOverlay;
    use super::CraneDockHud;

    struct BottomLeftProbe {
        quads: usize,
        max_x: f32,
        max_y: f32,
    }

    impl MeshTarget for BottomLeftProbe {
        fn push_quad(&mut self, quad: Quad) {
            self.quads += 1;
            quad.transfer(|v0, _, v2, _, _, _| {
                self.max_x = self.max_x.max(v0.x.max(v2.x));
                self.max_y = self.max_y.max(v0.y.max(v2.y));
            });
        }
    }

    #[test]
    fn crane_dock_hud_emits_only_in_bottom_left_when_in_range_or_clamped() {
        let mut silent = BottomLeftProbe { quads: 0, max_x: f32::NEG_INFINITY, max_y: f32::NEG_INFINITY };
        CraneDockHud::new(CraneDockStatus::Unavailable, "K", DisplayFrame::hd()).emit(&mut silent);
        assert_eq!(silent.quads, 0);

        let mut in_range = BottomLeftProbe { quads: 0, max_x: f32::NEG_INFINITY, max_y: f32::NEG_INFINITY };
        CraneDockHud::new(CraneDockStatus::InRange(5.5), "K", DisplayFrame::hd()).emit(&mut in_range);
        assert!(in_range.quads > 20 && in_range.max_x < 0.0 && in_range.max_y < -0.90);

        let mut clamped = BottomLeftProbe { quads: 0, max_x: f32::NEG_INFINITY, max_y: f32::NEG_INFINITY };
        CraneDockHud::new(CraneDockStatus::Clamped, "K", DisplayFrame::hd()).emit(&mut clamped);
        assert!(clamped.quads > 20 && clamped.max_x < 0.0 && clamped.max_y < -0.90);
    }
}
