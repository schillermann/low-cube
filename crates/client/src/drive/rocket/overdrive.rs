use super::throttle::AdjustableThrottle;

const NOMINAL_CEILING: f32 = 1.0;
const OVERDRIVE_CEILING: f32 = 1.50;
const HEAT_RISE_RATE: f32 = 0.040;
const HEAT_COOL_RATE: f32 = 0.08;
const FIN_COOLING_STEP: f32 = 0.25;
const SCRAM_COOL_RATE: f32 = 0.22;
const SCRAM_DURATION: f32 = 4.0;
const JUICE_RAMP_RATE: f32 = 2.20;
const JUICE_DECAY_RATE: f32 = 0.35;
const COUCH_BASE_G: f32 = 8.5;
const COUCH_JUICE_BONUS_G: f32 = 5.0;
const PLAIN_SEAT_G: f32 = 4.0;

/// Focused 1-method contract for composable spacecraft throttle levers and overdrive gates.
pub trait DriveThrottle {
    fn applied(&self, retro_override: f32) -> f32;
}

/// Polymorphic HUD phase of the Epstein reactor safety gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverdrivePhase {
    Nominal,
    Overdrive,
    Scram,
}

impl OverdrivePhase {
    /// Normalizes live thrust demand `[0..=ceiling]` against this regime's active throttle ceiling.
    pub fn ceiling_fraction(self, thrust: f32) -> f32 {
        match self {
            Self::Nominal => thrust.clamp(0.0, NOMINAL_CEILING),
            Self::Overdrive => (thrust / OVERDRIVE_CEILING).clamp(0.0, 1.0),
            Self::Scram => 0.0,
        }
    }
}

/// Immutable rocket-HUD snapshot of Epstein `OverdrivePhase`, core heat, and Crash-Couch Juice (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverdriveReadout {
    phase: OverdrivePhase,
    core_heat: f32,
    juice_active: bool,
}

impl OverdriveReadout {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(phase: OverdrivePhase, core_heat: f32, juice_active: bool) -> Self {
        Self { phase, core_heat, juice_active }
    }

    #[cfg(test)]
    pub const fn nominal() -> Self {
        Self::new(OverdrivePhase::Nominal, 0.0, false)
    }

    /// Transfers `(phase, core_heat, juice_active)` to HUD arc decorators without getters.
    pub fn transfer<R>(self, f: impl FnOnce(OverdrivePhase, f32, bool) -> R) -> R {
        f(self.phase, self.core_heat, self.juice_active)
    }
}

/// Polymorphic internal reactor regime governing throttle ceiling and SCRAM lockout.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ReactorRegime {
    Nominal,
    Overdrive,
    Scram(f32),
}

impl ReactorRegime {
    const fn throttle_ceiling(self) -> f32 {
        match self {
            Self::Nominal => NOMINAL_CEILING,
            Self::Overdrive => OVERDRIVE_CEILING,
            Self::Scram(_) => 0.0,
        }
    }
}

/// Immutable Epstein-drive safety-override state governing ceiling, core heat, thermal SCRAM, and Juice (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReactorOverdrive {
    regime: ReactorRegime,
    core_heat: f32,
    juice_level: f32,
}

impl ReactorOverdrive {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(regime: ReactorRegime, core_heat: f32, juice_level: f32) -> Self {
        Self { regime, core_heat, juice_level }
    }

    pub const fn nominal() -> Self {
        Self::new(ReactorRegime::Nominal, 0.0, 0.0)
    }

    pub const fn engaged(self) -> bool {
        matches!(self.regime, ReactorRegime::Overdrive)
    }

    pub const fn throttle_ceiling(self) -> f32 {
        self.regime.throttle_ceiling()
    }

    pub fn toggled(self, fusion_equipped: bool, engine_live: bool) -> (Self, bool) {
        match self.regime {
            ReactorRegime::Overdrive => {
                (Self::new(ReactorRegime::Nominal, self.core_heat, self.juice_level), true)
            }
            ReactorRegime::Scram(_) => (self, false),
            ReactorRegime::Nominal => {
                if !fusion_equipped || !engine_live {
                    (self, false)
                } else {
                    (Self::new(ReactorRegime::Overdrive, self.core_heat, self.juice_level), true)
                }
            }
        }
    }

    pub const fn cutoff(self) -> Self {
        match self.regime {
            ReactorRegime::Scram(rem) => Self::new(ReactorRegime::Scram(rem), self.core_heat, self.juice_level),
            ReactorRegime::Nominal | ReactorRegime::Overdrive => {
                Self::new(ReactorRegime::Nominal, self.core_heat, self.juice_level)
            }
        }
    }

