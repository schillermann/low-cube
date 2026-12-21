use glam::Vec3;
use world::{CraftIdentity, PlanetaryWorld};
use super::kinematics::{CabinState, DeckMotion};

const CABIN_BODY_RADIUS: f32 = 0.22;
const CABIN_DIAG_RADIUS: f32 = 0.155;
const WALL_CLEARANCE_ABOVE_FEET: f32 = 0.52;
const MID_TORSO_ABOVE_FEET: f32 = 0.85;
const FLOOR_CLEARANCE_ABOVE_FEET: f32 = 0.04;
const CROWN_MARGIN: f32 = 0.14;
const MAX_WALL_SUBSTEP: f32 = 0.18;

/// `DeckMotion` decorator enforcing 3D ship-local bulkhead, wall, sealed-hatch, floor, and ceiling collision (`4` fields).
pub(super) struct HullCabinWalls<'a, M> {
    inner: M,
    craft: CraftIdentity,
    player_height: f32,
    world: &'a dyn PlanetaryWorld,
}

impl<'a, M> HullCabinWalls<'a, M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        inner: M,
        craft: CraftIdentity,
        player_height: f32,
        world: &'a dyn PlanetaryWorld,
    ) -> Self {
        Self { inner, craft, player_height, world }
    }

    fn planar_solid(&self, center: Vec3, y: f32) -> bool {
        let (r, d) = (CABIN_BODY_RADIUS, CABIN_DIAG_RADIUS);
        let probes = [
            Vec3::new(center.x, y, center.z),
            Vec3::new(center.x + r, y, center.z),
            Vec3::new(center.x - r, y, center.z),
            Vec3::new(center.x, y, center.z + r),
            Vec3::new(center.x, y, center.z - r),
            Vec3::new(center.x + d, y, center.z + d),
            Vec3::new(center.x + d, y, center.z - d),
            Vec3::new(center.x - d, y, center.z + d),
            Vec3::new(center.x - d, y, center.z - d),
        ];
        probes.into_iter().any(|pt| self.world.craft_local_solid(self.craft, pt))
    }

    fn wall_obstructed(&self, pos: Vec3) -> bool {
        let foot_y = pos.y - self.player_height;
        let torso_y = foot_y + WALL_CLEARANCE_ABOVE_FEET;
        let mid_y = foot_y + MID_TORSO_ABOVE_FEET;
        let head_y = pos.y + CROWN_MARGIN;
        self.planar_solid(pos, torso_y)
            || self.planar_solid(pos, mid_y)
            || self.planar_solid(pos, head_y)
    }

    fn ceiling_obstructed(&self, pos: Vec3) -> bool {
        self.planar_solid(pos, pos.y + CROWN_MARGIN)
    }

    fn floor_obstructed(&self, pos: Vec3) -> bool {
        self.planar_solid(pos, pos.y - self.player_height + FLOOR_CLEARANCE_ABOVE_FEET)
    }

    fn step_segment(&self, prev_pos: Vec3, target: Vec3, vel: &mut Vec3) -> Vec3 {
        let mut resolved = prev_pos;
        let try_x = Vec3::new(target.x, resolved.y, resolved.z);
        if !self.wall_obstructed(try_x) {
            resolved.x = target.x;
        } else {
            vel.x = 0.0;
        }

        let try_z = Vec3::new(resolved.x, resolved.y, target.z);
        if !self.wall_obstructed(try_z) {
            resolved.z = target.z;
        } else {
            vel.z = 0.0;
        }

        let try_y = Vec3::new(resolved.x, target.y, resolved.z);
        if target.y > prev_pos.y && self.ceiling_obstructed(try_y) {
            vel.y = vel.y.min(0.0);
        } else if target.y < prev_pos.y && self.floor_obstructed(try_y) {
            vel.y = vel.y.max(0.0);
        } else {
            resolved.y = target.y;
        }
        resolved
    }
}

impl<M: DeckMotion> DeckMotion for HullCabinWalls<'_, M> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        let (prev_pos, _, _) = state.transfer(|p, v, u| (p, v, u));
        let cand = self.inner.advance(state, dt);
        let (cand_pos, mut vel, up) = cand.transfer(|p, v, u| (p, v, u));
        let delta = cand_pos - prev_pos;
        let steps = ((delta.length() / MAX_WALL_SUBSTEP).ceil() as usize).clamp(1, 8);
        let mut resolved = prev_pos;
        for step in 1..=steps {
            let frac = (step as f32) / (steps as f32);
            let target = prev_pos + delta * frac;
            resolved = self.step_segment(resolved, target, &mut vel);
        }
        CabinState::new(resolved, vel, up)
    }
}
