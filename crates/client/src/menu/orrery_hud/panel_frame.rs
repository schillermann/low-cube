use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad};
use crate::drive::EngineIgnition;
use super::hud_pen::HudPen;
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;

const WELL_HUD: Vec3 = PhosphorTone::GlassTint.color();
const RIM_HUD: Vec3 = PhosphorTone::SpineRule.color();
const CORNER_HUD: Vec3 = PhosphorTone::NominalBeam.color();

/// Zero-allocation `MeshTarget` decorator scaling emitted quad color and glow during panel boot fade-in (`2` fields).
struct FadedQuadTarget<'a> {
    target: &'a mut dyn MeshTarget,
    fade: f32,
}

impl<'a> FadedQuadTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(target: &'a mut dyn MeshTarget, fade: f32) -> Self {
        Self { target, fade }
    }
}

impl MeshTarget for FadedQuadTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        if self.fade >= 0.999 {
            self.target.push_quad(quad);
            return;
        }
        let glow = quad.radiate(|g| g) * self.fade;
        let faded = quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, n, col * self.fade, glow)
        });
        self.target.push_quad(faded);
    }
}

/// `OpticOverlay` decorator framing any inner HUD overlay with expanding 4-corner brackets,
/// translucent phosphor glass well, and smooth boot fade-in driven by `EngineIgnition` (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct BootFrameOverlay<O> {
    origin: O,
    bounds: (f32, f32, f32, f32),
    ignition: EngineIgnition,
    inv_aspect: f32,
}

impl<O> BootFrameOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        origin: O,
        bounds: (f32, f32, f32, f32),
        ignition: EngineIgnition,
        inv_aspect: f32,
    ) -> Self {
        Self { origin, bounds, ignition, inv_aspect }
    }

    fn smoothstep(&self, t: f32) -> f32 {
        let _ = self.inv_aspect;
        let c = t.clamp(0.0, 1.0);
        c * c * (3.0 - 2.0 * c)
    }

    fn emit_corners(&self, expand: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.bounds;
        let ux = self.inv_aspect;
        let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (hx, hy) = ((x1 - x0) * 0.5 * expand, (y1 - y0) * 0.5 * expand);
        let (cx, cy) = (0.024 * ux * (0.45 + 0.55 * expand), 0.024 * (0.45 + 0.55 * expand));
        let pen = HudPen::new(Vec2::ZERO, ux);
        for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let px = mx + sx * hx;
            let py = my + sy * hy;
            pen.emit_beam(Vec2::new(px, py), Vec2::new(px - sx * cx, py), 0.0022, CORNER_HUD, 0.94, target);
            pen.emit_beam(Vec2::new(px, py), Vec2::new(px, py - sy * cy), 0.0022, CORNER_HUD, 0.94, target);
        }
    }

    fn emit_inner_frame(&self, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.bounds;
        let ux = self.inv_aspect;
        target.push_quad(Quad::glowing(
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x1, y0, 0.0),
            Vec3::new(x1, y1, 0.0),
            Vec3::new(x0, y1, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            WELL_HUD,
            -0.46,
        ));
        let pen = HudPen::new(Vec2::ZERO, ux);
        for (a, b) in [
            (Vec2::new(x0, y0), Vec2::new(x1, y0)),
            (Vec2::new(x1, y0), Vec2::new(x1, y1)),
            (Vec2::new(x1, y1), Vec2::new(x0, y1)),
            (Vec2::new(x0, y1), Vec2::new(x0, y0)),
        ] {
            pen.emit_beam(a, b, 0.0014, RIM_HUD, -0.72, target);
        }
    }
}

impl<O: OpticOverlay> OpticOverlay for BootFrameOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let (expand, fade) = match self.ignition {
            EngineIgnition::Offline => return,
            EngineIgnition::Online => (1.0, 1.0),
            EngineIgnition::Booting(_) => {
                let p = self.ignition.progress();
                let exp_raw = (p / 0.34).clamp(0.0, 1.0);
                let exp = 0.14 + 0.86 * (1.0 - (1.0 - exp_raw).powi(3));
                (exp, self.smoothstep((p - 0.28) / 0.64))
            }
        };
        if fade > 0.01 {
            let mut faded = FadedQuadTarget::new(target, fade);
            self.emit_inner_frame(&mut faded);
            self.origin.emit(&mut faded);
        }
        self.emit_corners(expand, target);
    }
}
