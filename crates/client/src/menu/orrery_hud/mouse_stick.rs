use glam::{Vec2, Vec3};
use world::MeshTarget;
use crate::controls::MouseStick;
use super::hud_pen::HudPen;
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;

const STICK_RADIUS: f32 = 0.22;
const STICK_HUD: Vec3 = PhosphorTone::NominalBeam.color();
const STICK_TETHER: Vec3 = PhosphorTone::SpineRule.color();

/// `OpticOverlay` decorator projecting the virtual mouse-joystick steering pip around boresight (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct MouseStickOverlay<O> {
    origin: O,
    stick: MouseStick,
    inv_aspect: f32,
}

impl<O> MouseStickOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(origin: O, stick: MouseStick, inv_aspect: f32) -> Self {
        Self { origin, stick, inv_aspect }
    }

    pub fn new(origin: O, stick: MouseStick, aspect: f32) -> Self {
        Self::from_parts(origin, stick, (1.0 / aspect.max(0.5)).clamp(0.25, 1.5))
    }
}

impl<O: OpticOverlay> OpticOverlay for MouseStickOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        self.stick.transfer(|yaw, pitch| {
            if yaw.abs() <= 1e-4 && pitch.abs() <= 1e-4 {
                return;
            }
            let pen = HudPen::new(Vec2::ZERO, self.inv_aspect);
            let pip = pen.step_ndc(Vec2::ZERO, Vec2::new(yaw * STICK_RADIUS, pitch * STICK_RADIUS));
            pen.emit_anchor_tether(pip, (0.018, 0.014), 4, 0.0014, STICK_TETHER, target);
            pen.emit_ring(pip, 0.011, 12, 0.0020, STICK_HUD, 0.96, target);
            pen.emit_ring(pip, 0.003, 6, 0.0018, PhosphorTone::PeakPhosphor.color(), 0.96, target);
        });
    }
}
