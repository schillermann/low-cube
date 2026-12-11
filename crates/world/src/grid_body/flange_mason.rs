use crate::block::{BlockMedium, GridCell};
use crate::brick_arena::{BrickStructure, CellCoord, ModuleSpec, RawAtom};
use crate::frame::SurfaceFrame;
use crate::relief::{
    CraftCluster, MoldedStructure, NaturalStrata, RigArm, ShaftExcavation, SurfaceSightRay,
    TurfScars, VehicleAssembly,
};

const BLOCK_STEP: f32 = GridCell::SPAN;
const MAX_HOIST_STEPS: i32 = 8;

/// Mutable magnetic assembly flange mason over a `MagneticFlange` `GridBody` (`2` fields).
pub struct FlangeMason<'a> {
    grid: &'a mut BrickStructure,
    arm: &'a mut RigArm,
}

impl<'a> FlangeMason<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(grid: &'a mut BrickStructure, arm: &'a mut RigArm) -> Self {
        Self { grid, arm }
    }

    pub fn place_block(&mut self, mast: (i32, i32), cell: (i32, i32), floor_elev: f32, atom: RawAtom) -> Option<(i32, i32)> {
        let relocated = self.arm.retract_for_placed_block(mast.0, mast.1, cell.0, cell.1, floor_elev);
        let mut cluster = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        cluster.insert(cell.0, cell.1, floor_elev, atom);
        *self.grid = cluster.into_structure();
        relocated
    }

    pub fn place_module(
        &mut self,
        mast: (i32, i32),
        cell: (i32, i32),
        floor_elev: f32,
        spec: ModuleSpec,
    ) -> Option<(bool, Option<(i32, i32)>)> {
        let anchor = CellCoord::from_floor(cell.0, cell.1, floor_elev, self.grid.datum());
        if !self.grid.place_module_at(anchor, spec) {
            return Some((false, None));
        }
        let relocated = self.arm.retract_for_placed_block(mast.0, mast.1, cell.0, cell.1, floor_elev);
        Some((true, relocated))
    }

    pub fn remove_layer(&mut self, mast: (i32, i32), u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        let removed = self.grid.remove_at(u, v, layer_elev).and_then(|(s, _)| s.medium())?;
        if self.grid.vacant() {
            self.arm.reset_reach();
        } else {
            let hoist_z = self.arm.hoist_elevation();
            let cluster = CraftCluster::new(self.grid.clone());
            self.arm.advance_toward_craft(mast.0, mast.1, |cu, cv| {
                cluster.occupies_claw((cu, cv), hoist_z) || cluster.present_at(cu, cv)
            });
        }
        Some(removed)
    }

    pub fn adjust(
        &mut self,
        mast: (i32, i32),
        delta_steps: i32,
        rotate_quarter: bool,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> bool {
        if self.grid.vacant() {
            return false;
        }
        if delta_steps != 0 {
            let raw_dz = self.arm.clamped_step_delta(delta_steps);
            let cluster = CraftCluster::new(self.grid.clone());
            let dz = cluster.clamped_vertical_delta(raw_dz, ground_fn);
            if dz.abs() < 1e-4 {
                return false;
            }
            self.arm.apply_vertical_shift(dz);
            self.grid.shift_elevation(dz);
            return true;
        }
        if rotate_quarter {
            let (piv_u, piv_v) = self.arm.gripped_cell(mast.0, mast.1);
            self.grid.rotate_around(piv_u, piv_v);
            return true;
        }
        false
    }

    pub fn release_drivable(
        &mut self,
        mast: (i32, i32),
        (u, v, layer_elev): (i32, i32, f32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> Option<VehicleAssembly> {
        let probe = CraftCluster::new(self.grid.clone());
        if !probe.targets_steering(u, v, layer_elev, ray, frame) || !probe.drivable() {
            return None;
        }
        let _ = self.adjust(mast, -MAX_HOIST_STEPS, false, &ground_fn);
        let taken = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        match taken.into_vehicle(&ground_fn, ray, frame) {
            Ok(assembly) => {
                self.arm.reset();
                Some(assembly)
            }
            Err(unmoved) => {
                *self.grid = unmoved.into_structure();
                None
            }
        }
    }

    /// Unlocks ANY non-empty magnetic-flange assembly (even unpiloted stations/modules!) directly into a `VehicleAssembly`.
    pub fn unlock_any_assembly(
        &mut self,
        mast: (i32, i32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> Option<VehicleAssembly> {
        if self.grid.vacant() {
            return None;
        }
        let _ = self.adjust(mast, -MAX_HOIST_STEPS, false, &ground_fn);
        let taken = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        let assembly = taken.into_any_assembly(&ground_fn, ray, frame)?;
        self.arm.reset();
        Some(assembly)
    }

    pub fn pack_up_into(
        &mut self,
        mast: (i32, i32),
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        crust_body: &mut super::GridBody,
        scars: &mut TurfScars,
    ) {
        let _ = self.adjust(mast, -MAX_HOIST_STEPS, false, |cu, cv| {
            (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
        });
        let taken = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        taken.dismantle_into(strata, shafts, crust_body, scars);
    }
}
