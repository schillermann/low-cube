use crate::block::{BlockMedium, MoldArchetype};
use crate::signal::SignalCommand;
use super::RawAtom;

/// Focused collaborator applying wireless `SignalCommand`s to a mutable `RawAtom` (`1` field).
pub struct AtomSignal<'a> {
    atom: &'a mut RawAtom,
}

impl<'a> AtomSignal<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(atom: &'a mut RawAtom) -> Self {
        Self { atom }
    }

    /// Applies a `SignalCommand` (`Toggle`, `Switch`, or `HatchStage`) to a switchable block.
    pub fn apply(mut self, command: SignalCommand) -> Option<bool> {
        match command {
            SignalCommand::Toggle => self.switch_signal(None),
            SignalCommand::Switch(active) => self.switch_signal(Some(active)),
            SignalCommand::HatchStage(stage) => self.advance_hatch_stage(stage).then_some(stage >= 5),
        }
    }

    fn switch_signal(&mut self, target: Option<bool>) -> Option<bool> {
        let mut resolved = None;
        self.atom.map_molded_archetype(|medium, archetype| {
            if !medium.switchable_target() {
                return None;
            }
            let inverted = medium == BlockMedium::LaserBeacon;
            let current = if medium == BlockMedium::CockpitHatch {
                archetype.code() == 1 || archetype.code() >= 6
            } else {
                (archetype.code() % 2 == 1) ^ inverted
            };
            let next = target.unwrap_or(!current);
            resolved = Some(next);
            let code = if medium == BlockMedium::CockpitHatch {
                if next { 8 } else { 0 }
            } else if medium == BlockMedium::SignalButton {
                ((archetype.code() / 2) % 3) * 2 + u8::from(next)
            } else {
                u8::from(next ^ inverted)
            };
            Some(MoldArchetype::from_code(code))
        });
        resolved
    }

    fn advance_hatch_stage(&mut self, stage: u8) -> bool {
        self.atom.map_molded_archetype(|medium, _| {
            if medium != BlockMedium::CockpitHatch {
                return None;
            }
            let code = match stage {
                0 => 0,
                1..=7 => stage + 1,
                _ => 8,
            };
            Some(MoldArchetype::from_code(code))
        })
    }
}
