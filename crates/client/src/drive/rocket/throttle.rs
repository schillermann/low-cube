use super::overdrive::DriveThrottle;

const THROTTLE_SLEW_RATE: f32 = 0.75;

/// Immutable continuous spacecraft throttle lever `[0.0..=1.0]` with `X`-key instant cutoff (`1` field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrottleLever {
    level: f32,
}

impl ThrottleLever {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(level: f32) -> Self {
        Self { level }
    }

    pub const fn off() -> Self {
        Self::new(0.0)
    }

    pub fn adjusted(self, delta_cmd: f32, dt: f32) -> Self {
        if delta_cmd.abs() <= 1e-4 || dt <= 0.0 {
            return self;
        }
        Self::new((self.level + delta_cmd * THROTTLE_SLEW_RATE * dt).clamp(0.0, 1.0))
    }

    pub const fn cutoff(self) -> Self {
        Self::new(0.0)
    }
}

impl DriveThrottle for ThrottleLever {
    fn applied(&self, retro_override: f32) -> f32 {
        if retro_override < -0.01 {
            retro_override.clamp(-1.0, 0.0)
        } else {
            self.level
        }
    }
}
