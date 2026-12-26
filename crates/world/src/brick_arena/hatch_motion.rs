use crate::block::{BlockMedium, HatchPose};
use super::arena::BrickArena;
use super::atom::RawAtom;
use super::brick::BrickCell;
use super::coord::CellCoord;
use super::inertia::{BrickVolume, InertialBricks};

const HATCH_STEP_SECS: f32 = 0.22;
const HATCH_OPEN_STAGE: u8 = 8;

/// Local-grid Expanse airlock hatch sequence (`0` = sealed, `1..=3` = retract, `4..=8` = slide, `4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ActuatedHatch {
    coord: CellCoord,
    current: u8,
    goal: u8,
    accum: f32,
}

impl ActuatedHatch {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(coord: CellCoord, current: u8, goal: u8, accum: f32) -> Self {
        Self { coord, current, goal, accum }
    }

    pub const fn targets(self, coord: CellCoord) -> bool {
        self.coord.planar().0 == coord.planar().0
            && self.coord.planar().1 == coord.planar().1
            && self.coord.layer_w() == coord.layer_w()
    }

    pub const fn finished(self) -> bool {
        self.current == self.goal
    }

    pub fn reverse(&mut self) -> (u8, bool) {
        self.goal = if self.goal > 0 { 0 } else { HATCH_OPEN_STAGE };
        self.accum = 0.0;
        if self.current < self.goal {
            self.current += 1;
        } else if self.current > self.goal {
            self.current -= 1;
        }
        (self.current, self.goal > 0)
    }

    fn advance_stage(&mut self, dt: f32) -> Option<u8> {
        if self.current == self.goal {
            return None;
        }
        self.accum += dt.max(0.0);
        let mut moved = false;
        while self.current != self.goal && self.accum >= HATCH_STEP_SECS {
            self.accum -= HATCH_STEP_SECS;
            if self.current < self.goal {
                self.current += 1;
            } else {
                self.current -= 1;
            }
            moved = true;
        }
        moved.then_some(self.current)
    }

    pub fn step_brick(&mut self, dt: f32, bricks: &mut InertialBricks<BrickArena>) -> Option<CellCoord> {
        let stage = self.advance_stage(dt)?;
        let BrickCell::RawAtom(mut atom) = bricks.cell_at(self.coord) else {
            self.current = self.goal;
            return None;
        };
        let updated = atom.map_molded_archetype(|medium, archetype| {
            if medium != BlockMedium::CockpitHatch {
                return None;
            }
            Some(HatchPose::from_code(archetype.code()).at_stage(stage).archetype())
        });
        if updated {
            let _ = bricks.place_atom(self.coord, atom);
            Some(self.coord)
        } else {
            self.current = self.goal;
            None
        }
    }
}

/// Active local-`CellCoord` airlock hatch sequences owned directly by a `BrickStructure` (`1` field).
#[derive(Clone, Debug)]
pub struct ActiveHatches {
    entries: Vec<ActuatedHatch>,
}

impl ActiveHatches {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(entries: Vec<ActuatedHatch>) -> Self {
        Self { entries }
    }

    pub const fn empty() -> Self {
        Self::new(Vec::new())
    }

    pub fn active(&self) -> bool {
        !self.entries.is_empty()
    }

    pub fn cancel(&mut self, coord: CellCoord) {
        self.entries.retain(|h| !h.targets(coord));
    }

    pub fn toggle(&mut self, coord: CellCoord, atom: &mut RawAtom) -> Option<bool> {
        let mut pose_opt = None;
        atom.map_molded_archetype(|medium, archetype| {
            if medium == BlockMedium::CockpitHatch {
                pose_opt = Some(HatchPose::from_code(archetype.code()));
            }
            None
        });
        let pose = pose_opt?;
        let (next_stage, opening) = if let Some(existing) = self.entries.iter_mut().find(|h| h.targets(coord)) {
            existing.reverse()
        } else {
            let opening = !pose.passable();
            let goal = if opening { HATCH_OPEN_STAGE } else { 0 };
            let first = if opening { 1 } else { HATCH_OPEN_STAGE - 1 };
            self.entries.push(ActuatedHatch::new(coord, first, goal, 0.0));
            (first, opening)
        };
        self.entries.retain(|h| !h.finished());
        let _ = atom.map_molded_archetype(|_, archetype| {
            Some(HatchPose::from_code(archetype.code()).at_stage(next_stage).archetype())
        });
        Some(opening)
    }

    pub fn step(
        &mut self,
        dt: f32,
        bricks: &mut InertialBricks<BrickArena>,
        mut on_changed: impl FnMut(CellCoord),
    ) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        let step_dt = dt.max(0.0);
        let mut changed = false;
        for hatch in &mut self.entries {
            if let Some(coord) = hatch.step_brick(step_dt, bricks) {
                on_changed(coord);
                changed = true;
            }
        }
        self.entries.retain(|h| !h.finished());
        changed
    }
}
