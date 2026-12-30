use std::collections::HashMap;
use glam::Vec3;
use crate::MeshTarget;
use crate::block::{BlockMedium, GridCell};
use crate::frame::SurfaceFrame;
use crate::grid_body::{GridBody, GridFleet};
use super::super::super::{
    MoldedStructure, NaturalStrata, ShaftExcavation, SurfaceSightRay, TurfScars, VehicleAssembly,
};
use super::RigRegistry;

/// Collaborator reconnecting a nearby settled `GridBody` onto a vacant magnetic flange (`2` fields).
pub(super) struct SeatedCarMount<'a> {
    rigs: &'a mut HashMap<(i32, i32), GridBody>,
    fleet: &'a mut GridFleet,
}

impl<'a> SeatedCarMount<'a> {
    pub(super) fn new(rigs: &'a mut HashMap<(i32, i32), GridBody>, fleet: &'a mut GridFleet) -> Self {
        Self { rigs, fleet }
    }

    pub(super) fn reconnect(
        self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        mast: (i32, i32),
        ray: SurfaceSightRay,
        frame: &SurfaceFrame,
    ) -> Option<VehicleAssembly> {
        if !self.rigs.get(&mast).is_some_and(|r| r.structure().vacant()) {
            return None;
        }
        let eye_world = ray.sample_point(0.0);
        let (eu, ev) = frame.decompose(eye_world);
        let parked = self.fleet.take_cluster_near(strata, shafts, eye_world, 5.0)?;
        let mut rig = self.rigs.remove(&mast)?;
        let res = rig.with_flange_hoist(|h| h.mount_parked(mast, parked, (eu, ev), frame))?;
        match res {
            Ok((relocated, origin, heading)) => {
                self.rigs.insert(relocated.unwrap_or(mast), rig);
                Some(VehicleAssembly::new(origin, frame.orientation(), heading, Vec::new()))
            }
            Err(_) => {
                self.rigs.insert(mast, rig);
                None
            }
        }
    }
}

impl MoldedStructure for RigRegistry {
    fn vacant(&self) -> bool {
        self.rigs.is_empty()
    }

    fn present_at(&self, u: i32, v: i32) -> bool {
        self.rigs.contains_key(&(u, v)) || self.rigs.values().any(|r| r.structure().present_at(u, v))
    }

    fn covers_ground_at(&self, u: i32, v: i32, ground_top: f32) -> bool {
        self.rigs.iter().any(|(&(mu, mv), rig)| {
            let Some(arm) = rig.rig_arm() else {
                return false;
            };
            let reach = if arm.reach_steps() > 0 { super::super::PLINTH_CELL_RADIUS } else { 0 };
            (u - mu).abs() <= reach
                && (v - mv).abs() <= reach
                && (arm.ground_top() - ground_top).abs() <= 0.55
        })
    }

    fn top_steps_at(&self, u: i32, v: i32, floor_steps: i32) -> i32 {
        self.rigs.values().fold(floor_steps, |acc, r| r.structure().top_steps_at(u, v, acc))
    }

    fn constrain_support(&self, cell: GridCell, planar: (f32, f32), h: f32, span: (f32, f32)) -> f32 {
        self.rigs.iter().fold(h, |acc, (&(mu, mv), r)| {
            r.flange().map_or(acc, |f| f.constrain_at(mu, mv, cell, planar, acc, span))
        })
    }

    fn layer_occupied_at(&self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.rigs
            .iter()
            .any(|(&(mu, mv), r)| r.flange().is_some_and(|f| f.layer_occupied_at(mu, mv, u, v, layer_elev)))
    }

    fn locked_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> bool {
        false
    }

    fn medium_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        if let Some(med) = self.rigs.values().find_map(|r| r.structure().medium_at(u, v, layer_elev)) {
            return Some(med);
        }
        if self
            .rigs
            .iter()
            .any(|(&(mu, mv), r)| r.flange().is_some_and(|f| f.occupies_ladder_at(mu, mv, u, v, layer_elev)))
        {
            return Some(BlockMedium::BoardingLadder);
        }
        if self
            .rigs
            .get(&(u, v))
            .and_then(GridBody::flange)
            .is_some_and(|f| f.occupies_mast_layer(layer_elev))
        {
            return Some(BlockMedium::CantileverRig);
        }
        self.rigs
            .iter()
            .any(|(&(mu, mv), r)| r.flange().is_some_and(|f| f.occupies_desk_at(mu, mv, u, v, layer_elev)))
            .then_some(BlockMedium::CantileverRig)
    }

    fn surface_coat_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::SurfaceCoat> {
        self.rigs.values().find_map(|r| r.structure().surface_coat_at(u, v, layer_elev))
    }

    fn hull_integrity_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::HullIntegrity> {
        self.rigs.values().find_map(|r| r.structure().hull_integrity_at(u, v, layer_elev))
    }

    fn hit_top_at(&self, cu: i32, cv: i32, u: f32, v: f32, ray_elev: f32) -> Option<f32> {
        self.rigs
            .iter()
            .find_map(|(&(mu, mv), rig)| rig.flange()?.hit_boom_or_craft(mu, mv, (cu, cv), (u, v), ray_elev))
    }

    fn perch_at(&self, u: i32, v: i32, layer_elev: f32, eu: f32, ev: f32, frame: &SurfaceFrame) -> Option<VehicleAssembly> {
        use crate::relief::{CockpitSeatPerch, HelmOrientedPerch, SurfacePerch as _};
        self.rigs.values().find_map(|r| {
            CockpitSeatPerch::new(HelmOrientedPerch::new(r.structure(), frame), r.structure(), frame)
                .resolve(u, v, layer_elev, (eu, ev))
        })
    }

    fn tripod_hub(&self, frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        self.rigs.values().find_map(|r| r.structure().tripod_hub(frame))
    }

    fn emit_at(&self, cell: GridCell, frame: &SurfaceFrame, _colors: (Vec3, Vec3), _scars: &TurfScars, target: &mut dyn MeshTarget) -> bool {
        let mut emitted = false;
        for (&(mu, mv), rig) in &self.rigs {
            if rig.flange().is_some_and(|f| f.emit_mast(mu, mv, cell, frame, target)) {
                emitted = true;
            }
        }
        emitted
    }
}
