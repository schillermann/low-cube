use glam::Vec3;

const EARTH_GRAVITY: f32 = 9.81;
const PINNED_G_LOAD: f32 = 4.5;
const NO_LEAP_G_LOAD: f32 = 2.0;
const BASE_DECK_LEAP: f32 = 3.2;

/// Immutable G-load encumbrance scaling deck stride and vertical leap under thrust or spin gravity (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct HighGBurden {
    g_load: f32,
}

impl HighGBurden {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(g_load: f32) -> Self {
        Self { g_load }
    }

    /// Secondary constructor converting apparent deck acceleration (`m/s^2`) into Earth-G multiples.
    pub(super) fn from_accel(accel_mps2: f32) -> Self {
        Self::new((accel_mps2 / EARTH_GRAVITY).max(0.0))
    }

    /// Scales tangential walking stride progressively downward above `1 G` until pinned flat at `>= 4.5 G`.
    pub(super) fn burden_stride(self, stride: Vec3) -> Vec3 {
        if self.g_load <= 1.0 {
            return stride;
        }
        if self.g_load >= PINNED_G_LOAD {
            return Vec3::ZERO;
        }
        let headroom = ((PINNED_G_LOAD - self.g_load) / (PINNED_G_LOAD - 1.0)).clamp(0.0, 1.0);
        let factor = (1.0 / self.g_load).powf(1.15) * headroom.sqrt();
        stride * factor
    }

    /// Evaluates upward leap velocity (`m/s`), weakening sharply above `1 G` and vanishing at `>= 2 G`.
    pub(super) fn leap_impulse(self) -> f32 {
        if self.g_load >= NO_LEAP_G_LOAD {
            return 0.0;
        }
        if self.g_load <= 1.0 {
            return BASE_DECK_LEAP * self.g_load.sqrt().clamp(0.55, 1.0);
        }
        let margin = (NO_LEAP_G_LOAD - self.g_load).clamp(0.0, 1.0);
        BASE_DECK_LEAP * margin.powf(1.5)
    }
}
