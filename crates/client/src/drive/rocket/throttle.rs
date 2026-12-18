use super::overdrive::DriveThrottle;

const THROTTLE_SLEW_RATE: f32 = 0.75;

/// Focused interface for immutable throttles that slew within a reactor ceiling and report overload.
pub trait AdjustableThrottle: DriveThrottle + Copy {
    fn adjusted(self, delta_cmd: f32, ceiling: f32, dt: f32) -> Self;
    fn bounded(self, ceiling: f32) -> Self;
    fn cutoff(self) -> Self;
    fn overload_fraction(self, nominal_ceiling: f32, peak_ceiling: f32) -> f32;
}

/// Immutable spacecraft thrust demand fraction separating nominal `[0.0..=1.0]` from overload headroom (`1` field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrustDemand {
    fraction: f32,
}

impl ThrustDemand {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(fraction: f32) -> Self {
        Self { fraction }
    }

    pub const fn zero() -> Self {
        Self::new(0.0)
    }

    pub fn bounded(self, ceiling: f32) -> Self {
        Self::new(self.fraction.clamp(0.0, ceiling.max(0.0)))
    }

    pub fn slewed(self, delta_cmd: f32, ceiling: f32, dt: f32) -> Self {
        let cap = ceiling.max(0.0);
        if delta_cmd.abs() <= 1e-4 || dt <= 0.0 {
            return self.bounded(cap);
        }
        Self::new((self.fraction + delta_cmd * THROTTLE_SLEW_RATE * dt).clamp(0.0, cap))
    }

    /// Evaluates normalized `[0.0..=1.0]` overload strictly above `nominal_ceiling` up to `peak_ceiling`.
    pub fn overload_fraction(self, nominal_ceiling: f32, peak_ceiling: f32) -> f32 {
        let span = peak_ceiling - nominal_ceiling;
        if span <= 1e-4 {
            return 0.0;
        }
        ((self.fraction - nominal_ceiling) / span).clamp(0.0, 1.0)
    }

    pub fn applied_vertical(self, retro_override: f32) -> f32 {
        if retro_override < -0.01 {
            retro_override.clamp(-1.0, 0.0)
        } else {
            self.fraction.max(0.0)
        }
    }
}

/// Immutable continuous spacecraft throttle lever bounded by a dynamic reactor ceiling (`1` field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrottleLever {
    demand: ThrustDemand,
}

impl ThrottleLever {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(demand: ThrustDemand) -> Self {
        Self { demand }
    }

    pub const fn off() -> Self {
        Self::new(ThrustDemand::zero())
    }

    #[cfg(test)]
    pub const fn at(fraction: f32) -> Self {
        Self::new(ThrustDemand::new(fraction))
    }
}

impl DriveThrottle for ThrottleLever {
    fn applied(&self, retro_override: f32) -> f32 {
        self.demand.applied_vertical(retro_override)
    }
}

impl AdjustableThrottle for ThrottleLever {
    fn adjusted(self, delta_cmd: f32, ceiling: f32, dt: f32) -> Self {
        Self::new(self.demand.slewed(delta_cmd, ceiling, dt))
    }

    fn bounded(self, ceiling: f32) -> Self {
        Self::new(self.demand.bounded(ceiling))
    }

    fn cutoff(self) -> Self {
        Self::off()
    }

    fn overload_fraction(self, nominal_ceiling: f32, peak_ceiling: f32) -> f32 {
        self.demand.overload_fraction(nominal_ceiling, peak_ceiling)
    }
}
