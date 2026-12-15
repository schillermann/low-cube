use crate::block::{BlockMedium, GridCell, HatchAperture, HatchPose, MoldArchetype};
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
            if medium == BlockMedium::CockpitHatch {
                let pose = HatchPose::from_code(archetype.code());
                let next = target.unwrap_or(!pose.passable());
                resolved = Some(next);
                return Some(pose.with_open(next).archetype());
            }
            let inverted = medium == BlockMedium::LaserBeacon;
            let current = (archetype.code() % 2 == 1) ^ inverted;
            let next = target.unwrap_or(!current);
            resolved = Some(next);
            Some(MoldArchetype::from_code(u8::from(next ^ inverted)))
        });
        resolved
    }

    fn advance_hatch_stage(&mut self, stage: u8) -> bool {
        self.atom.map_molded_archetype(|medium, archetype| {
            if medium != BlockMedium::CockpitHatch {
                return None;
            }
            Some(HatchPose::from_code(archetype.code()).at_stage(stage).archetype())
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
                let open = HatchPose::from_code(atom.stamp()[0]).passable();
                HatchAperture::around(GridCell::new(nu, nv), floor, atom.heading())
                    .ray_layer_top(u, v, ray_elev, open)
            }) {
                return Some(top);
            }
        }
        None
    }

    pub(super) fn anchor_at_layer(&self, cu: i32, cv: i32, layer_elev: f32) -> Option<CellCoord> {
        self.scan_anchor(cu, cv, |aperture, anchor| aperture.covers_cell(anchor, (cu, cv), layer_elev))
    }

    pub(super) fn panel_anchor_at_layer(&self, cu: i32, cv: i32, layer_elev: f32) -> Option<CellCoord> {
        self.scan_anchor(cu, cv, |aperture, anchor| aperture.panel_cell(anchor, (cu, cv), layer_elev))
    }

    fn scan_anchor(
        &self, cu: i32, cv: i32, matches: impl Fn(&HatchAperture, (i32, i32)) -> bool,
    ) -> Option<CellCoord> {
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
                let aperture = HatchAperture::around(GridCell::new(nu, nv), floor, atom.heading());
                matches(&aperture, (nu, nv)).then_some(coord)
            }) {
                return Some(found);
            }
        }
        None
    }
}
