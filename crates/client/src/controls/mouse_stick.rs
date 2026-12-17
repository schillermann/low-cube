use glam::Vec3;
use super::{KeyboardControls, LocomotionTarget};

const STICK_SENSITIVITY: f32 = 0.0028;
const STICK_DEADZONE: f32 = 0.14;

/// Immutable virtual mouse-joystick deflection clamped to the unit disc (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouseStick {
    x: f32,
    y: f32,
}

impl MouseStick {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub const fn centered() -> Self {
        Self::new(0.0, 0.0)
    }

    pub fn nudged(self, dx: f32, dy: f32) -> Self {
        let nx = self.x + dx * STICK_SENSITIVITY;
        let ny = self.y - dy * STICK_SENSITIVITY;
        let len_sq = nx * nx + ny * ny;
        if len_sq > 1.0 {
            let inv = len_sq.sqrt().recip();
            Self::new(nx * inv, ny * inv)
        } else {
            Self::new(nx, ny)
        }
    }

    /// Transfers deadzone-filtered `(yaw_stick, pitch_stick)` in `[-1.0..=1.0]` without getters.
    pub fn transfer<R>(self, f: impl FnOnce(f32, f32) -> R) -> R {
        let len = (self.x * self.x + self.y * self.y).sqrt();
        if len <= STICK_DEADZONE {
            return f(0.0, 0.0);
        }
        let norm = (len - STICK_DEADZONE) / (1.0 - STICK_DEADZONE);
        let scale = (norm * norm) / len;
        f(self.x * scale, self.y * scale)
    }
}

/// `KeyboardControls` decorator enriching locomotion commands with virtual mouse-joystick pitch and yaw (`2` fields).
pub struct MouseFlightControls<'a> {
    origin: &'a dyn KeyboardControls,
    stick: MouseStick,
}

impl<'a> MouseFlightControls<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: &'a dyn KeyboardControls, stick: MouseStick) -> Self {
        Self { origin, stick }
    }
}

impl KeyboardControls for MouseFlightControls<'_> {
    fn drive_locomotion(
        &self,
        forward: Vec3,
        right: Vec3,
        target: &mut dyn LocomotionTarget,
    ) {
        self.origin.drive_locomotion(forward, right, target);
        self.stick.transfer(|yaw, pitch| {
            if yaw.abs() > 1e-4 || pitch.abs() > 1e-4 {
                target.steer_stick(yaw, pitch);
            }
        });
    }
}
