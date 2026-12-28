use glam::Vec3;
use crate::block::{BlockMedium, BlockMold};
use crate::relief::{
    AimedFace, CraftBlueprint, HullVolume, PlannedMount, SurfaceSightRay,
};
use super::hull_edit::HullSurvey;
use super::sight::{FleetSight, SightBody};
use super::GridBody;

const ORBITAL_INTERACT_REACH: f32 = 3.8;

/// Read-only sight, coating, hologram, and solid-hull survey over orbital `GridBody`s (`1` field).
pub struct OrbitalFleetSurvey<'a> {
    bodies: &'a [GridBody],
}

impl<'a> OrbitalFleetSurvey<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bodies: &'a [GridBody]) -> Self {
        Self { bodies }
    }

    pub fn aimed_face(&self, eye: Vec3, direction: Vec3) -> Option<(f32, AimedFace)> {
        if self.bodies.is_empty() {
            return None;
        }
        FleetSight::new(self.bodies).strike(SurfaceSightRay::new(eye, direction), ORBITAL_INTERACT_REACH)
    }

    pub fn aimed_medium(&self, eye: Vec3, direction: Vec3) -> Option<(f32, BlockMedium)> {
        self.aimed_face(eye, direction).map(|(t, face)| (t, face.medium()))
    }

    pub fn aimed_coat(&self, eye: Vec3, direction: Vec3) -> Option<crate::SurfaceCoat> {
        for body in self.bodies {
            let survey = HullSurvey::new(body.structure(), body.blueprint(), body.pose());
            if let Some(coat) = survey.aimed_coat(eye, direction) {
                return Some(coat);
            }
        }
        None
    }

    pub fn aimed_integrity(&self, eye: Vec3, direction: Vec3) -> Option<crate::HullIntegrity> {
        for body in self.bodies {
            let survey = HullSurvey::new(body.structure(), body.blueprint(), body.pose());
            if let Some(integrity) = survey.aimed_integrity(eye, direction) {
                return Some(integrity);
            }
        }
        None
    }

    pub fn plan_molded(
        &self,
        eye: Vec3,
        direction: Vec3,
        avatar_pos: Vec3,
        mold: BlockMold,
    ) -> Option<PlannedMount> {
        for body in self.bodies {
            let survey = HullSurvey::new(body.structure(), body.blueprint(), body.pose());
            if let Some(plan) = survey.plan_molded(eye, direction, avatar_pos, mold) {
                return Some(plan);
            }
        }
        None
    }

    pub fn capture_blueprint(&self, eye: Vec3, direction: Vec3) -> Option<CraftBlueprint> {
        let ray = SurfaceSightRay::new(eye, direction);
        let mut best: Option<(f32, &GridBody)> = None;
        for body in self.bodies {
            if let Some((t, _)) = super::sight::PosedGridBody::new(body).strike(ray, ORBITAL_INTERACT_REACH) {
                if best.is_none_or(|(bt, _)| t < bt) {
                    best = Some((t, body));
                }
            }
        }
        best.map(|(_, body)| body.blueprint().clone())
    }

    /// Evaluates exterior and interior solid hull volume (honoring open hatches) for EVA collision and line-of-sight.
    pub fn solid_at(&self, world_point: Vec3) -> bool {
        self.hull_velocity_at(world_point).is_some()
    }

    /// Evaluates the world-space surface velocity (`v + omega × r`) of a solid orbital hull touching `world_point`.
    pub fn hull_velocity_at(&self, world_point: Vec3) -> Option<Vec3> {
        for body in self.bodies {
            let local = body.pose().local_point_of(world_point);
            if local.length_squared() <= 4_096.0 && HullVolume::new(body.blueprint()).local_solid(local) {
                let world_omega = body.pose().hull_rotation() * body.deck_dynamics().local_omega();
                let arm = world_point - body.pose().origin();
                return Some(body.motion().linear_vel() + world_omega.cross(arm));
            }
        }
        None
    }

    /// Returns the ship-up normal when `world_point` lies inside an open airlock approach corridor.
    pub fn open_hatch_up_near(&self, world_point: Vec3) -> Option<Vec3> {
        for body in self.bodies {
            let local = body.pose().local_point_of(world_point);
            if local.length_squared() <= 4_096.0 && HullVolume::new(body.blueprint()).open_hatch_approach(local) {
                return Some(body.pose().normal().normalize_or_zero());
            }
        }
        None
    }

    /// Resolves world-space body capsule `(a, b, radius)` against all nearby orbital hulls, returning push-out vector.
    pub fn resolve_hull_capsule(&self, a: Vec3, b: Vec3, radius: f32) -> Vec3 {
        let mut total = Vec3::ZERO;
        for body in self.bodies {
            let pose = body.pose();
            let la = pose.local_point_of(a + total);
            let lb = pose.local_point_of(b + total);
            if la.length_squared() > 4_096.0 && lb.length_squared() > 4_096.0 {
                continue;
            }
            let local_push = HullVolume::new(body.blueprint()).resolve_capsule(la, lb, radius);
            if local_push.length_squared() > 1e-10 {
                total += pose.hull_rotation() * local_push;
            }
        }
        total
    }
}

/// Mutable orbital hull editing, coating, and hatch/beacon signal mason over `GridBody`s (`1` field).
pub struct OrbitalFleetMason<'a> {
    bodies: &'a mut [GridBody],
}

impl<'a> OrbitalFleetMason<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(bodies: &'a mut [GridBody]) -> Self {
        Self { bodies }
    }

    pub fn place_molded(&mut self, eye: Vec3, dir: Vec3, mold: BlockMold) -> bool {
        for body in self.bodies.iter_mut() {
            if body.hull_mason().place_molded(eye, dir, mold) {
                return true;
            }
        }
        false
    }

    pub fn place_scaled(&mut self, eye: Vec3, dir: Vec3, spec: crate::brick_arena::ModuleSpec) -> bool {
        for body in self.bodies.iter_mut() {
            if body.hull_mason().place_scaled(eye, dir, spec) {
                return true;
            }
        }
        false
    }

    pub fn harvest(&mut self, eye: Vec3, dir: Vec3) -> Option<BlockMedium> {
        for body in self.bodies.iter_mut() {
            if let Some(med) = body.hull_mason().harvest(eye, dir) {
                return Some(med);
            }
        }
        None
    }

    pub fn coat_aimed(&mut self, eye: Vec3, direction: Vec3, coat: crate::SurfaceCoat) -> bool {
        for body in self.bodies.iter_mut() {
            if body.hull_mason().coat(eye, direction, coat) {
                return true;
            }
        }
        false
    }

    pub fn weld_aimed(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        for body in self.bodies.iter_mut() {
            if let Some(atom) = body.hull_mason().revise_aimed(eye, direction, |a| a.integrity().weldable().then(|| a.welded())) {
                return Some(atom.medium());
            }
        }
        None
    }

    pub fn damage_aimed(&mut self, eye: Vec3, direction: Vec3) -> Option<crate::HullIntegrity> {
        for body in self.bodies.iter_mut() {
            if let Some(atom) = body.hull_mason().revise_aimed(eye, direction, |a| (!a.integrity().frame()).then(|| a.damaged())) {
                return Some(atom.integrity());
            }
        }
        None
    }

    pub fn apply_signal(&mut self, world_pos: Vec3, command: crate::SignalCommand) -> Option<bool> {
        for body in self.bodies.iter_mut() {
            if let Some(state) = body.hull_mason().apply_signal(world_pos, command) {
                return Some(state);
            }
        }
        None
    }
}
