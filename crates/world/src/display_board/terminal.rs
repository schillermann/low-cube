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

/// Aimed control focus on a crane operator desk without `Option` half-born states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeskFocus {
    Idle,
    Aimed(RigJoystick),
}

impl DeskFocus {
    pub fn focused_on(self, stick: RigJoystick) -> bool {
        self == Self::Aimed(stick)
    }
}

/// Optical cone parameters for a crane boom floodlight (`3` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamOptics {
    cos_outer: f32,
    radius: f32,
    intensity: f32,
}

impl BeamOptics {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(cos_outer: f32, radius: f32, intensity: f32) -> Self {
        Self { cos_outer, radius, intensity }
    }

    pub const fn extinguished() -> Self {
        Self::new(-1.0, 0.0, 0.0)
    }

    pub const fn lit(self) -> bool {
        self.radius > 0.05 && self.intensity > 0.001
    }

    pub fn transfer<T>(self, f: impl FnOnce(f32, f32, f32) -> T) -> T {
        f(self.cos_outer, self.radius, self.intensity)
    }
}

/// Directional shipyard floodlight mounted on a crane boom illuminating its docked rocket (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraneBeam {
    origin: Vec3,
    direction: Vec3,
    color: Vec3,
    optics: BeamOptics,
}

impl CraneBeam {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: Vec3, direction: Vec3, color: Vec3, optics: BeamOptics) -> Self {
        Self { origin, direction, color, optics }
    }

    pub const fn extinguished() -> Self {
        Self::new(Vec3::ZERO, Vec3::NEG_Y, Vec3::ZERO, BeamOptics::extinguished())
    }

    pub const fn lit(self) -> bool {
        self.optics.lit()
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        Self::new(self.origin + delta, self.direction, self.color, self.optics)
    }

    pub fn transfer<T>(self, f: impl FnOnce(Vec3, Vec3, Vec3, BeamOptics) -> T) -> T {
        f(self.origin, self.direction, self.color, self.optics)
    }
}

/// Focused control state and clamp readiness displayed on a crane desk terminal (`2` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeskReadout {
    focus: DeskFocus,
    clamp: ClampReadout,
}

impl DeskReadout {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(focus: DeskFocus, clamp: ClampReadout) -> Self {
        Self { focus, clamp }
    }

    pub fn focused_on(self, stick: RigJoystick) -> bool {
        self.focus.focused_on(stick)
    }

    pub fn transfer<T>(self, f: impl FnOnce(DeskFocus, ClampReadout) -> T) -> T {
        f(self.focus, self.clamp)
    }
}

/// Positioned eye-level crane operator display carrying telemetry, focus, and boom floodlights (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraneTerminal {
    screen: CockpitScreen,
    metrics: CraneMetrics,
    readout: DeskReadout,
    beams: [CraneBeam; 2],
}

impl CraneTerminal {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        screen: CockpitScreen,
        metrics: CraneMetrics,
        readout: DeskReadout,
        beams: [CraneBeam; 2],
    ) -> Self {
        Self { screen, metrics, readout, beams }
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        let beams = [self.beams[0].shifted(delta), self.beams[1].shifted(delta)];
        Self::new(self.screen.shifted(delta), self.metrics, self.readout, beams)
    }

    pub fn transfer<T>(self, f: impl FnOnce(CockpitScreen, CraneMetrics, DeskReadout) -> T) -> T {
        f(self.screen, self.metrics, self.readout)
    }

    /// Streams each illuminated boom floodlight into `sink`, skipping extinguished fixtures.
    pub fn visit_lit_beams(self, mut sink: impl FnMut(Vec3, Vec3, Vec3, BeamOptics)) {
        for beam in self.beams {
            if beam.lit() {
                beam.transfer(|origin, direction, color, optics| sink(origin, direction, color, optics));
            }
        }
    }
}

/// Polymorphic read-only display query routed cleanly across planetary faces without proliferating trait methods.
pub enum DisplayQuery<'a> {
    CraneTerminals { eye: Vec3, dir: Vec3, out: &'a mut Vec<CraneTerminal> },
    WallDisplays { center: Vec3, radius: f32, out: &'a mut Vec<WallDisplayBoard> },
    SignAt { anchor: SignAnchor, out: &'a mut Option<SignInscription> },
}
