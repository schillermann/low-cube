use glam::Vec3;
use crate::{MeshTarget, WorldEarthworks};
use super::visuals::{RadioWave, SignalProjection};
use super::{RadioChannel, RadioPulse, SignalCommand};

const HATCH_STEP_SECS: f32 = 0.085;
const HATCH_OPEN_STAGE: u8 = 8;

/// Animated 2-phase Expanse plug-pocket `CockpitHatch` motion (`0` = sealed, `1..=3` = inward retract, `4..=8` = lateral slide, `4` fields).
#[derive(Clone, Copy, Debug)]
pub struct HatchMotion {
    target: Vec3,
    current: u8,
    goal: u8,
    accum: f32,
}

impl HatchMotion {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(target: Vec3, current: u8, goal: u8, accum: f32) -> Self {
        Self { target, current, goal, accum }
    }

    /// Secondary constructor initiating an opening (`0 -> 8`) or closing (`8 -> 0`) Expanse hatch sequence.
    pub const fn towards(target: Vec3, open: bool) -> Self {
        if open {
            Self::new(target, 0, HATCH_OPEN_STAGE, HATCH_STEP_SECS)
        } else {
            Self::new(target, HATCH_OPEN_STAGE, 0, HATCH_STEP_SECS)
        }
    }

    pub fn advance(&mut self, dt: f32) {
        self.accum += dt.max(0.0);
    }

    pub fn matches_target(&self, pos: Vec3) -> bool {
        (self.target - pos).length_squared() < 0.04
    }

    pub fn redirect(&mut self, open: bool) {
        self.goal = if open { HATCH_OPEN_STAGE } else { 0 };
        self.accum = HATCH_STEP_SECS;
    }

    pub fn finished(&self) -> bool {
        self.current == self.goal
    }

    pub fn step_world(&mut self, world: &mut dyn WorldEarthworks) -> bool {
        if self.current == self.goal || self.accum < HATCH_STEP_SECS {
            return false;
        }
        self.accum -= HATCH_STEP_SECS;
        if self.current < self.goal {
            self.current += 1;
        } else {
            self.current -= 1;
        }
        world
            .apply_signal_at(self.target, SignalCommand::HatchStage(self.current))
            .is_some()
    }
}

/// Combined active wireless radio ping waves and animated Expanse plug-pocket hatches (`2` fields).
#[derive(Clone, Debug)]
pub struct SignalMotion {
    pulses: Vec<RadioPulse>,
    hatches: Vec<HatchMotion>,
}

impl SignalMotion {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pulses: Vec<RadioPulse>, hatches: Vec<HatchMotion>) -> Self {
        Self { pulses, hatches }
    }

    pub const fn empty() -> Self {
        Self::new(Vec::new(), Vec::new())
    }

    pub fn pulse_count(&self) -> usize {
        self.pulses.len()
    }

    pub fn hatch_motion_count(&self) -> usize {
        self.hatches.len()
    }

    pub fn launch_pulse(&mut self, origin: Vec3, destination: Vec3, channel: RadioChannel) {
        self.pulses.push(RadioPulse::launched(origin, destination, channel));
    }

    pub fn schedule_hatch(&mut self, target: Vec3, open: bool) {
        if let Some(existing) = self.hatches.iter_mut().find(|h| h.matches_target(target)) {
            existing.redirect(open);
        } else {
            self.hatches.push(HatchMotion::towards(target, open));
        }
    }

    pub fn advance(&mut self, dt: f32) {
        for pulse in &mut self.pulses {
            pulse.advance(dt);
        }
        self.pulses.retain(|pulse| !pulse.finished());
        for hatch in &mut self.hatches {
            hatch.advance(dt);
        }
    }

    pub fn step_world(&mut self, world: &mut dyn WorldEarthworks) -> bool {
        let mut changed = false;
        for hatch in &mut self.hatches {
            if hatch.step_world(world) {
                changed = true;
            }
        }
        self.hatches.retain(|hatch| !hatch.finished());
        changed
    }

    pub fn emit_pulses(&self, target: &mut dyn MeshTarget) {
        for pulse in &self.pulses {
            RadioWave::new(*pulse).project(target);
        }
    }
}
