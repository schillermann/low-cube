use glam::Vec3;
use world::{CraftPose, PlanetaryWorld};
use crate::eva_hull::CapsuleSweep;
use super::kinematics::{CabinState, DeckMotion};

const CABIN_CAPSULE_RADIUS: f32 = 0.21;
const CABIN_BOTTOM_CLEARANCE: f32 = 0.04;
const CABIN_CROWN_ABOVE_WAIST: f32 = 0.92;

/// `DeckMotion` decorator enforcing continuous capsule-vs-AABB bulkhead, wall, sealed-hatch, floor, and ceiling collision (`4` fields).
pub(super) struct HullCabinWalls<'a, M> {
    inner: M,
    pose: CraftPose,
    player_height: f32,
    world: &'a dyn PlanetaryWorld,
}

impl<'a, M> HullCabinWalls<'a, M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        inner: M,
        pose: CraftPose,
        player_height: f32,
        world: &'a dyn PlanetaryWorld,
    ) -> Self {
        Self { inner, pose, player_height, world }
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
        let world_push = self.world.resolve_hull_capsule(
            self.pose.world_point_at(a_local),
            self.pose.world_point_at(b_local),
            CABIN_CAPSULE_RADIUS,
        );
        self.pose.hull_rotation().inverse() * world_push
    }
}

impl<M: DeckMotion> DeckMotion for HullCabinWalls<'_, M> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        let (prev_pos, _, _) = state.transfer(|p, v, u| (p, v, u));
        let (cand_pos, cand_vel, up) = self.inner.advance(state, dt).transfer(|p, v, u| (p, v, u));
        let (next_pos, next_vel) = CapsuleSweep::cabin().slide(
            prev_pos,
            cand_pos - prev_pos,
            cand_vel,
            |p| self.overlap_local(p),
        );
        CabinState::new(next_pos, next_vel, up)
    }
}
