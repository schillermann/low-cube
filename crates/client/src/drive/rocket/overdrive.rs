const OVERDRIVE_SCALE: f32 = 1.50;
const HEAT_RISE_RATE: f32 = 0.095;
const HEAT_COOL_RATE: f32 = 0.12;
const SCRAM_COOL_RATE: f32 = 0.22;
const SCRAM_DURATION: f32 = 4.0;
const JUICE_RAMP_RATE: f32 = 2.20;
const JUICE_DECAY_RATE: f32 = 0.35;
const COUCH_BASE_G: f32 = 8.5;
const COUCH_JUICE_BONUS_G: f32 = 5.0;
const PLAIN_SEAT_G: f32 = 4.0;

/// Focused 1-method contract for composable spacecraft throttle levers and overdrive decorators.
pub trait DriveThrottle {
    fn applied(&self, retro_override: f32) -> f32;
}

/// Polymorphic HUD phase of the Epstein reactor safety limiter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverdrivePhase {
    Nominal,
    Overdrive,
    Scram,
}

impl OverdrivePhase {
    pub const fn throttle_scale(self) -> f32 {
        match self {
            Self::Nominal => 1.0,
            Self::Overdrive => OVERDRIVE_SCALE,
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

    pub const fn nominal() -> Self {
        Self::new(OverdrivePhase::Nominal, 0.0, false)
    }

    /// Transfers `(phase, core_heat, juice_active)` to HUD arc decorators without getters.
    pub fn transfer<R>(self, f: impl FnOnce(OverdrivePhase, f32, bool) -> R) -> R {
        f(self.phase, self.core_heat, self.juice_active)
    }
}

/// Polymorphic internal reactor regime preventing impossible `(engaged && scrammed)` states.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ReactorRegime {
    Nominal,
    Overdrive,
    Scram(f32),
}

/// Immutable Epstein-drive safety-override state governing core heat, thermal SCRAM, and Crash-Couch Juice (`3` fields).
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

    pub fn shape_throttle(self, forward_lever: f32) -> f32 {
        match self.regime {
            ReactorRegime::Scram(_) => 0.0,
            ReactorRegime::Overdrive => (forward_lever * OVERDRIVE_SCALE).clamp(0.0, OVERDRIVE_SCALE),
            ReactorRegime::Nominal => forward_lever.clamp(0.0, 1.0),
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
        burning: bool,
        crash_couch: bool,
        thermal_fins: u32,
        dt: f32,
    ) -> Self {
        let step = dt.max(0.0);
        let fin_factor = 1.0 + (thermal_fins.min(8) as f32) * 0.15;
        let (next_regime, next_heat) = match self.regime {
            ReactorRegime::Scram(rem) => {
                let cooled = (self.core_heat - SCRAM_COOL_RATE * fin_factor * step).max(0.0);
                let left = (rem - step).max(0.0);
                let next = if left > 0.0 { ReactorRegime::Scram(left) } else { ReactorRegime::Nominal };
                (next, cooled)
            }
            ReactorRegime::Overdrive if burning => {
                let heated = self.core_heat + (HEAT_RISE_RATE / fin_factor) * step;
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

        let next_juice = if matches!(next_regime, ReactorRegime::Overdrive) && burning && crash_couch {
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

/// `DriveThrottle` decorator layering Epstein `ReactorOverdrive`, thermal SCRAM, and Juice over any throttle origin (`2` fields).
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

    pub fn map_origin(self, f: impl FnOnce(T) -> T) -> Self {
        Self::new(f(self.origin), self.overdrive)
    }

    pub fn cutoff_with(self, f: impl FnOnce(T) -> T) -> Self {
        Self::new(f(self.origin), self.overdrive.cutoff())
    }

    pub fn toggle_overdrive(self, fusion_equipped: bool, engine_live: bool) -> (Self, bool) {
        let (next, changed) = self.overdrive.toggled(fusion_equipped, engine_live);
        (Self::new(self.origin, next), changed)
    }
}

impl<T: DriveThrottle> OverdriveThrottle<T> {
    pub fn advance_thermal(self, crash_couch: bool, thermal_fins: u32, dt: f32) -> Self {
        let burning = self.origin.applied(0.0) > 0.15;
        let next = self.overdrive.advanced(burning, crash_couch, thermal_fins, dt);
        Self::new(self.origin, next)
    }
}

impl<T: DriveThrottle> DriveThrottle for OverdriveThrottle<T> {
    fn applied(&self, retro_override: f32) -> f32 {
        if retro_override < -0.01 {
            self.origin.applied(retro_override)
        } else {
            self.overdrive.shape_throttle(self.origin.applied(0.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DriveThrottle, OverdriveThrottle, ReactorOverdrive};
    use super::super::throttle::ThrottleLever;

    #[test]
    fn toggle_requires_fusion_drive_and_live_engine() {
        let (state, ok) = ReactorOverdrive::nominal().toggled(false, true);
        assert!(!ok && !state.engaged());
        let (state, ok) = ReactorOverdrive::nominal().toggled(true, false);
        assert!(!ok && !state.engaged());
        let (decorated, ok) = OverdriveThrottle::nominal(ThrottleLever::new(1.0)).toggle_overdrive(true, true);
        assert!(ok && decorated.overdrive_active());
        assert!((decorated.applied(0.0) - 1.50).abs() < 1e-4);
        assert!((decorated.applied(-1.0) + 1.0).abs() < 1e-4);
    }

    #[test]
    fn crash_couch_juice_raises_g_onset_while_plain_seat_stays_at_four_g() {
        let (mut state, _) = ReactorOverdrive::nominal().toggled(true, true);
        for _ in 0..30 {
            state = state.advanced(true, true, 0, 0.05);
        }
        assert!(state.onset_g(true) > 13.0);
        assert!((state.onset_g(false) - 4.0).abs() < 1e-4);
    }

    #[test]
    fn thermal_fins_extend_overdrive_duration_and_overheat_triggers_scram() {
        let (mut bare, _) = OverdriveThrottle::nominal(ThrottleLever::new(1.0)).toggle_overdrive(true, true);
        let (mut finned, _) = OverdriveThrottle::nominal(ThrottleLever::new(1.0)).toggle_overdrive(true, true);
        for _ in 0..120 {
            bare = bare.advance_thermal(true, 0, 0.1);
            finned = finned.advance_thermal(true, 6, 0.1);
        }
        assert!(!bare.overdrive_active() && (bare.applied(0.0) - 0.0).abs() < 1e-4);
        assert!(finned.overdrive_active() && (finned.applied(0.0) - 1.50).abs() < 1e-4);
    }
}
