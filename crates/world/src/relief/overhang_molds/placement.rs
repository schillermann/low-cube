use crate::block::{BlockMedium, CardinalTurn, GridCell};
use crate::brick_arena::{CellCoord, ModuleSpec, RawAtom};
use crate::grid_body::{GridBody, GridFleet};
use super::super::cantilever_rig::{RigPlacement, RigRegistry};
use super::super::molded_structure::MoldedStructure;
use super::super::natural_strata::NaturalStrata;
use super::super::shaft_excavation::ShaftExcavation;
use super::super::turf_scars::TurfScars;
use super::blueprints::BlueprintSite;
use super::MAX_STACK_ELEVATION;

const BLOCK_STEP: f32 = GridCell::SPAN;

/// Collaborator routing atom/module placement and layer removal across `GridBody`s (`4` fields).
pub(super) struct MoldStack<'a> {
    crust_body: &'a mut GridBody,
    fleet: &'a GridFleet,
    rigs: &'a mut RigRegistry,
    scars: &'a mut TurfScars,
}

impl<'a> MoldStack<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(
        crust_body: &'a mut GridBody,
        fleet: &'a GridFleet,
        rigs: &'a mut RigRegistry,
        scars: &'a mut TurfScars,
    ) -> Self {
        Self { crust_body, fleet, rigs, scars }
    }

    pub(super) fn remove_layer(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        u: i32,
        v: i32,
        layer_elev: f32,
    ) -> Option<BlockMedium> {
        if let Some(med) = self.rigs.remove_craft_layer(u, v, layer_elev) {
            self.scars.clear_stage(u, v);
            return Some(med);
        }
        if self.rigs.pack_up(strata, shafts, (u, v, layer_elev), self.crust_body, self.scars) {
            self.scars.clear_stage(u, v);
            return Some(BlockMedium::CantileverRig);
        }
        let ground_top = (shafts.elevation_at(strata, u, v) as f32) * BLOCK_STEP;
        self.crust_body.crust_mut().remove_layer((u, v), (layer_elev, ground_top), self.scars)
    }

    pub(super) fn stack_atom(
        self,
        (u, v): (i32, i32),
        (ground_top, raw_floor): (f32, f32),
        sub: bool,
        atom: RawAtom,
    ) -> bool {
        if atom.medium() == BlockMedium::VehicleBlueprint {
            return false;
        }
        if atom.medium() == BlockMedium::CantileverRig {
            let r = super::super::cantilever_rig::PLINTH_CELL_RADIUS;
            let overlaps_rig = (-r..=r).any(|dv| {
                (-r..=r).any(|du| self.rigs.covers_ground_at(u + du, v + dv, ground_top))
            });
            if overlaps_rig {
                return false;
            }
            self.rigs.deploy(u, v, ground_top);
            self.scars.clear_stage(u, v);
            return true;
        }
        if let Some(spec) = ModuleSpec::from_medium_turn(atom.medium(), CardinalTurn::from_code(atom.heading().code())) {
            return self.stack_module((u, v), (ground_top, raw_floor), sub, spec);
        }
        match self.rigs.resolve_placement(u, v, ground_top, sub, raw_floor) {
            RigPlacement::BlockedMast => false,
            RigPlacement::MountFirst { mast, cell, floor_elev } => {
                self.rigs.place_on_rig(mast, cell, floor_elev, atom);
                self.scars.clear_stage(cell.0, cell.1);
                true
            }
            RigPlacement::AttachCraft { mast, cell, floor_elev } => {
                if floor_elev >= MAX_STACK_ELEVATION {
                    return false;
                }
                self.rigs.place_on_rig(mast, cell, floor_elev, atom);
                self.scars.clear_stage(cell.0, cell.1);
                true
            }
            RigPlacement::WorldCube => {
                if atom.medium().indestructible() {
                    self.crust_body.crust_mut().stack_bare((u, v), (raw_floor, ground_top), sub, atom, self.scars);
                    return true;
                }
                let site = BlueprintSite::new(self.rigs, self.fleet);
                let Some(next_floor) = site.resolve_world_floor(self.crust_body, (u, v), (ground_top, raw_floor), sub) else {
                    return false;
                };
                self.crust_body.crust_mut().stack_bare((u, v), (next_floor, ground_top), sub, atom, self.scars);
                self.scars.clear_stage(u, v);
                true
            }
        }
    }

    pub(super) fn stack_module(
        self,
        (u, v): (i32, i32),
        (ground_top, raw_floor): (f32, f32),
        sub: bool,
        spec: ModuleSpec,
    ) -> bool {
        match self.rigs.resolve_placement(u, v, ground_top, sub, raw_floor) {
            RigPlacement::BlockedMast => false,
            RigPlacement::MountFirst { mast, cell, floor_elev }
            | RigPlacement::AttachCraft { mast, cell, floor_elev } => {
                if floor_elev >= MAX_STACK_ELEVATION {
                    return false;
                }
                let ok = self.rigs.place_module_on_rig(mast, cell, floor_elev, spec);
                if ok {
                    self.scars.clear_stage(cell.0, cell.1);
                }
                ok
            }
            RigPlacement::WorldCube => {
                let site = BlueprintSite::new(self.rigs, self.fleet);
                let Some(next_floor) = site.resolve_world_floor(self.crust_body, (u, v), (ground_top, raw_floor), sub) else {
                    return false;
                };
                if spec.medium() == BlockMedium::DockingRing
                    && !sub
                    && (next_floor - ground_top).abs() <= 0.05
                    && !self.touches_crust(u, v, next_floor)
                    && self.rigs.deploy_magnetic_flange(u, v, ground_top, spec)
                {
                    self.scars.clear_stage(u, v);
                    return true;
                }
                let anchor = CellCoord::from_floor(u, v, next_floor, 0.0);
                self.crust_body.crust_mut().place_module(anchor, spec, ground_top, self.scars)
            }
        }
    }

    fn touches_crust(&self, u: i32, v: i32, floor_elev: f32) -> bool {
        [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().any(|(du, dv)| {
            self.crust_body.layer_occupied_at(u + du, v + dv, floor_elev + 0.25)
                || self.crust_body.layer_occupied_at(u + du, v + dv, floor_elev - 0.25)
        })
    }
}

impl super::OverhangMolds {
    pub fn adjust_rig_joystick(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &crate::frame::SurfaceFrame,
        eye: glam::Vec3,
        dir: glam::Vec3,
        delta_steps: i32,
    ) -> Option<(i32, i32)> {
        let (mast, stick) = {
            let sight = super::crane_dock::DeskSightLine::from_molds(self, strata, shafts, frame, eye);
            self.rigs.nearest_desk_hit(&self.fleet, frame, eye, dir, &sight)?
        };
        self.rigs.adjust_joystick_at(strata, shafts, mast, stick, delta_steps)
    }
}
