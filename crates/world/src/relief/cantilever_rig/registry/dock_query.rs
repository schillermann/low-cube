use std::collections::HashMap;
use glam::Vec3;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use crate::grid_body::{GridBody, GridFleet};
use super::super::super::{CraftIdentity, MoldedStructure};
use super::super::{
    DeskControlCue, MAX_CRANE_DOCK_ALTITUDE, MAX_CRANE_DOCK_RADIUS, RigJoystick,
};

pub(super) fn mast_world_point(mast: (i32, i32), ground_top: f32, frame: &SurfaceFrame) -> Vec3 {
    let (mx, my) = GridCell::new(mast.0, mast.1).center();
    frame.point_at(mx, my, ground_top)
}

pub(super) fn within_dock_envelope(mast_world: Vec3, probe: Vec3, frame: &SurfaceFrame) -> Option<f32> {
    let (mu, mv) = frame.decompose(mast_world);
    let (pu, pv) = frame.decompose(probe);
    let planar = (pu - mu).hypot(pv - mv);
    let vert = frame.elevation_of(probe) - frame.elevation_of(mast_world);
    let ok = planar <= MAX_CRANE_DOCK_RADIUS && (-1.5..=MAX_CRANE_DOCK_ALTITUDE).contains(&vert);
    ok.then_some(planar)
}

pub(super) fn turn_toward(mast_world: Vec3, target_world: Vec3, frame: &SurfaceFrame) -> u8 {
    let (mu, mv) = frame.decompose(mast_world);
    let (tu, tv) = frame.decompose(target_world);
    let (du, dv) = (tu - mu, tv - mv);
    if du.abs() >= dv.abs() {
        if du >= 0.0 { 0 } else { 2 }
    } else if dv >= 0.0 {
        1
    } else {
        3
    }
}

pub(super) fn nearest_parked_id(fleet: &GridFleet, mast_world: Vec3, frame: &SurfaceFrame) -> Option<(CraftIdentity, Vec3)> {
    fleet
        .bodies()
        .iter()
        .filter(|b| b.blueprint().drivable() && b.identity().assigned())
        .filter_map(|b| {
            let origin = b.pose().origin();
            within_dock_envelope(mast_world, origin, frame).map(|d| (d, b.identity(), origin))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id, origin)| (id, origin))
}

/// Read-only collaborator querying aimed crane desk controls and realistic vacant-crane docking range (`2` fields).
pub(super) struct CraneDockQuery<'a> {
    rigs: &'a HashMap<(i32, i32), GridBody>,
    fleet: &'a GridFleet,
}

impl<'a> CraneDockQuery<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(rigs: &'a HashMap<(i32, i32), GridBody>, fleet: &'a GridFleet) -> Self {
        Self { rigs, fleet }
    }

    pub(super) fn aimed_control(self, frame: &SurfaceFrame, eye: Vec3, dir: Vec3) -> Option<(DeskControlCue, Vec3)> {
        self.rigs.iter().find_map(|(&mast, rig)| {
            let (stick, anchor) = rig.flange()?.hit_joystick_anchor(mast.0, mast.1, frame, eye, dir)?;
            let cue = match stick {
                RigJoystick::Hoist => DeskControlCue::HoistStick,
                RigJoystick::Reach => DeskControlCue::ReachStick,
                RigJoystick::Slew => DeskControlCue::SlewStick,
                RigJoystick::MagLock => {
                    if !rig.structure().vacant() {
                        DeskControlCue::MagLockUndock
                    } else {
                        let ground = rig.rig_arm().map_or(0.0, |a| a.ground_top());
                        let mast_world = mast_world_point(mast, ground, frame);
                        if nearest_parked_id(self.fleet, mast_world, frame).is_some() {
                            DeskControlCue::MagLockDock
                        } else {
                            DeskControlCue::MagLockNoTarget
                        }
                    }
                }
            };
            Some((cue, anchor))
        })
    }

    pub(super) fn collect_terminals(
        self,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        out: &mut Vec<crate::CraneTerminal>,
    ) {
        for (&mast, rig) in self.rigs {
            let Some(arm) = rig.rig_arm() else {
                continue;
            };
            let Some((screen, hoist_on_right)) = arm.geometry().terminal_screen(GridCell::new(mast.0, mast.1), frame) else {
                continue;
            };
            if (screen.center() - eye).length_squared() > 32.0 * 32.0 {
                continue;
            }
            let active = rig.flange().and_then(|f| f.hit_joystick_anchor(mast.0, mast.1, frame, eye, dir)).map(|(s, _)| s);
            let clamp = if !rig.structure().vacant() {
                crate::ClampReadout::Docked
            } else {
                let mast_world = mast_world_point(mast, arm.ground_top(), frame);
                if nearest_parked_id(self.fleet, mast_world, frame).is_some() {
                    crate::ClampReadout::TargetInRange
                } else {
                    crate::ClampReadout::NoTarget
                }
            };
            let metrics = crate::CraneMetrics::new(
                arm.hoist_meters(),
                arm.reach_meters(),
                arm.slew_degrees(),
                hoist_on_right,
            );
            out.push(crate::CraneTerminal::new(screen, metrics, active, clamp));
        }
    }

    pub(super) fn nearby_vacant_crane(self, frame: &SurfaceFrame, craft_origin: Vec3) -> Option<f32> {
        self.rigs
            .iter()
            .filter_map(|(&mast, rig)| {
                let arm = rig.rig_arm()?;
                if arm.reach_steps() <= 0 || arm.slewing() || !rig.structure().vacant() {
                    return None;
                }
                let mast_world = mast_world_point(mast, arm.ground_top(), frame);
                within_dock_envelope(mast_world, craft_origin, frame)
            })
            .min_by(f32::total_cmp)
    }
}

