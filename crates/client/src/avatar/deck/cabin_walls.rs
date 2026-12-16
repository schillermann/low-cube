use glam::Vec3;
use world::{CraftIdentity, PlanetaryWorld};
use super::kinematics::{CabinState, DeckMotion};

const CABIN_BODY_RADIUS: f32 = 0.22;
const WALL_CLEARANCE_ABOVE_FEET: f32 = 0.52;
const CROWN_MARGIN: f32 = 0.14;

/// `DeckMotion` decorator enforcing 3D ship-local bulkhead, wall, sealed-hatch, and ceiling collision (`4` fields).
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
        let r = CABIN_BODY_RADIUS;
        let probes = [
            Vec3::new(center.x, y, center.z),
            Vec3::new(center.x + r, y, center.z),
            Vec3::new(center.x - r, y, center.z),
            Vec3::new(center.x, y, center.z + r),
            Vec3::new(center.x, y, center.z - r),
        ];
        probes.into_iter().any(|pt| self.world.craft_local_solid(self.craft, pt))
    }

    fn wall_obstructed(&self, pos: Vec3) -> bool {
        let foot_y = pos.y - self.player_height;
        let torso_y = foot_y + WALL_CLEARANCE_ABOVE_FEET;
        let head_y = pos.y + CROWN_MARGIN;
        self.planar_solid(pos, torso_y) || self.planar_solid(pos, head_y)
    }

    fn ceiling_obstructed(&self, pos: Vec3) -> bool {
        self.planar_solid(pos, pos.y + CROWN_MARGIN)
    }
}

impl<M: DeckMotion> DeckMotion for HullCabinWalls<'_, M> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        let (prev_pos, _, _) = state.transfer(|p, v, u| (p, v, u));
        let cand = self.inner.advance(state, dt);
        let (cand_pos, mut vel, up) = cand.transfer(|p, v, u| (p, v, u));

        let mut resolved = prev_pos;
        let try_x = Vec3::new(cand_pos.x, resolved.y, resolved.z);
        if !self.wall_obstructed(try_x) {
            resolved.x = cand_pos.x;
        } else {
            vel.x = 0.0;
        }

        let try_z = Vec3::new(resolved.x, resolved.y, cand_pos.z);
        if !self.wall_obstructed(try_z) {
            resolved.z = cand_pos.z;
        } else {
            vel.z = 0.0;
        }

        let try_y = Vec3::new(resolved.x, cand_pos.y, resolved.z);
        if cand_pos.y > prev_pos.y && self.ceiling_obstructed(try_y) {
            vel.y = vel.y.min(0.0);
        } else {
            resolved.y = cand_pos.y;
        }

        CabinState::new(resolved, vel, up)
    }
}
