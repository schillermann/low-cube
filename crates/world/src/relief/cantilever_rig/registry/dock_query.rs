use std::collections::HashMap;
use glam::Vec3;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use crate::grid_body::{GridBody, GridFleet};
use super::super::super::{CraftIdentity, MoldedStructure};
use super::super::{DeskControlCue, RigArm, RigJoystick};

/// Narrow 1-method visibility contract verifying a line of sight to a 3D world anchor.
pub trait SightLine {
    fn unobstructed(&self, anchor: Vec3) -> bool;
}

/// Read-only collaborator querying aimed crane desk controls and realistic vacant-crane docking range (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct CraneDockQuery<'a> {
    rigs: &'a HashMap<(i32, i32), GridBody>,
    fleet: &'a GridFleet,
}

impl<'a> CraneDockQuery<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(rigs: &'a HashMap<(i32, i32), GridBody>, fleet: &'a GridFleet) -> Self {
        Self { rigs, fleet }
    }

    pub(super) fn nearest_parked(
        self,
        mast: (i32, i32),
        arm: RigArm,
        frame: &SurfaceFrame,
    ) -> Option<CraftIdentity> {
        self.fleet
            .bodies()
            .iter()
            .filter(|b| b.blueprint().drivable() && b.blueprint().crane_dockable() && b.identity().assigned())
            .filter_map(|b| arm.dock_distance(mast, b.pose().origin(), frame).map(|d| (d, b.identity())))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    pub(super) fn nearest_hit(
        self,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        sight: &dyn SightLine,
    ) -> Option<((i32, i32), RigJoystick, Vec3)> {
        self.rigs
            .iter()
            .filter_map(|(&mast, rig)| {
                let (stick, anchor) = rig.flange()?.hit_joystick_anchor(mast.0, mast.1, frame, eye, dir)?;
                sight
                    .unobstructed(anchor)
                    .then_some(((anchor - eye).length_squared(), mast, stick, anchor))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, mast, stick, anchor)| (mast, stick, anchor))
    }

    pub(super) fn aimed_control(
        self,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        sight: &dyn SightLine,
    ) -> Option<(DeskControlCue, Vec3)> {
        let (mast, stick, anchor) = self.nearest_hit(frame, eye, dir, sight)?;
        let rig = self.rigs.get(&mast)?;
        let cue = match stick {
            RigJoystick::Hoist => DeskControlCue::HoistStick,
            RigJoystick::Reach => DeskControlCue::ReachStick,
            RigJoystick::Slew => DeskControlCue::SlewStick,
            RigJoystick::MagLock => {
                if !rig.structure().vacant() {
                    DeskControlCue::MagLockUndock
                } else if rig.rig_arm().is_some_and(|arm| self.nearest_parked(mast, arm, frame).is_some()) {
                    DeskControlCue::MagLockDock
                } else {
                    DeskControlCue::MagLockNoTarget
                }
            }
        };
        Some((cue, anchor))
    }

    pub(super) fn collect_terminals(
        self,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        sight: &dyn SightLine,
        out: &mut Vec<crate::CraneTerminal>,
    ) {
        for (&mast, rig) in self.rigs {
            let Some(arm) = rig.rig_arm() else {
                continue;
            };
            let cell = GridCell::new(mast.0, mast.1);
            let geom = arm.geometry();
            let Some((screen, hoist_on_right)) = geom.terminal_screen(cell, frame) else {
                continue;
            };
            if (screen.center() - eye).length_squared() > 48.0 * 48.0 {
                continue;
            }
            let focus = rig
                .flange()
                .and_then(|f| f.hit_joystick_anchor(mast.0, mast.1, frame, eye, dir))
                .filter(|(_, anchor)| sight.unobstructed(*anchor))
                .map_or(crate::DeskFocus::Idle, |(s, _)| crate::DeskFocus::Aimed(s));
            let clamp = if !rig.structure().vacant() {
                crate::ClampReadout::Docked
            } else if self.nearest_parked(mast, arm, frame).is_some() {
                crate::ClampReadout::TargetInRange
            } else {
                crate::ClampReadout::NoTarget
            };
            let metrics = crate::CraneMetrics::new(
                arm.hoist_meters(),
                arm.reach_meters(),
                arm.slew_degrees(),
                hoist_on_right,
            );
            let readout = crate::DeskReadout::new(focus, clamp);
            let beams = geom.floodlight_beams(cell, frame);
            out.push(crate::CraneTerminal::new(screen, metrics, readout, beams));
        }
    }

    pub(super) fn nearby_vacant_crane(self, frame: &SurfaceFrame, craft_origin: Vec3) -> Option<f32> {
        self.rigs
            .iter()
            .filter_map(|(&mast, rig)| {
                let arm = rig.rig_arm()?;
                if !rig.structure().vacant() {
                    return None;
                }
                arm.dock_distance(mast, craft_origin, frame)
            })
            .min_by(f32::total_cmp)
    }
}

impl super::RigRegistry {
    pub fn craft_solid_at(&self, cu: i32, cv: i32, u: f32, v: f32, elev: f32) -> bool {
        self.rigs.values().any(|r| r.structure().hit_top_at(cu, cv, u, v, elev).is_some())
    }

    pub fn nearest_desk_hit(
        &self,
        fleet: &GridFleet,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        sight: &dyn SightLine,
    ) -> Option<((i32, i32), RigJoystick)> {
        CraneDockQuery::new(&self.rigs, fleet)
            .nearest_hit(frame, eye, dir, sight)
            .map(|(mast, stick, _)| (mast, stick))
    }

    pub fn aimed_control(
        &self,
        fleet: &GridFleet,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        sight: &dyn SightLine,
    ) -> Option<(DeskControlCue, Vec3)> {
        CraneDockQuery::new(&self.rigs, fleet).aimed_control(frame, eye, dir, sight)
    }

    pub fn collect_terminals(
        &self,
        fleet: &GridFleet,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        sight: &dyn SightLine,
        out: &mut Vec<crate::CraneTerminal>,
    ) {
        CraneDockQuery::new(&self.rigs, fleet).collect_terminals(frame, eye, dir, sight, out);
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

    pub fn turntable_spin(&self, frame: &SurfaceFrame, probe: Vec3) -> Option<crate::relief::TurntableSpin> {
        self.rigs
            .iter()
            .find_map(|(&mast, rig)| rig.rig_arm()?.turntable_spin(mast, probe, frame))
    }

    pub fn toggle_clamp_at(
        &mut self,
        fleet: &mut GridFleet,
        strata: &super::super::super::NaturalStrata,
        shafts: &super::super::super::ShaftExcavation,
        frame: &SurfaceFrame,
        mast: (i32, i32),
    ) -> (super::RigClampOutcome, Option<(i32, i32)>) {
        super::docking::CraneClampDock::new(&mut self.rigs, fleet).toggle_at_mast(mast, strata, shafts, frame)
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
