use glam::Vec3;
use crate::relief::{CockpitScreen, RigJoystick};
use super::{SignAnchor, SignInscription, WallDisplayBoard};

/// Live mechanical telemetry values reported on a shipyard crane's eye-level operator terminal (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraneMetrics {
    hoist_m: f32,
    reach_m: f32,
    slew_deg: i16,
    hoist_on_right: bool,
}

impl CraneMetrics {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(hoist_m: f32, reach_m: f32, slew_deg: i16, hoist_on_right: bool) -> Self {
        Self { hoist_m, reach_m, slew_deg, hoist_on_right }
    }

    pub fn transfer<T>(self, f: impl FnOnce(f32, f32, i16, bool) -> T) -> T {
        f(self.hoist_m, self.reach_m, self.slew_deg, self.hoist_on_right)
    }
}

/// Live docking clamp readiness state displayed along the bottom strip of a crane operator terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClampReadout {
    Docked,
    TargetInRange,
    NoTarget,
}

/// Positioned eye-level crane operator display carrying live telemetry and aimed-control focus (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraneTerminal {
    screen: CockpitScreen,
    metrics: CraneMetrics,
    active: Option<RigJoystick>,
    clamp: ClampReadout,
}

impl CraneTerminal {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        screen: CockpitScreen,
        metrics: CraneMetrics,
        active: Option<RigJoystick>,
        clamp: ClampReadout,
    ) -> Self {
        Self { screen, metrics, active, clamp }
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        Self::new(self.screen.shifted(delta), self.metrics, self.active, self.clamp)
    }

    pub fn transfer<T>(self, f: impl FnOnce(CockpitScreen, CraneMetrics, Option<RigJoystick>, ClampReadout) -> T) -> T {
        f(self.screen, self.metrics, self.active, self.clamp)
    }
}

/// Polymorphic read-only display query routed cleanly across planetary faces without proliferating trait methods.
pub enum DisplayQuery<'a> {
    CraneTerminals { eye: Vec3, dir: Vec3, out: &'a mut Vec<CraneTerminal> },
    WallDisplays { center: Vec3, radius: f32, out: &'a mut Vec<WallDisplayBoard> },
    SignAt { anchor: SignAnchor, out: &'a mut Option<SignInscription> },
}
