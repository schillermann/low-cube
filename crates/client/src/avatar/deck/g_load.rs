use glam::Vec3;

const EARTH_GRAVITY: f32 = 9.81;
const PINNED_G_LOAD: f32 = 4.5;
const VEST_PINNED_G_LOAD: f32 = 6.5;
const NO_LEAP_G_LOAD: f32 = 2.0;
const VEST_NO_LEAP_G_LOAD: f32 = 3.0;
const BASE_DECK_LEAP: f32 = 3.2;

/// Immutable G-load encumbrance scaling deck stride and vertical leap under thrust or spin gravity (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct HighGBurden {
    g_load: f32,
    g_vest: bool,
}

impl HighGBurden {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(g_load: f32, g_vest: bool) -> Self {
        Self { g_load, g_vest }
    }

    /// Secondary constructor converting apparent deck acceleration (`m/s^2`) into Earth-G multiples with vest support.
    pub(super) fn from_accel(accel_mps2: f32, g_vest: bool) -> Self {
        Self::new((accel_mps2 / EARTH_GRAVITY).max(0.0), g_vest)
    }

    /// Scales tangential walking stride progressively downward above `1 G` until pinned flat (`4.5 G`, or `6.5 G` with vest).
    pub(super) fn burden_stride(self, stride: Vec3) -> Vec3 {
        if self.g_load <= 1.0 {
            return stride;
        }
        let pinned = if self.g_vest { VEST_PINNED_G_LOAD } else { PINNED_G_LOAD };
        if self.g_load >= pinned {
            return Vec3::ZERO;
        }
        let effective_g = if self.g_vest { 1.0 + (self.g_load - 1.0) * 0.72 } else { self.g_load };
        let headroom = ((pinned - self.g_load) / (pinned - 1.0)).clamp(0.0, 1.0);
        let factor = (1.0 / effective_g).powf(1.15) * headroom.sqrt();
        stride * factor
    }

    /// Evaluates upward leap velocity (`m/s`), weakening sharply above `1 G` and vanishing at `2 G` (`3 G` with vest).
    pub(super) fn leap_impulse(self) -> f32 {
        let no_leap = if self.g_vest { VEST_NO_LEAP_G_LOAD } else { NO_LEAP_G_LOAD };
        if self.g_load >= no_leap {
            return 0.0;
        }
        if self.g_load <= 1.0 {
            return BASE_DECK_LEAP * self.g_load.sqrt().clamp(0.55, 1.0);
        }
        let margin = ((no_leap - self.g_load) / (no_leap - 1.0)).clamp(0.0, 1.0);
        BASE_DECK_LEAP * margin.powf(1.5)
    }
}
