use glam::Vec3;
use world::MeshTarget;
use crate::controls::{ActionBindings, ControlAction};
use crate::surface::DisplayFrame;
use super::glyph::PixelStamp;

/// Persistent bottom-right HUD prompt displaying only the Help glass-tablet shortcut, anchored like `VersionStamp` (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct ShortcutDockHud<'a> {
    bindings: &'a ActionBindings,
}

impl<'a> ShortcutDockHud<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bindings: &'a ActionBindings) -> Self {
        Self { bindings }
    }

    /// Emits a crisp shadowed `[H]elp` shortcut anchored in the bottom-right screen corner.
    #[cfg(test)]
    pub fn emit(self, target: &mut dyn MeshTarget) {
        self.emit_for_frame(DisplayFrame::hd(), target);
    }

    /// Emits a crisp shadowed `[H]elp` shortcut in the bottom-right corner with aspect-corrected glyph width.
    #[cfg(test)]
    pub fn emit_for_aspect(self, aspect: f32, target: &mut dyn MeshTarget) {
        self.emit_for_frame(DisplayFrame::hd().reconciled_aspect(aspect), target);
    }

    /// Emits a crisp shadowed `[H]elp` shortcut anchored bottom-right, scaled logically for `frame` like `VersionStamp`.
    pub fn emit_for_frame(self, frame: DisplayFrame, target: &mut dyn MeshTarget) {
        let key = self.bindings.label_for(ControlAction::ControlsLegend);
        let prefix = format!("[{key}]");
        let suffix = if key.eq_ignore_ascii_case("H") { "elp" } else { " Help" };
        let shadow = Vec3::new(0.05, 0.07, 0.11);
        let key_ink = Vec3::new(0.62, 0.98, 1.00);
        let label_ink = Vec3::new(0.92, 0.96, 1.00);
        let (sx, sy) = frame.dialog_canvas().scale();
        PixelStamp::caption(shadow)
            .scaled(sx, sy)
            .emit_bottom_right_pair(&prefix, shadow, suffix, 0.980 + 0.003 * sx, -0.970 - 0.006 * sy, target);
        PixelStamp::caption(label_ink)
            .scaled(sx, sy)
            .emit_bottom_right_pair(&prefix, key_ink, suffix, 0.980, -0.970, target);
    }
}

#[cfg(test)]
mod tests {
    use world::Quad;
    use super::*;

    struct DockBounds {
        count: usize,
        x: (f32, f32),
        y: (f32, f32),
    }

    impl MeshTarget for DockBounds {
        fn push_quad(&mut self, quad: Quad) {
            self.count += 1;
            quad.transfer(|v0, v1, v2, v3, _, _| {
                for v in [v0, v1, v2, v3] {
                    self.x = (self.x.0.min(v.x), self.x.1.max(v.x));
                    self.y = (self.y.0.min(v.y), self.y.1.max(v.y));
                }
            });
        }
    }

    #[test]
    fn test_shortcut_dock_renders_only_help_shortcut_in_bottom_right_corner() {
        let bindings = ActionBindings::seeded();
        let mut probe = DockBounds {
            count: 0,
            x: (f32::INFINITY, f32::NEG_INFINITY),
            y: (f32::INFINITY, f32::NEG_INFINITY),
        };
        ShortcutDockHud::new(&bindings).emit(&mut probe);
        assert_eq!(probe.count, 12, "ShortcutDockHud must render only the shadowed [H]elp glyphs (6 * 2)");
        assert!(probe.x.0 > 0.75 && (probe.x.1 - 0.983).abs() < 0.01, "HELP shortcut must anchor bottom-right like VersionStamp, got x={:?}", probe.x);
        assert!(probe.y.0 >= -1.0 && probe.y.1 < -0.89 && (probe.y.0 - (-0.976)).abs() < 0.01, "HELP shortcut must match VersionStamp baseline, got y={:?}", probe.y);
    }
}
