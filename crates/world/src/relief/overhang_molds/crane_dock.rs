use glam::Vec3;
use crate::frame::SurfaceFrame;
use super::super::{
    CraftBlueprint, CraftIdentity, DeskControlCue, NaturalStrata, RigClampOutcome, ShaftExcavation,
    SurfaceSightRay, VehicleAssembly,
};
use super::blueprints::BlueprintSite;
use super::OverhangMolds;

impl OverhangMolds {
    pub fn board_craft_by_id(&mut self, craft: CraftIdentity) -> Option<VehicleAssembly> {
        self.fleet.board_by_id(craft)
    }

    pub fn park_vehicle(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        assembly: VehicleAssembly,
    ) -> (i32, i32) {
        self.fleet.park_settled(strata, shafts, frame, assembly)
    }

    pub fn capture_blueprint(
        &self,
        frame: &SurfaceFrame,
        u: i32,
        v: i32,
        layer_elev: f32,
        ray: SurfaceSightRay,
    ) -> Option<CraftBlueprint> {
        BlueprintSite::new(&self.rigs, &self.fleet).capture(frame, u, v, layer_elev, ray)
    }

    pub fn aimed_rig_control(&self, frame: &SurfaceFrame, eye: Vec3, dir: Vec3) -> Option<(DeskControlCue, Vec3)> {
        self.rigs.aimed_control(&self.fleet, frame, eye, dir)
    }

    pub fn nearby_vacant_crane(&self, frame: &SurfaceFrame, craft_origin: Vec3) -> Option<f32> {
        self.rigs.nearby_vacant_crane(&self.fleet, frame, craft_origin)
    }

    pub fn toggle_rig_clamp(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> (RigClampOutcome, Option<(i32, i32)>) {
        self.rigs.toggle_clamp(&mut self.fleet, strata, shafts, frame, eye, dir)
    }

    pub fn undock_crane_craft(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        mast_world: Vec3,
    ) -> Option<(VehicleAssembly, (i32, i32))> {
        self.rigs.undock_at_mast(&mut self.fleet, strata, shafts, frame, mast_world)
    }

    pub fn dock_craft_to_rig(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        assembly: &VehicleAssembly,
    ) -> Option<(VehicleAssembly, (i32, i32), Vec3)> {
        self.rigs.dock_assembly(&mut self.fleet, strata, shafts, frame, assembly)
    }

    pub fn dock_craft_by_id(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        craft: CraftIdentity,
        rig_origin: Vec3,
        fallback: Option<&CraftBlueprint>,
    ) -> Option<(i32, i32)> {
        self.rigs.dock_craft_by_id(&mut self.fleet, strata, shafts, frame, craft, rig_origin, fallback)
    }
}
