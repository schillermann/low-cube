use glam::{Vec2, Vec3};
use engine::SDF_GLOW_BASE;
use world::{MeshTarget, Quad};

/// Focused contract for proportional SDF typography capable of measuring and emitting text onto any `MeshTarget`.
pub trait TextInk {
    fn width_of(&self, text: &str) -> f32;
    fn emit_centered(&self, text: &str, center_x: f32, center_y: f32, target: &mut dyn MeshTarget);
    fn emit_left(&self, text: &str, left_x: f32, center_y: f32, target: &mut dyn MeshTarget);
    fn emit_right(&self, text: &str, right_x: f32, center_y: f32, target: &mut dyn MeshTarget);
}

/// Pure-OOP `MeshTarget` decorator scaling pushed quads uniformly around an anchor pivot (`3` private fields).
pub struct PivotScaleTarget<'a> {
    pivot: Vec2,
    scale: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> PivotScaleTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(pivot: Vec2, scale: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { pivot, scale, origin }
    }
}

impl<'a> MeshTarget for PivotScaleTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        let (p, s) = (self.pivot, self.scale);
        self.origin.push_quad(quad.map_vertices(|v| {
            Vec3::new(p.x + (v.x - p.x) * s, p.y + (v.y - p.y) * s, v.z)
        }));
    }
}

/// Pure-OOP `TextInk` decorator shrinking overflowing captions inside `max_width` while preserving 1:1 proportions (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct FittedInk<I> {
    origin: I,
    max_width: f32,
}

impl<I> FittedInk<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: I, max_width: f32) -> Self {
        Self { origin, max_width }
    }
}

impl<I: TextInk> FittedInk<I> {
    fn fit_factor(&self, text: &str) -> f32 {
        if text.is_empty() || self.max_width <= 1e-4 {
            return 1.0;
        }
        let width = self.origin.width_of(text);
        if width <= self.max_width {
            1.0
        } else {
            (self.max_width / width).clamp(0.45, 1.0)
        }
    }
}

impl<I: TextInk> TextInk for FittedInk<I> {
    fn width_of(&self, text: &str) -> f32 {
        self.origin.width_of(text) * self.fit_factor(text)
    }

    fn emit_centered(&self, text: &str, center_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        let scale = self.fit_factor(text);
        if scale >= 0.999 {
            self.origin.emit_centered(text, center_x, center_y, target);
            return;
        }
        let mut scaled = PivotScaleTarget::new(Vec2::new(center_x, center_y), scale, target);
        self.origin.emit_centered(text, center_x, center_y, &mut scaled);
    }

    fn emit_left(&self, text: &str, left_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        let scale = self.fit_factor(text);
        if scale >= 0.999 {
            self.origin.emit_left(text, left_x, center_y, target);
            return;
        }
        let mut scaled = PivotScaleTarget::new(Vec2::new(left_x, center_y), scale, target);
        self.origin.emit_left(text, left_x, center_y, &mut scaled);
    }

    fn emit_right(&self, text: &str, right_x: f32, center_y: f32, target: &mut dyn MeshTarget) {
        let scale = self.fit_factor(text);
        if scale >= 0.999 {
            self.origin.emit_right(text, right_x, center_y, target);
            return;
        }
        let mut scaled = PivotScaleTarget::new(Vec2::new(right_x, center_y), scale, target);
        self.origin.emit_right(text, right_x, center_y, &mut scaled);
    }
}

/// Pure-OOP `MeshTarget` decorator adding a dark daylight-contrast SDF halo to glyph quads (`2` private fields).
pub struct HaloInkTarget<'a> {
    halo: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> HaloInkTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(halo: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { halo, origin }
    }

    /// High-contrast daylight halo profile for clear-glass Expanse tablets.
    pub fn daylight(origin: &'a mut dyn MeshTarget) -> Self {
        Self::new(0.90, origin)
    }

    /// Subtle dark contrast halo keeping phosphor HUD captions legible over sunlit skies and planets.
    pub fn hud(origin: &'a mut dyn MeshTarget) -> Self {
        Self::new(0.82, origin)
    }
}

impl<'a> MeshTarget for HaloInkTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if glow <= SDF_GLOW_BASE + 0.5 {
            let styled = quad.transfer(|v0, v1, v2, v3, n, col| {
                Quad::glowing(v0, v1, v2, v3, Vec3::new(self.halo, n.y, n.z), col, glow)
            });
            self.origin.push_quad(styled);
        } else {
            self.origin.push_quad(quad);
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use engine::SDF_GLOW_BASE;
    use world::{MeshTarget, Quad};
    use super::super::PixelStamp;
    use super::{FittedInk, HaloInkTarget, TextInk};

    struct TextBoundsProbe {
        min_x: f32,
        max_x: f32,
        sdf_quads: usize,
        halos: usize,
    }

    impl MeshTarget for TextBoundsProbe {
        fn push_quad(&mut self, quad: Quad) {
            if quad.radiate(|g| g) <= SDF_GLOW_BASE + 0.5 {
                self.sdf_quads += 1;
            }
            quad.transfer(|v0, v1, v2, v3, n, _| {
                if n.x > 0.7 {
                    self.halos += 1;
                }
                for v in [v0, v1, v2, v3] {
                    self.min_x = self.min_x.min(v.x);
                    self.max_x = self.max_x.max(v.x);
                }
            });
        }
    }

    #[test]
    fn fitted_ink_decorator_shrinks_overflow_around_pivot_preserving_sdf_glow_and_halo() {
        let stamp = PixelStamp::caption(Vec3::ONE);
        let long = "MASTER CAUTION // OVERWEIGHT CARGO";
        let raw_w = stamp.width_of(long);
        let cap = raw_w * 0.55;

        let mut probe = TextBoundsProbe { min_x: f32::INFINITY, max_x: f32::NEG_INFINITY, sdf_quads: 0, halos: 0 };
        {
            let mut halo = HaloInkTarget::hud(&mut probe);
            FittedInk::new(stamp, cap).emit_centered(long, 0.20, 0.0, &mut halo);
        }
        assert!(probe.sdf_quads > 20 && probe.halos == probe.sdf_quads);
        let span = probe.max_x - probe.min_x;
        let center = (probe.min_x + probe.max_x) * 0.5;
        assert!(span <= cap + 0.03, "FittedInk must shrink caption inside max_width={cap}, got span={span}");
        assert!((center - 0.20).abs() < 0.02, "PivotScaleTarget must keep text centered at 0.20, got {center}");
    }
}
