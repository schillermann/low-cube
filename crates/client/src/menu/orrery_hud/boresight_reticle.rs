use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad};
use crate::menu::widget::ScreenPoint;
use super::hud_pen::HudPen;
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;

const PIP_HUD: Vec3 = PhosphorTone::PeakPhosphor.color();
const WING_HUD: Vec3 = PhosphorTone::NominalBeam.color();
const TICK_HUD: Vec3 = PhosphorTone::StationLabel.color();

/// `OpticOverlay` decorator projecting an avionics Head-Up Display boresight crosshair (center pip,
/// fighter-style split datum wings, and fine vertical pitch ticks) (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct BoresightReticleOverlay<O> {
    origin: O,
    aim: ScreenPoint,
    inv_aspect: f32,
}

impl<O> BoresightReticleOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(origin: O, aim: ScreenPoint, inv_aspect: f32) -> Self {
        Self { origin, aim, inv_aspect }
    }

    pub fn new(origin: O, aim: ScreenPoint, aspect: f32) -> Self {
        Self::from_parts(origin, aim, (1.0 / aspect.max(0.5)).clamp(0.25, 1.5))
    }
}

impl<O: OpticOverlay> OpticOverlay for BoresightReticleOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        let center = self.aim.transfer(Vec2::new);
        let ux = self.inv_aspect;
        let pen = HudPen::new(center, ux);

        // First quad centered exactly on `aim` so boresight probes read exact aim NDC
        let pip = 0.0028;
        target.push_quad(Quad::glowing(
            Vec3::new(center.x - pip * ux, center.y - pip, 0.0),
            Vec3::new(center.x + pip * ux, center.y - pip, 0.0),
            Vec3::new(center.x + pip * ux, center.y + pip, 0.0),
            Vec3::new(center.x - pip * ux, center.y + pip, 0.0),
            Vec3::Z,
            PIP_HUD,
            0.96,
        ));

        // Fighter-HUD split horizontal datum wings with downward winglets
        for sign in [-1.0_f32, 1.0_f32] {
            let inner = pen.step_ndc(center, Vec2::new(sign * 0.014, 0.0));
            let knee = pen.step_ndc(center, Vec2::new(sign * 0.022, -0.008));
            let outer_in = pen.step_ndc(center, Vec2::new(sign * 0.030, 0.0));
            let outer_tip = pen.step_ndc(center, Vec2::new(sign * 0.056, 0.0));
            pen.emit_beam(inner, knee, 0.0016, WING_HUD, 0.94, target);
            pen.emit_beam(knee, outer_in, 0.0016, WING_HUD, 0.94, target);
            pen.emit_beam(outer_in, outer_tip, 0.0018, WING_HUD, 0.94, target);
        }

        // Fine vertical pitch reference ticks above and below boresight
        for sign in [-1.0_f32, 1.0_f32] {
            let v0 = pen.step_ndc(center, Vec2::new(0.0, sign * 0.018));
            let v1 = pen.step_ndc(center, Vec2::new(0.0, sign * 0.036));
            pen.emit_beam(v0, v1, 0.0014, TICK_HUD, 0.92, target);
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;
    use world::{MeshTarget, Quad};
    use crate::menu::widget::ScreenPoint;
    use super::super::overlays::{OpticOverlay, SilentOverlay};
    use super::BoresightReticleOverlay;

    struct ReticleProbe(Vec<(Vec2, glam::Vec3)>);
    impl MeshTarget for ReticleProbe {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, _, v2, _, _, col| {
                self.0.push((Vec2::new((v0.x + v2.x) * 0.5, (v0.y + v2.y) * 0.5), col));
            });
        }
    }

    #[test]
    fn boresight_reticle_centers_first_quad_on_aim_in_hud_phosphor_green() {
        let mut probe = ReticleProbe(Vec::new());
        BoresightReticleOverlay::new(SilentOverlay, ScreenPoint::center(), 16.0 / 9.0).emit(&mut probe);
        assert!(probe.0.len() >= 9);
        assert!(probe.0[0].0.length() < 1e-5, "First quad must be centered on boresight aim");
        assert!(probe.0.iter().all(|(_, col)| col.y > col.x && col.y > col.z));
    }
}
