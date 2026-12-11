use crate::block::{BlockMedium, GridCell, HatchAperture, MoldArchetype};
use crate::signal::SignalCommand;
use super::{BrickArena, BrickCell, CellCoord, RawAtom};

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

/// Zero-allocation scanner resolving `CockpitHatch` jamb/panel ray hits and anchor cells (`2` fields).
pub(super) struct HatchAnchorScan<'a> {
    bricks: &'a BrickArena,
    datum: f32,
}

impl<'a> HatchAnchorScan<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(bricks: &'a BrickArena, datum: f32) -> Self {
        Self { bricks, datum }
    }

    pub(super) fn ray_layer_top(&self, cu: i32, cv: i32, u: f32, v: f32, ray_elev: f32) -> Option<f32> {
        for (nu, nv) in [(cu, cv), (cu - 1, cv), (cu + 1, cv), (cu, cv - 1), (cu, cv + 1)] {
            if !self.bricks.column_present(nu, nv) {
                continue;
            }
            if let Some(top) = self.bricks.find_in_column_rev(nu, nv, |coord, bcell| {
                let BrickCell::RawAtom(atom) = bcell else { return None };
                if atom.medium() != BlockMedium::CockpitHatch {
                    return None;
                }
                let floor = coord.floor_elev(self.datum);
                let open = atom.stamp()[0] == 1 || atom.stamp()[0] >= 6;
                HatchAperture::around(GridCell::new(nu, nv), floor, atom.heading())
                    .ray_layer_top(u, v, ray_elev, open)
            }) {
                return Some(top);
            }
        }
        None
    }

    pub(super) fn anchor_at_layer(&self, cu: i32, cv: i32, layer_elev: f32) -> Option<CellCoord> {
        for (nu, nv) in [(cu, cv), (cu - 1, cv), (cu + 1, cv), (cu, cv - 1), (cu, cv + 1)] {
            if !self.bricks.column_present(nu, nv) {
                continue;
            }
            if let Some(found) = self.bricks.find_in_column_rev(nu, nv, |coord, bcell| {
                let BrickCell::RawAtom(atom) = bcell else { return None };
                if atom.medium() != BlockMedium::CockpitHatch {
                    return None;
                }
                let floor = coord.floor_elev(self.datum);
                HatchAperture::around(GridCell::new(nu, nv), floor, atom.heading())
                    .covers_cell((nu, nv), (cu, cv), layer_elev)
                    .then_some(coord)
            }) {
                return Some(found);
            }
        }
        None
    }
}
