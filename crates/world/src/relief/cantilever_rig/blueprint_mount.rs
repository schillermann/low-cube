use std::collections::HashMap;
use crate::block::GridCell;
use crate::brick_arena::{BrickStructure, CellCoord, ModuleSpec};
use crate::frame::SurfaceFrame;
use crate::grid_body::{BodyMooring, BodyMotion, GridBody};
use super::super::craft_cluster::CraftCluster;
use super::super::craft_entity::{CraftBlueprint, CraftIdentity};
use super::super::molded_structure::MoldedStructure;
use super::super::natural_strata::NaturalStrata;
use super::super::shaft_excavation::ShaftExcavation;
use super::super::sight_ray::SurfaceSightRay;
use super::super::vehicle_assembly::VehicleAssembly;
use super::{RigArm, BLOCK_STEP};

/// Collaborator mounting a saved `CraftBlueprint` onto a vacant magnetic flange / crane arm (`2` fields).
pub(crate) struct BlueprintHoist<'a> {
    blueprint: &'a CraftBlueprint,
    frame: &'a SurfaceFrame,
}

impl<'a> BlueprintHoist<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(blueprint: &'a CraftBlueprint, frame: &'a SurfaceFrame) -> Self {
        Self { blueprint, frame }
    }

    pub(crate) fn mount_into(
        self,
        mast: (i32, i32),
        arm: &mut RigArm,
        craft: &mut CraftCluster,
        ground_fn: impl Fn(i32, i32) -> f32,
        obstructed: impl Fn(i32, i32) -> bool,
    ) -> Option<Option<(i32, i32)>> {
        if !craft.vacant() || !self.blueprint.drivable() || !self.blueprint.crane_dockable() {
            return None;
        }
        let mut next_arm = *arm;
        next_arm.reset();
        let mut cluster = self.blueprint.to_face_cluster(self.frame);
        let step = next_arm.step_vectors();
        let needed_facing = (-step.0, -step.1);
        let mut collar = None;
        for _ in 0..4 {
            if let Some(found) = cluster.docking_collar_facing(needed_facing) {
                collar = Some(found);
                break;
            }
            cluster.rotate_around(0, 0);
        }
        let (anchor_u, anchor_v, anchor_z) = collar?;
        let (gu, gv) = next_arm.gripped_cell(mast.0, mast.1);
        let hoist_z = next_arm.hoist_elevation();
        cluster.translate_by(gu - anchor_u, gv - anchor_v, hoist_z - anchor_z);

        let min_up = cluster.clamped_vertical_delta(0.0, &ground_fn);
        if min_up > 1e-4 {
            cluster.shift_elevation(min_up);
        }

        if let Some(min_s) = cluster.min_craft_step(mast.0, mast.1, step) {
            if min_s < super::MIN_ROCKET_STEP {
                let push = super::MIN_ROCKET_STEP - min_s;
                cluster.translate_by(push * step.0, push * step.1, 0.0);
            }
        }
        let post_up = cluster.clamped_vertical_delta(0.0, &ground_fn);
        if post_up > 1e-4 {
            cluster.shift_elevation(post_up);
        }
        let mast_ground = ground_fn(mast.0, mast.1);
        let (_, _, raw_dock_z) = cluster.docking_collar_facing(needed_facing)?;
        let dock_steps = ((raw_dock_z - mast_ground) / BLOCK_STEP).ceil() as i32;
        let snapped_z = mast_ground + (dock_steps.max(1) as f32) * BLOCK_STEP;
        if snapped_z > raw_dock_z + 1e-4 {
            cluster.shift_elevation(snapped_z - raw_dock_z);
        }
        let z_bounds = (
            mast_ground + BLOCK_STEP,
            mast_ground + (super::MAX_HOIST_STEPS as f32) * BLOCK_STEP,
        );
        let (dock_z, dock_reach) = cluster.docking_posture(mast.0, mast.1, step, z_bounds)?;
        if cluster.overlaps_columns(obstructed) {
            return None;
        }
        next_arm.dock_mast(mast_ground, dock_z, dock_reach);
        *arm = next_arm;
        *craft = cluster;
        Some(None)
    }
}

/// Read-only collaborator querying aimed empty magnetic flanges / crane arms and capturing mounted blueprints (`1` field).
pub(super) struct RigBlueprintQuery<'a> {
    rigs: &'a HashMap<(i32, i32), GridBody>,
}

impl<'a> RigBlueprintQuery<'a> {
    pub(super) const fn new(rigs: &'a HashMap<(i32, i32), GridBody>) -> Self {
        Self { rigs }
    }

    pub(super) fn find_aimed(self, u: i32, v: i32, ray: SurfaceSightRay, frame: &SurfaceFrame) -> Option<(i32, i32)> {
        if let Some((&mast, _)) = self
            .rigs
            .iter()
            .find(|(&(mu, mv), r)| r.flange().is_some_and(|f| f.aimed_empty_boom(mu, mv, u, v)))
        {
            return Some(mast);
        }
        (1..=60).find_map(|step| {
            let sample = ray.sample_point((step as f32) * 0.08);
            let (su, sv) = frame.decompose(sample);
            let (ru, rv) = GridCell::at_planar(su, sv).feed_coordinates(|gu, gv| (gu, gv));
            self.rigs
                .iter()
                .find_map(|(&(mu, mv), r)| r.flange().is_some_and(|f| f.aimed_empty_boom(mu, mv, ru, rv)).then_some((mu, mv)))
        })
    }

