use glam::Vec3;
use crate::{AimedFace, BlockMedium, WorldEarthworks};
use super::SignalCommand;

const HATCH_STEP_SECS: f32 = 0.22;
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

    /// Secondary constructor initiating an opening (`0 -> 8`) or closing (`8 -> 0`) Expanse airlock sequence.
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
        (self.target - pos).length_squared() < 2.0
    }

    pub fn reverse(&mut self) {
        self.goal = if self.goal > 0 { 0 } else { HATCH_OPEN_STAGE };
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

/// Active Expanse plug-pocket airlock actuator cycling `CockpitHatch` panels directly (`1` field).
#[derive(Clone, Debug)]
pub struct AirlockDrive {
    hatches: Vec<HatchMotion>,
}

impl AirlockDrive {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(hatches: Vec<HatchMotion>) -> Self {
        Self { hatches }
    }

    /// Secondary constructor initializing an idle airlock drive.
    pub const fn empty() -> Self {
        Self::new(Vec::new())
    }

    pub fn active_count(&self) -> usize {
        self.hatches.len()
    }

    /// Cycles an aimed `CockpitHatch` via its integrated interior or exterior jamb panel.
    pub fn cycle_at(&mut self, face: AimedFace, world: &mut dyn WorldEarthworks) -> bool {
        if face.medium() != BlockMedium::CockpitHatch {
            return false;
        }
        let target = face.transfer(|face_center, normal, _, _| face_center - normal * AimedFace::HALF_SPAN);
        if let Some(existing) = self.hatches.iter_mut().find(|h| h.matches_target(target)) {
            existing.reverse();
            return true;
        }
        let Some(open) = world.apply_signal_at(target, SignalCommand::Toggle) else {
            return false;
        };
        self.hatches.push(HatchMotion::towards(target, open));
        let first_stage = if open { 1 } else { 7 };
        world
            .apply_signal_at(target, SignalCommand::HatchStage(first_stage))
            .is_some()
    }

    pub fn advance(&mut self, dt: f32) {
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
}