    pub fn onset_g(self, crash_couch: bool) -> f32 {
        if crash_couch {
            COUCH_BASE_G + COUCH_JUICE_BONUS_G * self.juice_level
        } else {
            PLAIN_SEAT_G
        }
    }

    pub fn advanced(
        self,
        overload: f32,
        proper_g: f32,
        crash_couch: bool,
        thermal_fins: u32,
        dt: f32,
    ) -> Self {
        let step = dt.max(0.0);
        let load = overload.clamp(0.0, 1.0);
        let fin_factor = 1.0 + (thermal_fins.min(8) as f32) * FIN_COOLING_STEP;
        let (next_regime, next_heat) = match self.regime {
            ReactorRegime::Scram(rem) => {
                let cooled = (self.core_heat - SCRAM_COOL_RATE * fin_factor * step).max(0.0);
                let left = (rem - step).max(0.0);
                let next = if left > 0.0 { ReactorRegime::Scram(left) } else { ReactorRegime::Nominal };
                (next, cooled)
            }
            ReactorRegime::Overdrive if load > 1e-4 => {
                let heated = self.core_heat + (HEAT_RISE_RATE * load / fin_factor) * step;
                if heated >= 1.0 {
                    (ReactorRegime::Scram(SCRAM_DURATION), 1.0)
                } else {
                    (ReactorRegime::Overdrive, heated)
                }
            }
            other => {
                let cooled = (self.core_heat - HEAT_COOL_RATE * fin_factor * step).max(0.0);
                (other, cooled)
            }
        };

        let juice_needed = (matches!(next_regime, ReactorRegime::Overdrive) && load > 1e-4)
            || proper_g > COUCH_BASE_G;
        let next_juice = if crash_couch && juice_needed {
            (self.juice_level + JUICE_RAMP_RATE * step).min(1.0)
        } else {
            (self.juice_level - JUICE_DECAY_RATE * step).max(0.0)
        };
        Self::new(next_regime, next_heat, next_juice)
    }

    pub fn readout(self) -> OverdriveReadout {
        let phase = match self.regime {
            ReactorRegime::Nominal => OverdrivePhase::Nominal,
            ReactorRegime::Overdrive => OverdrivePhase::Overdrive,
            ReactorRegime::Scram(_) => OverdrivePhase::Scram,
        };
        OverdriveReadout::new(phase, self.core_heat, self.juice_level > 0.15)
    }
}

/// `DriveThrottle` decorator bounding any `AdjustableThrottle` by Epstein `ReactorOverdrive` ceiling and SCRAM (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverdriveThrottle<T> {
    origin: T,
    overdrive: ReactorOverdrive,
}

impl<T> OverdriveThrottle<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T, overdrive: ReactorOverdrive) -> Self {
        Self { origin, overdrive }
    }

    pub const fn nominal(origin: T) -> Self {
        Self::new(origin, ReactorOverdrive::nominal())
    }

    pub const fn overdrive_active(&self) -> bool {
        self.overdrive.engaged()
    }

    pub fn onset_g(&self, crash_couch: bool) -> f32 {
        self.overdrive.onset_g(crash_couch)
    }

    pub fn readout(&self) -> OverdriveReadout {
        self.overdrive.readout()
    }
}

impl<T: AdjustableThrottle> OverdriveThrottle<T> {
    pub fn adjusted(self, delta_cmd: f32, dt: f32) -> Self {
        let ceiling = self.overdrive.throttle_ceiling();
        Self::new(self.origin.adjusted(delta_cmd, ceiling, dt), self.overdrive)
    }

    pub fn cutoff(self) -> Self {
        Self::new(self.origin.cutoff(), self.overdrive.cutoff())
    }

    pub fn toggle_overdrive(self, fusion_equipped: bool, engine_live: bool) -> (Self, bool) {
        let (next, changed) = self.overdrive.toggled(fusion_equipped, engine_live);
        let bounded = self.origin.bounded(next.throttle_ceiling());
        (Self::new(bounded, next), changed)
    }

    pub fn advance_thermal(self, proper_g: f32, crash_couch: bool, thermal_fins: u32, dt: f32) -> Self {
        let overload = self.origin.overload_fraction(NOMINAL_CEILING, OVERDRIVE_CEILING);
        let next = self.overdrive.advanced(overload, proper_g, crash_couch, thermal_fins, dt);
        let bounded = self.origin.bounded(next.throttle_ceiling());
        Self::new(bounded, next)
    }
}

impl<T: AdjustableThrottle> DriveThrottle for OverdriveThrottle<T> {
    fn applied(&self, retro_override: f32) -> f32 {
        if retro_override < -0.01 {
            self.origin.applied(retro_override)
        } else {
            self.origin.bounded(self.overdrive.throttle_ceiling()).applied(0.0)
        }
    }
}