impl super::RigRegistry {
    pub fn aimed_control(&self, fleet: &GridFleet, frame: &SurfaceFrame, eye: Vec3, dir: Vec3) -> Option<(DeskControlCue, Vec3)> {
        CraneDockQuery::new(&self.rigs, fleet).aimed_control(frame, eye, dir)
    }

    pub fn collect_terminals(
        &self,
        fleet: &GridFleet,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        out: &mut Vec<crate::CraneTerminal>,
    ) {
        CraneDockQuery::new(&self.rigs, fleet).collect_terminals(frame, eye, dir, out);
    }

    pub fn inscribe_vessel_sign(
        &mut self,
        craft: CraftIdentity,
        local: (i32, i32, i32),
        inscription: crate::SignInscription,
    ) -> bool {
        if let Some(rig) = self.rigs.values_mut().find(|r| r.identity() == craft) {
            rig.blueprint_mut().inscribe_sign(local, inscription);
            return true;
        }
        false
    }

    pub fn vessel_sign(&self, craft: CraftIdentity, local: (i32, i32, i32)) -> Option<crate::SignInscription> {
        self.rigs
            .values()
            .find(|r| r.identity() == craft)
            .map(|r| r.blueprint().sign_at(local))
    }

    pub fn nearby_vacant_crane(&self, fleet: &GridFleet, frame: &SurfaceFrame, craft_origin: Vec3) -> Option<f32> {
        CraneDockQuery::new(&self.rigs, fleet).nearby_vacant_crane(frame, craft_origin)
    }

    pub fn toggle_clamp(
        &mut self,
        fleet: &mut GridFleet,
        strata: &super::super::super::NaturalStrata,
        shafts: &super::super::super::ShaftExcavation,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> (super::RigClampOutcome, Option<(i32, i32)>) {
        super::docking::CraneClampDock::new(&mut self.rigs, fleet).toggle_at(strata, shafts, frame, eye, dir)
    }

    pub fn undock_at_mast(
        &mut self,
        fleet: &mut GridFleet,
        strata: &super::super::super::NaturalStrata,
        shafts: &super::super::super::ShaftExcavation,
        frame: &SurfaceFrame,
        mast_world: Vec3,
    ) -> Option<(super::super::super::VehicleAssembly, (i32, i32))> {
        super::docking::CraneClampDock::new(&mut self.rigs, fleet).undock_at_mast(strata, shafts, frame, mast_world)
    }

    pub fn dock_assembly(
        &mut self,
        fleet: &mut GridFleet,
        strata: &super::super::super::NaturalStrata,
        shafts: &super::super::super::ShaftExcavation,
        frame: &SurfaceFrame,
        assembly: &super::super::super::VehicleAssembly,
    ) -> Option<(super::super::super::VehicleAssembly, (i32, i32), Vec3)> {
        super::docking::CraneClampDock::new(&mut self.rigs, fleet).dock_assembly(strata, shafts, frame, assembly)
    }

    pub fn dock_craft_by_id(
        &mut self,
        fleet: &mut GridFleet,
        strata: &super::super::super::NaturalStrata,
        shafts: &super::super::super::ShaftExcavation,
        frame: &SurfaceFrame,
        craft: super::super::super::CraftIdentity,
        rig_origin: Vec3,
        fallback: Option<&super::super::super::CraftBlueprint>,
    ) -> Option<(i32, i32)> {
        super::docking::CraneClampDock::new(&mut self.rigs, fleet).dock_craft_by_id(
            strata, shafts, frame, craft, rig_origin, fallback,
        )
    }
}
