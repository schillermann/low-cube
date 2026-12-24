/// Immutable hydraulic landing-gear retraction progress `[0.0 = deployed .. 1.0 = stowed]` (`1` field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GearFold {
    progress: f32,
}

impl GearFold {
    /// Quantized hydraulic positions encoded bit-exactly into `CraftPose::steer_turn`.
    pub const STEPS: u32 = 6;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(progress: f32) -> Self {
        Self { progress }
    }

    pub const fn deployed() -> Self {
        Self::new(0.0)
    }

    pub const fn stowed() -> Self {
        Self::new(1.0)
    }

    /// Decodes smooth hydraulic fold progress from either active (`>= 3.5`) or parked (`<= -3.5`) `steer_turn`.
    pub fn from_steer_channel(steer_angle: f32) -> Self {
        if steer_angle >= 3.5 {
            let step = ((((steer_angle - 4.0).round().max(0.0) as u32) >> 21) & 0x7).min(Self::STEPS);
            Self::new((step as f32) / (Self::STEPS as f32))
        } else if steer_angle <= -3.5 {
            let step = ((-steer_angle - 4.0).round().max(0.0) as u32).min(Self::STEPS);
            Self::new((step as f32) / (Self::STEPS as f32))
        } else {
            Self::deployed()
        }
    }

    /// Quantizes hydraulic progress to `0..=6` so `4.0 + (packed as f32)` stays strictly below `2^24`.
    pub fn pack_step(self) -> u32 {
        ((self.progress.clamp(0.0, 1.0) * (Self::STEPS as f32)).round() as u32).min(Self::STEPS)
    }

    /// Encodes parked spacecraft gear state into negative `steer_turn` without triggering in-flight hatch sealing or RCS jets.
    pub fn parked_steer_channel(self) -> f32 {
        let step = self.pack_step();
        if step == 0 {
            0.0
        } else {
            -(4.0 + (step as f32))
        }
    }

    /// Normalized `[0.0..=1.0]` fold fraction for restoring cockpit hydraulics upon re-boarding.
    pub fn normalized(self) -> f32 {
        self.progress.clamp(0.0, 1.0)
    }

    /// Returns true once the landing gear is past the midpoint toward its stowed flight position.
    pub const fn retracted(self) -> bool {
        self.progress >= 0.5
    }

    /// Smoothstep-eased articulation factor in `[0.0..=1.0]`.
    pub fn eased(self) -> f32 {
        let t = self.progress.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Returns true once the landing strut has reached its fully stowed flight position.
    pub fn stowed_flush(self) -> bool {
        self.progress >= 0.99
    }
}
