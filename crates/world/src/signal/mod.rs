mod hatch_motion;

#[cfg(test)]
mod tests;

/// Discrete actuation command applied to a switchable block (`CockpitHatch` or `LaserBeacon`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalCommand {
    Toggle,
    Switch(bool),
    HatchStage(u8),
}

pub use self::hatch_motion::{AirlockDrive, HatchMotion};
