use glam::Vec3;
use world::MeshTarget;
use crate::controls::{ActionBindings, ControlAction};
use super::controls_slate::SlateContext;
use super::glyph::PixelStamp;

/// Single key-and-label shortcut entry rendered as crisp background-free floating text (`2` fields).
#[derive(Clone, Copy, Debug)]
struct ShortcutBadge<'a> {
    key: &'a str,
    label: &'a str,
}

impl<'a> ShortcutBadge<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(key: &'a str, label: &'a str) -> Self {
        Self { key, label }
    }

    fn span_chars(self) -> usize {
        self.key.chars().count() + 1 + self.label.chars().count()
    }

    fn emit_at(self, start_x: f32, cy: f32, cell_w: f32, cell_h: f32, target: &mut dyn MeshTarget) -> f32 {
        let step_x = cell_w * 4.0;
        let key_chars = self.key.chars().count() as f32;
        let label_chars = self.label.chars().count() as f32;
        let key_w = (key_chars * step_x - cell_w).max(0.0);
        let key_cx = start_x + key_w * 0.5;
        let label_start = start_x + (key_chars + 0.8) * step_x;
        let label_w = (label_chars * step_x - cell_w).max(0.0);
        let label_cx = label_start + label_w * 0.5;

        let shadow = PixelStamp::new(cell_w, cell_h, Vec3::new(0.05, 0.07, 0.11));
        let (sx, sy) = (0.003, -0.006);
        shadow.emit_centered(self.key, key_cx + sx, cy + sy, target);
        shadow.emit_centered(self.label, label_cx + sx, cy + sy, target);

        PixelStamp::new(cell_w, cell_h, Vec3::new(0.62, 0.98, 1.00))
            .emit_centered(self.key, key_cx, cy, target);
        PixelStamp::new(cell_w, cell_h, Vec3::new(0.92, 0.96, 1.00))
            .emit_centered(self.label, label_cx, cy, target);

        label_start + label_chars * step_x
    }
}

/// Persistent background-free bottom-edge HUD line displaying live context-aware keybindings (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct ShortcutDockHud<'a> {
    bindings: &'a ActionBindings,
    context: SlateContext,
}

impl<'a> ShortcutDockHud<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bindings: &'a ActionBindings, context: SlateContext) -> Self {
        Self { bindings, context }
    }

    pub fn emit(self, target: &mut dyn MeshTarget) {
        let b = self.bindings;
        match self.context {
            SlateContext::Pedestrian => {
                let items = [
                    ShortcutBadge::new(b.label_for(ControlAction::SatchelLeft), "MODE"),
                    ShortcutBadge::new(b.label_for(ControlAction::SatchelRight), "TOOL"),
                    ShortcutBadge::new(b.label_for(ControlAction::GlassSlate), "MODS"),
                    ShortcutBadge::new(b.label_for(ControlAction::Satchel), "BAG"),
                    ShortcutBadge::new(b.label_for(ControlAction::SystemMap), "MAP"),
                    ShortcutBadge::new(b.label_for(ControlAction::HelmetLamp), "LAMP"),
                    ShortcutBadge::new(b.label_for(ControlAction::ControlsLegend), "HELP"),
                ];
                self.emit_strip(&items, target);
            }
            SlateContext::Wheeled => {
                let items = [
                    ShortcutBadge::new(b.label_for(ControlAction::MoveForward), "DRIVE"),
                    ShortcutBadge::new(b.label_for(ControlAction::Jump), "BRAKE"),
                    ShortcutBadge::new(b.label_for(ControlAction::MoldRight), "CAM"),
                    ShortcutBadge::new(b.label_for(ControlAction::ControlsLegend), "HELP"),
                ];
                self.emit_strip(&items, target);
            }
            SlateContext::Spacecraft => {
                let items = [
                    ShortcutBadge::new(b.label_for(ControlAction::Jump), "THRUST"),
                    ShortcutBadge::new(b.label_for(ControlAction::RollLeft), "ROLL"),
                    ShortcutBadge::new(b.label_for(ControlAction::FlightGuidance), "GUIDE"),
                    ShortcutBadge::new(b.label_for(ControlAction::RetroFlip), "FLIP"),
                    ShortcutBadge::new(b.label_for(ControlAction::SystemMap), "MAP"),
                    ShortcutBadge::new(b.label_for(ControlAction::ControlsLegend), "HELP"),
                ];
                self.emit_strip(&items, target);
            }
        }
    }

    fn emit_strip(self, items: &[ShortcutBadge<'_>], target: &mut dyn MeshTarget) {
        if items.is_empty() {
            return;
        }
        let gap_chars = 2.6_f32;
        let char_total: f32 = items.iter().map(|b| b.span_chars() as f32).sum::<f32>()
            + ((items.len().saturating_sub(1)) as f32) * gap_chars;
        let max_cell_w = 1.54 / (char_total * 4.0).max(1.0);
        let cell_w = 0.0052_f32.min(max_cell_w);
        let cell_h = 0.0086_f32 * (cell_w / 0.0052);
        let step_x = cell_w * 4.0;
        let total_w = char_total * step_x - cell_w;
        let mut cursor_x = -total_w * 0.5;
        let cy = -0.962;

        for badge in items {
            cursor_x = badge.emit_at(cursor_x, cy, cell_w, cell_h, target) + gap_chars * step_x;
        }
    }
}

#[cfg(test)]
mod tests {
    use world::Quad;
    use super::*;

    struct DockBounds {
        count: usize,
        max_y: f32,
        min_y: f32,
        max_x: f32,
    }

    impl MeshTarget for DockBounds {
        fn push_quad(&mut self, quad: Quad) {
            self.count += 1;
            quad.transfer(|v0, v1, v2, v3, _, _| {
                for v in [v0, v1, v2, v3] {
                    self.max_y = self.max_y.max(v.y);
                    self.min_y = self.min_y.min(v.y);
                    self.max_x = self.max_x.max(v.x.abs());
                }
            });
        }
    }

    #[test]
    fn test_shortcut_dock_renders_background_free_bottom_line_for_all_contexts() {
        let bindings = ActionBindings::seeded();
        for context in [SlateContext::Pedestrian, SlateContext::Wheeled, SlateContext::Spacecraft] {
            let mut probe = DockBounds { count: 0, max_y: f32::NEG_INFINITY, min_y: f32::INFINITY, max_x: 0.0 };
            ShortcutDockHud::new(&bindings, context).emit(&mut probe);
            assert!(probe.count > 80, "ShortcutDockHud for {context:?} must emit crisp glyph quads");
            assert!(probe.max_y < -0.935, "ShortcutDockHud must stay below rocket card, got max_y={}", probe.max_y);
            assert!(probe.min_y > -1.0, "ShortcutDockHud must remain inside screen bounds, got min_y={}", probe.min_y);
            assert!(probe.max_x < 0.80, "ShortcutDockHud must keep bottom-right version corner clear, got max_x={}", probe.max_x);
        }
    }
}
