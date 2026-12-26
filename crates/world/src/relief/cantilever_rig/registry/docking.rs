use std::collections::HashMap;
use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::grid_body::{GridBody, GridFleet};
use super::super::super::{
    CraftBlueprint, CraftIdentity, CraftPose, MoldedStructure, NaturalStrata, ShaftExcavation,
    VehicleAssembly,
};
use super::super::{BLOCK_STEP, RigJoystick};
use super::dock_query::{
    mast_world_point, nearest_parked_id, turn_toward, within_dock_envelope,
};

/// Polymorphic outcome of toggling a crane desk's physical Mag-Lock dock/undock button.
#[derive(Clone, Debug)]
pub enum RigClampOutcome {
    Unchanged,
    Undocked {
        blueprint: CraftBlueprint,
        pose: CraftPose,
        mast_world: Vec3,
    },
    Docked {
        craft: CraftIdentity,
        blueprint: CraftBlueprint,
        mast_world: Vec3,
    },
}

impl RigClampOutcome {
    pub const fn altered(&self) -> bool {
        !matches!(self, Self::Unchanged)
    }
}

/// Mutable collaborator executing crane desk Mag-Lock toggles, Rocket-Cam undock, and range-gated crane docking (`2` fields).
pub(super) struct CraneClampDock<'a> {
    rigs: &'a mut HashMap<(i32, i32), GridBody>,
    fleet: &'a mut GridFleet,
}

