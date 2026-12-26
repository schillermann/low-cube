use crate::AtomMolding as _;
use crate::block::{BlockMedium, GridCell};
use crate::brick_arena::{BrickStructure, CellCoord, ModuleSpec, RawAtom};
use crate::frame::SurfaceFrame;
use crate::relief::{
    CraftCluster, MoldedStructure, NaturalStrata, RigArm, RigJoystick, ShaftExcavation,
    SurfaceSightRay, TurfScars, VehicleAssembly,
};

const BLOCK_STEP: f32 = GridCell::SPAN;
const MAX_HOIST_STEPS: i32 = 16;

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

    fn reconcile_placement(&mut self, mast: (i32, i32)) {
        if self.arm.reach_steps() <= 0 || self.grid.vacant() {
            return;
        }
        let step = self.arm.step_vectors();
        let mut cluster = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        if let Some(min_s) = cluster.min_craft_step(mast.0, mast.1, step) {
            if min_s < RigArm::MIN_CLEARANCE_STEP {
                let push = RigArm::MIN_CLEARANCE_STEP - min_s;
                cluster.translate_by(push * step.0, push * step.1, 0.0);
                self.arm.shift_reach(push);
            }
        }
        if let Some(contact_s) = cluster.contact_step_at(mast.0, mast.1, step, self.arm.hoist_elevation()) {
            self.arm.dock_to_step(contact_s);
        }
        *self.grid = cluster.into_structure();
    }

    pub fn place_block(&mut self, mast: (i32, i32), cell: (i32, i32), floor_elev: f32, atom: RawAtom) -> Option<(i32, i32)> {
        let mut cluster = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        cluster.insert(cell.0, cell.1, floor_elev, atom);
        *self.grid = cluster.into_structure();
        self.reconcile_placement(mast);
        None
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
        self.reconcile_placement(mast);
        Some((true, None))
    }

    pub fn remove_layer(&mut self, mast: (i32, i32), u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        if self.arm.slewing() {
            return None;
        }
        let removed = self.grid.remove_at(u, v, layer_elev).and_then(|(s, _)| s.medium())?;
        if self.grid.vacant() {
            self.arm.reset_reach();
        } else {
            let step = self.arm.step_vectors();
            let cluster = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
            if let Some(contact_s) = cluster.contact_step_at(mast.0, mast.1, step, self.arm.hoist_elevation()) {
                self.arm.dock_to_step(contact_s);
            }
            *self.grid = cluster.into_structure();
        }
        Some(removed)
    }

    fn clamped_vertical_delta(&self, raw_dz: f32, ground_fn: impl Fn(i32, i32) -> f32) -> f32 {
        let datum = self.grid.datum();
        let mut lift = 0.0f32;
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            if let crate::brick_arena::BrickCell::RawAtom(a) = cell {
                lift = lift.max(a.at_floor(coord.floor_elev(datum)).wheel_ground_lift());
            }
        });
        let mut clamped = raw_dz;
        self.grid.bricks().inner().visit_occupied_cells(|coord, _| {
            let (cu, cv) = coord.planar();
            clamped = clamped.max(ground_fn(cu, cv) + lift - coord.floor_elev(datum));
        });
        clamped
    }

    pub fn adjust(
        &mut self,
        mast: (i32, i32),
        delta_steps: i32,
        rotate_quarter: bool,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> bool {
        if self.grid.vacant() || self.arm.slewing() {
            return false;
        }
        if delta_steps != 0 {
            let raw_dz = self.arm.clamped_step_delta(delta_steps);
            let dz = self.clamped_vertical_delta(raw_dz, ground_fn);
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
            self.reconcile_placement(mast);
            return true;
        }
        false
    }

    pub fn adjust_joystick(
        &mut self,
        mast: (i32, i32),
        joystick: RigJoystick,
        delta: i32,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> bool {
        if delta == 0 || self.arm.reach_steps() <= 0 || self.arm.slewing() {
            return false;
        }
        match joystick {
            RigJoystick::Hoist => {
                let moved = if self.grid.vacant() {
                    let dz = self.arm.clamped_step_delta(delta);
                    if dz.abs() < 1e-4 {
                        false
                    } else {
                        self.arm.apply_vertical_shift(dz);
                        true
                    }
                } else {
                    self.adjust(mast, delta, false, ground_fn)
                };
                if moved {
                    self.arm.kick_lever(RigJoystick::Hoist, delta);
                }
                moved
            }
            RigJoystick::Reach => {
                let moved = self.adjust_reach(mast, delta, ground_fn);
                if moved {
                    self.arm.kick_lever(RigJoystick::Reach, delta);
                }
                moved
            }
            RigJoystick::Slew => self.commit_slew(mast, delta, ground_fn),
            RigJoystick::MagLock => false,
        }
    }

    fn commit_slew(&mut self, mast: (i32, i32), delta: i32, ground_fn: impl Fn(i32, i32) -> f32) -> bool {
        let Some(steps) = self.arm.commit_slew(delta) else {
            return false;
        };
        if !self.grid.vacant() {
            for _ in 0..steps {
                self.grid.rotate_around(mast.0, mast.1);
            }
            let lift = self.clamped_vertical_delta(0.0, ground_fn);
            if lift > 1e-4 {
                let needed = (lift / BLOCK_STEP).ceil() as i32;
                let dz = self.arm.clamped_step_delta(needed);
                self.arm.apply_vertical_shift(dz);
                self.grid.shift_elevation(dz.max(lift));
            }
        }
        true
    }

    /// Advances active slew lag and joystick spring-return animations, returning `(changed, still_active)`.
    pub fn step_slew(&mut self, dt: f32) -> (bool, bool) {
        self.arm.advance_motion(dt)
    }

    /// Immediately completes any pending slew lag and lever deflection so replayed rigs rest cleanly.
    pub fn settle_slew(&mut self) -> bool {
        self.arm.settle_motion()
    }

    fn adjust_reach(&mut self, mast: (i32, i32), delta: i32, ground_fn: impl Fn(i32, i32) -> f32) -> bool {
        if self.grid.vacant() {
            return self.arm.shift_reach(delta) != 0;
        }
        let step = self.arm.step_vectors();
        let mut cluster = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        let moved = if delta > 0 {
            self.arm.shift_reach(delta)
        } else {
            let min_s = cluster.min_craft_step(mast.0, mast.1, step).unwrap_or(RigArm::MIN_CLEARANCE_STEP);
            let max_pull = (min_s - RigArm::MIN_CLEARANCE_STEP)
                .max(0)
                .min(self.arm.reach_steps() - RigArm::MIN_CLEARANCE_STEP);
            let pull = (-delta).min(max_pull);
            if pull > 0 { self.arm.shift_reach(-pull) } else { 0 }
        };
        if moved != 0 {
            cluster.translate_by(moved * step.0, moved * step.1, 0.0);
            let lift = cluster.clamped_vertical_delta(0.0, &ground_fn);
            if lift > 1e-4 {
                let steps = (lift / BLOCK_STEP).ceil() as i32;
                let dz = self.arm.clamped_step_delta(steps);
                self.arm.apply_vertical_shift(dz);
                cluster.shift_elevation(dz.max(lift));
            }
        }
        *self.grid = cluster.into_structure();
        moved != 0
    }

    pub fn release_drivable(
        &mut self,
        mast: (i32, i32),
        (u, v, layer_elev): (i32, i32, f32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> Option<VehicleAssembly> {
        if self.arm.slewing() {
            return None;
        }
        let probe = CraftCluster::new(self.grid.clone());
        if !probe.targets_steering(u, v, layer_elev, ray, frame) || !probe.drivable() {
            return None;
        }
        if probe.spacefaring() {
            let (mx, my) = GridCell::new(mast.0, mast.1).center();
            let mast_world = frame.point_at(mx, my, self.arm.ground_top());
            return probe.into_clamped_vehicle(mast_world, ray, frame);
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
