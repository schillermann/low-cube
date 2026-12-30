mod dock_query;
mod docking;
mod molded;
mod shipyard_ops;

use std::collections::HashMap;
use glam::Vec3;
use crate::block::BlockMedium;
use crate::brick_arena::{ModuleSpec, RawAtom};
use crate::frame::SurfaceFrame;
use crate::grid_body::{GridBody, GridFleet};
use super::super::{
    CraftBlueprint, MoldedStructure, NaturalStrata, ShaftExcavation, SurfaceSightRay, TurfScars,
    VehicleAssembly,
};
use super::blueprint_mount::{FlangeRelease, RigBlueprintQuery};
use super::MAX_HOIST_STEPS;
pub use self::dock_query::SightLine;
pub use self::docking::RigClampOutcome;
use self::molded::SeatedCarMount;

/// Placement routing decision resolved across active magnetic flanges & assembly rigs.
pub enum RigPlacement {
    BlockedMast,
    MountFirst { mast: (i32, i32), cell: (i32, i32), floor_elev: f32 },
    AttachCraft { mast: (i32, i32), cell: (i32, i32), floor_elev: f32 },
    WorldCube,
}

/// Collection of active `MagneticFlange` `GridBody` assembly sites (`1` strictly private field).
pub struct RigRegistry {
    rigs: HashMap<(i32, i32), GridBody>,
}