impl<'a> CraneClampDock<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(rigs: &'a mut HashMap<(i32, i32), GridBody>, fleet: &'a mut GridFleet) -> Self {
        Self { rigs, fleet }
    }

    pub(super) fn toggle_at(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> (RigClampOutcome, Option<(i32, i32)>) {
        let Some(mast) = self.rigs.iter().find_map(|(&m, rig)| {
            let hit = rig.flange()?.hit_joystick(m.0, m.1, frame, eye, dir)?;
            (hit == RigJoystick::MagLock).then_some(m)
        }) else {
            return (RigClampOutcome::Unchanged, None);
        };
        let occupied = self.rigs.get(&mast).is_some_and(|r| !r.structure().vacant());
        if occupied {
            return self.undock_into_fleet(mast, strata, shafts, frame);
        }
        self.dock_nearest_parked(mast, strata, shafts, frame)
    }

    fn undock_into_fleet(
        self,
        mast: (i32, i32),
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
    ) -> (RigClampOutcome, Option<(i32, i32)>) {
        let Some(rig) = self.rigs.get_mut(&mast) else {
            return (RigClampOutcome::Unchanged, None);
        };
        let ground = rig.rig_arm().map_or(0.0, |a| a.ground_top());
        let mast_world = mast_world_point(mast, ground, frame);
        let Some(assembly) = rig
            .with_flange_hoist(|h| {
                h.undock_to_ground(mast, frame, |cu, cv| (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP)
            })
            .flatten()
        else {
            return (RigClampOutcome::Unchanged, None);
        };
        let (body, _) = GridBody::settled_on_surface(strata, shafts, frame, assembly);
        let blueprint = body.blueprint().clone();
        let pose = body.pose();
        self.fleet.insert_body(body);
        (RigClampOutcome::Undocked { blueprint, pose, mast_world }, Some(mast))
    }

    fn dock_nearest_parked(
        self,
        mast: (i32, i32),
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
    ) -> (RigClampOutcome, Option<(i32, i32)>) {
        let ground = self.rigs.get(&mast).and_then(GridBody::rig_arm).map_or(0.0, |a| a.ground_top());
        let mast_world = mast_world_point(mast, ground, frame);
        let Some((craft_id, craft_origin)) = nearest_parked_id(self.fleet, mast_world, frame) else {
            return (RigClampOutcome::Unchanged, None);
        };
        let Some(assembly) = self.fleet.board_by_id(craft_id) else {
            return (RigClampOutcome::Unchanged, None);
        };
        let turn = turn_toward(mast_world, craft_origin, frame);
        let bp = assembly.blueprint().clone();
        let Some(rig) = self.rigs.get_mut(&mast) else {
            let (body, _) = GridBody::settled_on_surface(strata, shafts, frame, assembly);
            self.fleet.insert_body(body);
            return (RigClampOutcome::Unchanged, None);
        };
        let mounted = rig
            .with_flange_hoist(|h| {
                h.mount_blueprint_oriented(mast, &bp, turn, frame, |cu, cv| {
                    (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
                })
            })
            .flatten();
        if mounted.is_none() {
            let (body, _) = GridBody::settled_on_surface(strata, shafts, frame, assembly);
            self.fleet.insert_body(body);
            return (RigClampOutcome::Unchanged, None);
        }
        (RigClampOutcome::Docked { craft: craft_id, blueprint: bp, mast_world }, Some(mast))
    }

    pub(super) fn undock_at_mast(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        mast_world: Vec3,
    ) -> Option<(VehicleAssembly, (i32, i32))> {
        let mast = self
            .rigs
            .iter()
            .filter_map(|(&m, rig)| {
                let arm = rig.rig_arm()?;
                if rig.structure().vacant() || arm.slewing() {
                    return None;
                }
                let pt = mast_world_point(m, arm.ground_top(), frame);
                let dist = (pt - mast_world).length();
                (dist <= 1.75).then_some((dist, m))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, m)| m)?;
        let rig = self.rigs.get_mut(&mast)?;
        let assembly = rig
            .with_flange_hoist(|h| {
                h.undock_to_ground(mast, frame, |cu, cv| (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP)
            })
            .flatten()?;
        Some((assembly, mast))
    }

    pub(super) fn dock_assembly(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        assembly: &VehicleAssembly,
    ) -> Option<(VehicleAssembly, (i32, i32), Vec3)> {
        let craft_origin = assembly.origin();
        let (mast, mast_world) = self
            .rigs
            .iter()
            .filter_map(|(&m, rig)| {
                let arm = rig.rig_arm()?;
                if arm.reach_steps() <= 0 || arm.slewing() || !rig.structure().vacant() {
                    return None;
                }
                let pt = mast_world_point(m, arm.ground_top(), frame);
                within_dock_envelope(pt, craft_origin, frame).map(|d| (d, m, pt))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, m, pt)| (m, pt))?;
        let turn = turn_toward(mast_world, craft_origin, frame);
        let rig = self.rigs.get_mut(&mast)?;
        let clamped = rig
            .with_flange_hoist(|h| {
                h.mount_blueprint_oriented(mast, assembly.blueprint(), turn, frame, |cu, cv| {
                    (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
                })
            })
            .flatten()?;
        Some((clamped, mast, mast_world))
    }

    pub(super) fn dock_craft_by_id(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        craft: CraftIdentity,
        rig_origin: Vec3,
        fallback: Option<&CraftBlueprint>,
    ) -> Option<(i32, i32)> {
        let parked = self.fleet.board_by_id(craft);
        let craft_origin = parked.as_ref().map_or(rig_origin + frame.tangent() * 3.0, VehicleAssembly::origin);
        let bp = parked.as_ref().map(VehicleAssembly::blueprint).or(fallback)?.clone();
        let (mast, mast_world) = self
            .rigs
            .iter()
            .filter_map(|(&m, rig)| {
                let arm = rig.rig_arm()?;
                if arm.reach_steps() <= 0 || !rig.structure().vacant() {
                    return None;
                }
                let pt = mast_world_point(m, arm.ground_top(), frame);
                let dist = (pt - rig_origin).length();
                (dist <= 2.0).then_some((dist, m, pt))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, m, pt)| (m, pt))?;
        let turn = turn_toward(mast_world, craft_origin, frame);
        let rig = self.rigs.get_mut(&mast)?;
        rig.with_flange_hoist(|h| {
            h.mount_blueprint_oriented(mast, &bp, turn, frame, |cu, cv| {
                (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
            })
        })
        .flatten()?;
        Some(mast)
    }
}
