mod row;
mod skins;
mod span;
#[cfg(test)]
mod tests;

use glam::Vec3;
use world::MeshTarget;

pub use self::row::{RowBand, RowInk, RowRule, VisorRow};
pub use self::skins::{AvionicsPhosphor, CalloutWash, FrostedGlass, FrostedHeader, VisorSkin};
pub use self::span::{CornerStyle, VisorSpan};

/// Focused 1-method contract for named HUD content rendered inside a `VisorBox`.
pub trait VisorContent {
    fn emit(&self, aperture: VisorAperture, target: &mut dyn MeshTarget);
}

/// Null Object `VisorContent` rendering nothing (useful for pure frame tests or empty boxes).
#[cfg(test)]
pub struct SilentContent;

#[cfg(test)]
impl VisorContent for SilentContent {
    fn emit(&self, _aperture: VisorAperture, _target: &mut dyn MeshTarget) {}
}

/// Unified helmet-visor panel animation state transforming spans, colors, and row bands (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct VisorAperture {
    phase: f32,
    expand_window: f32,
    fade_window: (f32, f32),
}

impl VisorAperture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(phase: f32, expand_window: f32, fade_window: (f32, f32)) -> Self {
        Self { phase, expand_window, fade_window }
    }

    pub const fn boot(phase: f32) -> Self {
        Self::new(phase, 0.34, (0.28, 0.64))
    }

    pub const fn callout(phase: f32) -> Self {
        Self::new(phase, 0.52, (0.38, 0.58))
    }

    pub const fn settled() -> Self {
        Self::boot(1.0)
    }

    fn smoothstep(t: f32) -> f32 {
        let c = t.clamp(0.0, 1.0);
        c * c * (3.0 - 2.0 * c)
    }

    pub fn active(self) -> bool {
        self.phase > 0.01
    }

    fn progress(self) -> f32 {
        Self::smoothstep((self.phase / self.expand_window.max(1e-4)).clamp(0.0, 1.0))
    }

    fn expand_ratio(self) -> f32 {
        0.12 + 0.88 * self.progress()
    }

    pub fn scale_span(self, span: VisorSpan) -> VisorSpan {
        span.scaled_around_center(self.expand_ratio())
    }

    pub fn emit_corners(self, span: VisorSpan, inv_aspect: f32, style: CornerStyle, target: &mut dyn MeshTarget) {
        span.emit_corners(self.expand_ratio(), inv_aspect, style, target);
    }

    pub fn brighten(self, color: Vec3, floor: f32) -> Vec3 {
        color * (floor + (1.0 - floor) * self.progress())
    }

    pub fn corner_glow(self, settled_glow: f32, min_alpha: f32, alpha_span: f32) -> f32 {
        let level = self.progress();
        if level >= 0.96 {
            settled_glow
        } else {
            -(min_alpha + alpha_span * level)
        }
    }

    pub fn translucent_corner_alpha(self, min_alpha: f32, alpha_span: f32) -> f32 {
        -(min_alpha + alpha_span * self.progress())
    }

    pub fn wash_glow(self, peak_alpha: f32) -> f32 {
        -(peak_alpha * (0.35 + 0.65 * self.progress()))
    }

    pub fn content_fade(self) -> f32 {
        Self::smoothstep((self.phase - self.fade_window.0) / self.fade_window.1.max(1e-4))
    }

    pub fn cascade_fade(self, threshold: f32, span: f32) -> f32 {
        let fade = self.content_fade();
        if fade <= threshold {
            0.0
        } else {
            ((fade - threshold) / span.max(1e-4)).clamp(0.0, 1.0)
        }
    }

    pub fn row_band(self, y: f32, threshold: f32, span: f32, rule: RowRule) -> RowBand {
        RowBand::new(y, self.cascade_fade(threshold, span), rule)
    }
}

/// Unified 2D helmet-visor HUD box dispatching openly to any `VisorSkin` and `VisorContent` (`4` private fields).
#[derive(Clone, Copy)]
pub struct VisorBox<'a> {
    span: VisorSpan,
    aperture: VisorAperture,
    skin: &'a dyn VisorSkin,
    inv_aspect: f32,
}

impl<'a> VisorBox<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        span: VisorSpan,
        aperture: VisorAperture,
        skin: &'a dyn VisorSkin,
        inv_aspect: f32,
    ) -> Self {
        Self { span, aperture, skin, inv_aspect }
    }

    /// Emits backdrop, inner content, and expanding corners via open trait dispatch (zero `match`).
    pub fn emit(&self, content: &dyn VisorContent, target: &mut dyn MeshTarget) {
        if !self.aperture.active() {
            return;
        }
        self.skin.emit_backdrop(self.span, self.aperture, self.inv_aspect, content, target);
        self.skin.emit_corners(self.span, self.aperture, self.inv_aspect, target);
    }
}
