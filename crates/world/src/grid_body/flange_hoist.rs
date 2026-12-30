use glam::Vec3;
use crate::block::GridCell;
use crate::brick_arena::BrickStructure;
use crate::frame::SurfaceFrame;
use crate::relief::{
    BlueprintHoist, CraftBlueprint, CraftCluster, MoldedStructure, RigArm, SurfaceSightRay,
    VehicleAssembly,
};

const BLOCK_STEP: f32 = GridCell::SPAN;
const MAX_HOIST_STEPS: i32 = 20;

/// Collaborator mounting saved blueprints or parked vehicles onto a `MagneticFlange` `GridBody` (`2` fields).
pub struct FlangeHoist<'a> {
    grid: &'a mut BrickStructure,
    arm: &'a mut RigArm,
}

impl<'a> FlangeHoist<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(grid: &'a mut BrickStructure, arm: &'a mut RigArm) -> Self {
        Self { grid, arm }
    }

    pub fn mount_blueprint(
        self,
        mast: (i32, i32),
        blueprint: &CraftBlueprint,
        frame: &SurfaceFrame,
        ground_fn: impl Fn(i32, i32) -> f32,
        obstructed: impl Fn(i32, i32) -> bool,
    ) -> Option<Option<(i32, i32)>> {
        let mut cluster = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        let res = BlueprintHoist::new(blueprint, frame).mount_into(mast, self.arm, &mut cluster, ground_fn, obstructed);
        *self.grid = cluster.into_structure();
        res
    }

    pub fn mount_blueprint_clamped(
        self,
        mast: (i32, i32),
        blueprint: &CraftBlueprint,
        frame: &SurfaceFrame,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> Option<VehicleAssembly> {
        if !self.grid.vacant() || !blueprint.drivable() || self.arm.slewing() {
            return None;
        }
        let mut cluster = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        let mounted = BlueprintHoist::new(blueprint, frame).mount_into(mast, self.arm, &mut cluster, ground_fn, |_, _| false);
        if mounted.is_none() {
            *self.grid = cluster.into_structure();
            return None;
        }
        let (mx, my) = GridCell::new(mast.0, mast.1).center();
        let mast_world = frame.point_at(mx, my, self.arm.ground_top());
        let ray = SurfaceSightRay::new(mast_world, frame.tangent());
        let clamped = cluster.into_clamped_vehicle(mast_world, ray, frame);
        *self.grid = cluster.into_structure();
        clamped
    }

    pub fn undock_to_ground(
        self,
        mast: (i32, i32),
        frame: &SurfaceFrame,
        ground_fn: impl Fn(i32, i32) -> f32,
    ) -> Option<VehicleAssembly> {
        if self.grid.vacant() || self.arm.slewing() {
            return None;
        }
        let mut mason = super::FlangeMason::new(self.grid, self.arm);
        let _ = mason.adjust(mast, -MAX_HOIST_STEPS, false, &ground_fn);
        let taken = CraftCluster::new(std::mem::replace(self.grid, BrickStructure::untouched()));
        match taken.into_undocked_vehicle(&ground_fn, frame) {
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

    pub fn mount_parked(
        self,
        mast: (i32, i32),
        mut parked: CraftCluster,
        (eu, ev): (f32, f32),
        frame: &SurfaceFrame,
    ) -> Result<(Option<(i32, i32)>, Vec3, Vec3), CraftCluster> {
        if !self.grid.vacant() {
            return Err(parked);
        }
        self.arm.reset();
        let (gu, gv) = self.arm.gripped_cell(mast.0, mast.1);
        let hoist_z = self.arm.hoist_elevation();
        let Some((_moved_floors, origin, heading)) = parked.relocate_to_claw((gu, gv, hoist_z), eu, ev, frame) else {
            return Err(parked);
        };
        let step = self.arm.step_vectors();
        if let Some(min_s) = parked.min_craft_step(mast.0, mast.1, step) {
            if min_s < RigArm::MIN_CLEARANCE_STEP {
                let push = RigArm::MIN_CLEARANCE_STEP - min_s;
                parked.translate_by(push * step.0, push * step.1, 0.0);
            }
        }
        if let Some(dock_s) = parked.contact_step_at(mast.0, mast.1, step, hoist_z) {
            self.arm.dock_to_step(dock_s);
        }
        let mast_ground = self.arm.ground_top();
        let lift = parked.clamped_vertical_delta(0.0, |_, _| mast_ground);
        if lift > 1e-4 {
            let needed = (lift / BLOCK_STEP).ceil() as i32;
            let dz = self.arm.clamped_step_delta(needed);
            self.arm.apply_vertical_shift(dz);
            parked.shift_elevation(dz.max(lift));
        }
        *self.grid = parked.into_structure();
        Ok((None, origin, heading))
    }
}