    pub(super) fn capture(
        self,
        (u, v, layer_elev): (i32, i32, f32),
        (eu, ev): (f32, f32),
        frame: &SurfaceFrame,
    ) -> Option<CraftBlueprint> {
        self.rigs.iter().find_map(|(&(mu, mv), rig)| {
            let flange = rig.flange()?;
            let hit = !rig.structure().vacant()
                && (rig.medium_at(u, v, layer_elev).is_some()
                    || flange.boom_or_craft_at(mu, mv, u, v)
                    || ((u, v) == (mu, mv) && flange.occupies_mast_layer(layer_elev)));
            hit.then(|| {
                flange
                    .capture_blueprint(eu, ev, frame)
                    .map(|bp| bp.with_signs(rig.blueprint().signs().to_vec()))
            })
            .flatten()
        })
    }
}

/// Collaborator releasing, adjusting, or mounting blueprints on `MagneticFlange` `GridBody`s (`1` field).
pub(super) struct FlangeRelease<'a> {
    rigs: &'a mut HashMap<(i32, i32), GridBody>,
}

impl<'a> FlangeRelease<'a> {
    pub(super) fn new(rigs: &'a mut HashMap<(i32, i32), GridBody>) -> Self {
        Self { rigs }
    }

    pub(super) fn deploy_flange(self, u: i32, v: i32, ground_top: f32, spec: ModuleSpec) -> bool {
        if self.rigs.contains_key(&(u, v)) {
            return false;
        }
        let mut grid = BrickStructure::untouched();
        let anchor = CellCoord::from_floor(u, v, ground_top + BLOCK_STEP, 0.0);
        if !grid.place_module_at(anchor, spec) {
            return false;
        }
        let body = GridBody::new(
            grid,
            CraftBlueprint::new(CraftIdentity::unassigned(), Vec::new()),
            BodyMotion::planetary_identity(),
            BodyMooring::MagneticFlange(RigArm::magnetic_flange(ground_top, spec.turn().code())),
        );
        self.rigs.insert((u, v), body);
        true
    }

    pub(super) fn adjust_at(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        (u, v): (i32, i32),
        delta_steps: i32,
        rotate_quarter: bool,
    ) -> bool {
        let target_mast = if self.rigs.contains_key(&(u, v)) {
            Some((u, v))
        } else {
            self.rigs
                .iter()
                .find_map(|(&(mu, mv), rig)| rig.flange()?.boom_or_craft_at(mu, mv, u, v).then_some((mu, mv)))
        };
        let Some(mast) = target_mast else { return false };
        let Some(rig) = self.rigs.get_mut(&mast) else { return false };
        rig.with_flange_mut(|mut f| {
            f.adjust(mast, delta_steps, rotate_quarter, |cu, cv| {
                (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
            })
        })
        .unwrap_or(false)
    }

    pub(super) fn board_drivable(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        target: (i32, i32, f32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> Option<VehicleAssembly> {
        self.rigs.iter_mut().find_map(|(&mast, rig)| {
            rig.with_flange_mut(|mut f| {
                f.release_drivable(mast, target, ray, frame, |cu, cv| {
                    (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
                })
            })
            .flatten()
        })
    }

    pub(super) fn unlock_flange(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        (u, v): (i32, i32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> Option<VehicleAssembly> {
        let mast = self.rigs.iter().find_map(|(&(mu, mv), rig)| {
            let flange = rig.flange()?;
            let low_profile = rig.rig_arm().is_some_and(|a| a.reach_steps() == 0);
            (low_profile && ((u, v) == (mu, mv) || flange.boom_or_craft_at(mu, mv, u, v))).then_some((mu, mv))
        })?;
        let mut rig = self.rigs.remove(&mast)?;
        rig.with_flange_mut(|mut f| {
            f.unlock_any_assembly(mast, ray, frame, |cu, cv| {
                (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
            })
        })
        .flatten()
    }

    pub(super) fn mount_blueprint(
        self,
        mast: (i32, i32),
        blueprint: &CraftBlueprint,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        obstructed: impl Fn(i32, i32) -> bool,
    ) -> Option<(i32, i32)> {
        let mut rig = self.rigs.remove(&mast)?;
        let other_rigs = &*self.rigs;
        let mounted = rig
            .with_flange_hoist(|h| {
                h.mount_blueprint(
                    mast,
                    blueprint,
                    frame,
                    |cu, cv| (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP,
                    |cu, cv| {
                        obstructed(cu, cv)
                            || other_rigs.iter().any(|(&(ou, ov), r)| {
                                (ou, ov) == (cu, cv) || r.structure().present_at(cu, cv)
                            })
                    },
                )
            })
            .flatten();
        let final_mast = mounted.map(|rel| rel.unwrap_or(mast));
        self.rigs.insert(final_mast.unwrap_or(mast), rig);
        final_mast
    }

    pub(super) fn adjust_joystick_at(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        mast: (i32, i32),
        stick: super::RigJoystick,
        delta_steps: i32,
    ) -> Option<(i32, i32)> {
        let rig = self.rigs.get_mut(&mast)?;
        let changed = rig
            .with_flange_mut(|mut f| {
                f.adjust_joystick(mast, stick, delta_steps, |cu, cv| {
                    (shafts.elevation_at(strata, cu, cv) as f32) * BLOCK_STEP
                })
            })
            .unwrap_or(false);
        changed.then_some(mast)
    }
}
