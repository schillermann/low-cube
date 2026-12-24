use glam::Vec3;
use world::{CraftIdentity, PlanetaryWorld};
use super::kinematics::{CabinState, DeckMotion};

const CABIN_BODY_RADIUS: f32 = 0.22;
const CABIN_DIAG_RADIUS: f32 = 0.155;
const SHIN_CLEARANCE_ABOVE_FEET: f32 = 0.14;
const WALL_CLEARANCE_ABOVE_FEET: f32 = 0.52;
const CHEST_ABOVE_WAIST: f32 = 0.36;
const EYE_ABOVE_WAIST: f32 = 0.78;
const CROWN_ABOVE_WAIST: f32 = 0.92;
const FLOOR_CLEARANCE_ABOVE_FEET: f32 = 0.04;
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

    fn planar_hits(&self, center: Vec3, y: f32) -> u8 {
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
        probes
            .into_iter()
            .filter(|&pt| self.world.craft_local_solid(self.craft, pt))
            .count() as u8
    }

    fn body_hits(&self, pos: Vec3) -> u8 {
        let foot_y = pos.y - self.player_height;
        let levels = [
            foot_y + SHIN_CLEARANCE_ABOVE_FEET,
            foot_y + WALL_CLEARANCE_ABOVE_FEET,
            pos.y,
            pos.y + CHEST_ABOVE_WAIST,
            pos.y + EYE_ABOVE_WAIST,
            pos.y + CROWN_ABOVE_WAIST,
        ];
        levels
            .into_iter()
            .fold(0u8, |acc, y| acc.saturating_add(self.planar_hits(pos, y)))
    }

    fn ceiling_obstructed(&self, pos: Vec3) -> bool {
        self.planar_hits(pos, pos.y + CROWN_ABOVE_WAIST) > 0
            || self.planar_hits(pos, pos.y + EYE_ABOVE_WAIST) > 0
    }

    fn floor_obstructed(&self, pos: Vec3) -> bool {
        self.planar_hits(pos, pos.y - self.player_height + FLOOR_CLEARANCE_ABOVE_FEET) > 0
    }

    fn step_segment(&self, prev_pos: Vec3, target: Vec3, vel: &mut Vec3) -> Vec3 {
        let mut resolved = prev_pos;
        let mut base_hits = self.body_hits(resolved);
        let try_x = Vec3::new(target.x, resolved.y, resolved.z);
        let hits_x = self.body_hits(try_x);
        if hits_x == 0 || hits_x < base_hits {
            resolved.x = target.x;
            base_hits = hits_x;
        } else {
            vel.x = 0.0;
        }

        let try_z = Vec3::new(resolved.x, resolved.y, target.z);
        let hits_z = self.body_hits(try_z);
        if hits_z == 0 || hits_z < base_hits {
            resolved.z = target.z;
            base_hits = hits_z;
        } else {
            vel.z = 0.0;
        }

        let try_y = Vec3::new(resolved.x, target.y, resolved.z);
        let hits_y = self.body_hits(try_y);
        if target.y > prev_pos.y && (self.ceiling_obstructed(try_y) || (hits_y > 0 && hits_y >= base_hits)) {
            vel.y = vel.y.min(0.0);
        } else if target.y < prev_pos.y && (self.floor_obstructed(try_y) || (hits_y > 0 && hits_y >= base_hits)) {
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
