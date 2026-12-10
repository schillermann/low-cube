use glam::Vec3;
use world::{BlockMedium, PlanetaryWorld};
use crate::order::LocomotionOrder;

const CLIMB_SPEED: f32 = 2.6;
const DESCEND_SPEED: f32 = 2.2;
const LADDER_PROBES: [f32; 6] = [0.20, 0.70, 1.20, 1.70, 2.20, 2.60];

/// Vertical ladder climbing resolver for deployed `BoardingLadder` exterior rocket rungs (`2` fields).
pub(super) struct LadderClimb {
    origin: Vec3,
    up: Vec3,
}

impl LadderClimb {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: Vec3, up: Vec3) -> Self {
        Self { origin, up }
    }

    fn adjacent_ladder(&self, horiz_facing: Vec3, world: &dyn PlanetaryWorld) -> bool {
        let probe_origin = self.origin - horiz_facing * 0.25;
        LADDER_PROBES.iter().any(|&h| {
            world.aimed_surface_medium(probe_origin + self.up * h, horiz_facing)
                == Some(BlockMedium::BoardingLadder)
        })
    }

    pub(super) fn step(
        &self,
        order: &LocomotionOrder,
        facing: Vec3,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> Option<Vec3> {
        let horiz = facing - self.up * facing.dot(self.up);
        let horiz_facing = if horiz.length_squared() > 1e-4 {
            horiz.normalize()
        } else {
            return None;
        };
        if !self.adjacent_ladder(horiz_facing, world) {
            return None;
        }
        let stride = order.surface_stride(self.up, 1.0);
        let forward_push = stride.dot(horiz_facing);
        if forward_push > 0.25 || order.jump_active() {
            Some(self.origin + self.up * (CLIMB_SPEED * dt))
        } else if forward_push < -0.25 {
            Some(self.origin - self.up * (DESCEND_SPEED * dt))
        } else {
            None
        }
    }
}