impl RigRegistry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(rigs: HashMap<(i32, i32), GridBody>) -> Self {
        Self { rigs }
    }

    pub fn untouched() -> Self {
        Self::new(HashMap::new())
    }

    pub fn deploy(&mut self, u: i32, v: i32, ground_top: f32) {
        self.rigs.insert((u, v), GridBody::flange_deployed(ground_top, 0));
    }

    pub fn deploy_magnetic_flange(&mut self, u: i32, v: i32, ground_top: f32, spec: ModuleSpec) -> bool {
        FlangeRelease::new(&mut self.rigs).deploy_flange(u, v, ground_top, spec)
    }

    pub fn capture_sector(&self, gsu: i32, gsv: i32) -> Vec<crate::RigSnapshot> {
        shipyard_ops::ShipyardCraneOps::capture_sector(&self.rigs, gsu, gsv)
    }

    pub fn apply_sector(&mut self, gsu: i32, gsv: i32, rigs: &[crate::RigSnapshot]) {
        shipyard_ops::ShipyardCraneOps::new(&mut self.rigs).apply_sector(gsu, gsv, rigs);
    }

    pub fn collect_modified_sectors(&self, out: &mut Vec<(i32, i32)>) {
        out.extend(self.rigs.keys().map(|&(u, v)| (u.div_euclid(8), v.div_euclid(8))));
    }

    pub fn boom_slot_at(&self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.rigs.iter().any(|(&(mu, mv), r)| r.flange().is_some_and(|f| f.boom_slot_at(mu, mv, u, v, layer_elev)))
    }

    pub fn resolve_placement(&self, u: i32, v: i32, ground_top: f32, sub: bool, raw_floor: f32) -> RigPlacement {
        if let Some((mast, (eu, ev, floor_elev))) = self
            .rigs
            .iter()
            .find_map(|(&(mu, mv), r)| r.flange()?.mount_first_target(mu, mv, u, v).map(|t| ((mu, mv), t)))
        {
            return RigPlacement::MountFirst { mast, cell: (eu, ev), floor_elev };
        }
        if let Some((mast, floor_elev)) = self.rigs.iter().find_map(|(&(mu, mv), r)| {
            r.flange()?.resolve_craft_attach(mu, mv, u, v, ground_top, sub, raw_floor).map(|z| ((mu, mv), z))
        }) {
            return RigPlacement::AttachCraft { mast, cell: (u, v), floor_elev };
        }
        if self.rigs.contains_key(&(u, v)) {
            return RigPlacement::BlockedMast;
        }
        RigPlacement::WorldCube
    }

    fn relocate(&mut self, from: (i32, i32), to: Option<(i32, i32)>) {
        if let Some(new_mast) = to {
            if let Some(rig) = self.rigs.remove(&from) {
                self.rigs.insert(new_mast, rig);
            }
        }
    }

    pub fn place_on_rig(&mut self, mast: (i32, i32), cell: (i32, i32), floor_elev: f32, atom: RawAtom) {
        let relocated = self
            .rigs
            .get_mut(&mast)
            .and_then(|rig| rig.with_flange_mut(|mut f| f.place_block(mast, cell, floor_elev, atom)))
            .flatten();
        self.relocate(mast, relocated);
    }

    pub fn place_module_on_rig(&mut self, mast: (i32, i32), cell: (i32, i32), floor_elev: f32, spec: ModuleSpec) -> bool {
        let Some((ok, relocated)) = self
            .rigs
            .get_mut(&mast)
            .and_then(|rig| rig.with_flange_mut(|mut f| f.place_module(mast, cell, floor_elev, spec)))
            .flatten()
        else {
            return false;
        };
        self.relocate(mast, relocated);
        ok
    }

    pub fn remove_craft_layer(&mut self, u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        self.rigs
            .iter_mut()
            .find_map(|(&mast, rig)| rig.with_flange_mut(|mut f| f.remove_layer(mast, u, v, layer_elev)).flatten())
    }

    pub fn pack_up(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        (u, v, layer_elev): (i32, i32, f32),
        crust_body: &mut GridBody,
        scars: &mut TurfScars,
    ) -> bool {
        if !self.rigs.get(&(u, v)).and_then(GridBody::flange).is_some_and(|f| f.occupies_mast_layer(layer_elev)) {
            return false;
        }
        let Some(mut rig) = self.rigs.remove(&(u, v)) else { return false };
        let _ = rig.with_flange_mut(|mut f| f.pack_up_into((u, v), strata, shafts, crust_body, scars));
        true
    }

    pub fn step_camera_turn(&mut self, u: i32, v: i32, delta_steps: i32) -> Option<(i32, i32)> {
        self.rigs.values_mut().find_map(|rig| rig.step_camera_turn(u, v, delta_steps))
    }

    pub fn revise_atom_at(
        &mut self,
        u: i32,
        v: i32,
        layer_elev: f32,
        edit: impl Fn(crate::RawAtom) -> Option<crate::RawAtom>,
    ) -> Option<(i32, i32, crate::RawAtom)> {
        self.rigs.values_mut().find_map(|rig| rig.revise_atom_at(u, v, layer_elev, &edit))
    }

    pub fn coat_at(&mut self, u: i32, v: i32, layer_elev: f32, coat: crate::SurfaceCoat) -> Option<(i32, i32)> {
        self.rigs.values_mut().find_map(|rig| rig.coat_at(u, v, layer_elev, coat))
    }
    pub fn apply_signal_at(&mut self, u: i32, v: i32, layer_elev: f32, command: crate::SignalCommand) -> Option<bool> {
        self.rigs.values_mut().find_map(|rig| rig.apply_signal_at(u, v, layer_elev, command))
    }
    pub(crate) fn visit_entries(&self, mut f: impl FnMut((i32, i32), &GridBody)) {
        for (&mast, rig) in &self.rigs {
            f(mast, rig);
        }
    }
    pub(crate) fn visit_bodies_mut(&mut self, mut f: impl FnMut(&mut GridBody)) {
        for rig in self.rigs.values_mut() {
            f(rig);
        }
    }
    pub fn step_slews(&mut self, dt: f32) -> (Vec<(i32, i32)>, bool) {
        shipyard_ops::ShipyardCraneOps::new(&mut self.rigs).step_slews(dt)
    }

    pub fn settle_slews(&mut self) -> Vec<(i32, i32)> {
        self.rigs
            .iter_mut()
            .filter_map(|(&mast, rig)| rig.with_flange_mut(|mut f| f.settle_slew()).unwrap_or(false).then_some(mast))
            .collect()
    }

    pub fn lower_mast_at(&mut self, strata: &NaturalStrata, shafts: &ShaftExcavation, u: i32, v: i32) -> bool {
        self.rigs.contains_key(&(u, v)) && self.adjust_at(strata, shafts, u, v, -MAX_HOIST_STEPS, false)
    }
    pub fn adjust_at(
        &mut self, strata: &NaturalStrata, shafts: &ShaftExcavation, u: i32, v: i32, delta_steps: i32, rotate_quarter: bool,
    ) -> bool {
        FlangeRelease::new(&mut self.rigs).adjust_at(strata, shafts, (u, v), delta_steps, rotate_quarter)
    }

    pub fn find_aimed_rig(&self, u: i32, v: i32, ray: SurfaceSightRay, frame: &SurfaceFrame) -> Option<(i32, i32)> {
        RigBlueprintQuery::new(&self.rigs).find_aimed(u, v, ray, frame)
    }

    pub fn reconnect_seated_car(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        mast: (i32, i32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
        fleet: &mut GridFleet,
    ) -> Option<VehicleAssembly> {
        SeatedCarMount::new(&mut self.rigs, fleet).reconnect(strata, shafts, mast, ray, frame)
    }

    pub fn board_drivable(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        target: (i32, i32, f32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> Option<VehicleAssembly> {
        FlangeRelease::new(&mut self.rigs).board_drivable(strata, shafts, target, ray, frame)
    }

    pub fn unlock_magnetic_flange(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        cell: (i32, i32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> Option<VehicleAssembly> {
        FlangeRelease::new(&mut self.rigs).unlock_flange(strata, shafts, cell, ray, frame)
    }

    pub fn capture_blueprint(&self, target: (i32, i32, f32), eye_uv: (f32, f32), frame: &SurfaceFrame) -> Option<CraftBlueprint> {
        RigBlueprintQuery::new(&self.rigs).capture(target, eye_uv, frame)
    }

    pub fn resolve_empty_rig(
        &self,
        (u, v): (i32, i32),
        (ground_top, raw_floor): (f32, f32),
        sub: bool,
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> Option<(i32, i32)> {
        if let RigPlacement::MountFirst { mast, .. } = self.resolve_placement(u, v, ground_top, sub, raw_floor) {
            return Some(mast);
        }
        if self.rigs.get(&(u, v)).is_some_and(|r| r.structure().vacant()) {
            return Some((u, v));
        }
        self.find_aimed_rig(u, v, ray, frame)
    }

    pub fn build_blueprint(
        &mut self,
        mast: (i32, i32),
        blueprint: &CraftBlueprint,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        obstructed: impl Fn(i32, i32) -> bool,
    ) -> Option<(i32, i32)> {
        let out = FlangeRelease::new(&mut self.rigs).mount_blueprint(mast, blueprint, strata, shafts, frame, obstructed)?;
        if let Some(rig) = self.rigs.get_mut(&out) {
            for &(local, ref ins) in blueprint.signs() {
                rig.blueprint_mut().inscribe_sign(local, ins.clone());
            }
        }
        Some(out)
    }

    pub fn adjust_joystick_at(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        mast: (i32, i32),
        stick: super::RigJoystick,
        delta_steps: i32,
    ) -> Option<(i32, i32)> {
        FlangeRelease::new(&mut self.rigs).adjust_joystick_at(strata, shafts, mast, stick, delta_steps)
    }

    pub fn nearby_occupied_crane(&self, frame: &SurfaceFrame, probe: Vec3) -> Option<(Vec3, u32, u32)> {
        shipyard_ops::ShipyardCraneOps::nearby_occupied(&self.rigs, frame, probe)
    }

    pub fn weld_next_crane_layer(&mut self, frame: &SurfaceFrame, mast_world: Vec3) -> Option<(u32, Vec3, (i32, i32))> {
        shipyard_ops::ShipyardCraneOps::new(&mut self.rigs).weld_next_layer(frame, mast_world)
    }

    pub fn coat_docked_crane_hull(&mut self, frame: &SurfaceFrame, mast_world: Vec3, coat: crate::SurfaceCoat) -> Option<(u32, Vec3, (i32, i32))> {
        shipyard_ops::ShipyardCraneOps::new(&mut self.rigs).coat_docked_hull(frame, mast_world, coat)
    }
    pub fn board_clamped_by_id(&self, frame: &SurfaceFrame, craft: crate::CraftIdentity) -> Option<VehicleAssembly> {
        shipyard_ops::ShipyardCraneOps::board_clamped_by_id(&self.rigs, frame, craft)
    }
}
