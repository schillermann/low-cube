use glam::Vec3;
use world::{CraftIdentity, VesselPhysics};
use crate::eva_hull::CapsuleSweep;
use super::kinematics::{CabinState, DeckMotion};

const CABIN_CAPSULE_RADIUS: f32 = 0.21;
const CABIN_BOTTOM_CLEARANCE: f32 = 0.04;
const CABIN_CROWN_ABOVE_WAIST: f32 = 0.92;

/// `DeckMotion` decorator enforcing continuous ship-local capsule-vs-AABB bulkhead, wall, sealed-hatch, floor, and ceiling collision (`4` fields).
pub(super) struct HullCabinWalls<'a, M> {
    inner: M,
    craft: CraftIdentity,
    player_height: f32,
    physics: &'a dyn VesselPhysics,
}

impl<'a, M> HullCabinWalls<'a, M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        inner: M,
        craft: CraftIdentity,
        player_height: f32,
        physics: &'a dyn VesselPhysics,
    ) -> Self {
        Self { inner, craft, player_height, physics }
    }

    fn overlap_local(&self, local_pos: Vec3) -> Vec3 {
        let a_local = Vec3::new(
            local_pos.x,
            local_pos.y - self.player_height + CABIN_BOTTOM_CLEARANCE + CABIN_CAPSULE_RADIUS,
            local_pos.z,
        );
        let b_local = Vec3::new(
            local_pos.x,
            local_pos.y + CABIN_CROWN_ABOVE_WAIST - CABIN_CAPSULE_RADIUS,
            local_pos.z,
        );
        self.physics.resolve_craft_capsule_local(self.craft, a_local, b_local, CABIN_CAPSULE_RADIUS)
    }
    fn step_up_ledge(&self, prev_pos: Vec3, delta: Vec3, cand_vel: Vec3, flat_pos: Vec3) -> Option<(Vec3, Vec3)> {
        let horiz = Vec3::new(delta.x, 0.0, delta.z);
        let req_len = horiz.length();
        if req_len <= 1e-4 {
            return None;
        }
        let flat_horiz = Vec3::new(flat_pos.x - prev_pos.x, 0.0, flat_pos.z - prev_pos.z).length();
        if flat_horiz >= req_len * 0.65 {
            return None;
        }
        let lifted = prev_pos + Vec3::Y * 0.56;
        if self.overlap_local(lifted).length_squared() > 1e-8 {
            return None;
        }
        let (stepped, stepped_vel) = CapsuleSweep::cabin().slide(lifted, horiz, cand_vel, |p| self.overlap_local(p));
        let step_horiz = Vec3::new(stepped.x - prev_pos.x, 0.0, stepped.z - prev_pos.z).length();
        if step_horiz <= flat_horiz + 1e-3 {
            return None;
        }
        let probe_ahead = stepped + (horiz / req_len) * CABIN_CAPSULE_RADIUS;
        let floor_y = self
            .physics
            .deck_floor_y(self.craft, stepped, self.player_height)
            .into_iter()
            .chain(self.physics.deck_floor_y(self.craft, probe_ahead, self.player_height))
            .fold(f32::NEG_INFINITY, f32::max);
        if floor_y.is_finite() && floor_y <= prev_pos.y + 0.58 && floor_y >= prev_pos.y + 0.10 {
            Some((Vec3::new(stepped.x, floor_y, stepped.z), Vec3::new(stepped_vel.x, 0.0, stepped_vel.z)))
        } else {
            None
        }
    }
}

impl<M: DeckMotion> DeckMotion for HullCabinWalls<'_, M> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        let (prev_pos, _, _) = state.transfer(|p, v, u| (p, v, u));
        let (cand_pos, cand_vel, up) = self.inner.advance(state, dt).transfer(|p, v, u| (p, v, u));
        let delta = cand_pos - prev_pos;
        let (flat_pos, flat_vel) = CapsuleSweep::cabin().slide(
            prev_pos,
            delta,
            cand_vel,
            |p| self.overlap_local(p),
        );
        let (next_pos, next_vel) = self
            .step_up_ledge(prev_pos, delta, cand_vel, flat_pos)
            .unwrap_or((flat_pos, flat_vel));
        CabinState::new(next_pos, next_vel, up)
    }
}
