use glam::Vec3;
use world::{BlockMedium, PlanetaryWorld};
use crate::order::LocomotionOrder;

const CLIMB_SPEED: f32 = 2.6;
const DESCEND_SPEED: f32 = 2.2;
const LADDER_REACH: f32 = 0.72;
const EYE_SUPPORT_HEIGHT: f32 = 1.0;
const HEAD_CLEARANCE: f32 = 0.72;
const GROUND_PROBES: [f32; 2] = [-0.75, 0.0];
const AIR_PROBES: [f32; 3] = [-0.65, 0.0, 0.65];

/// Vertical ladder climbing and mid-air rung-hold resolver for static 1-block `BoardingLadder` segments (`2` fields).
pub(super) struct LadderClimb {
    origin: Vec3,
    up: Vec3,
}

impl LadderClimb {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: Vec3, up: Vec3) -> Self {
        Self { origin, up }
    }

    fn ladder_in_direction(&self, dir: Vec3, probes: &[f32], world: &dyn PlanetaryWorld) -> bool {
        let probe_origin = self.origin - dir * 0.12;
        probes.iter().any(|&h| {
            let base = self.origin + self.up * h;
            if !world.opaque_at(base + dir * 0.38) && !world.opaque_at(base + dir * 0.70) {
                return false;
            }
            let Some(face) = world.aimed_surface_face(probe_origin + self.up * h, dir) else {
                return false;
            };
            if face.medium() != BlockMedium::BoardingLadder {
                return false;
            }
            face.transfer(|center, _, _, _| {
                let delta = center - self.origin;
                let horiz_delta = delta - self.up * delta.dot(self.up);
                horiz_delta.length_squared() <= LADDER_REACH * LADDER_REACH
            })
        })
    }

    fn adjacent_ladder_dir(
        &self,
        horiz_facing: Vec3,
        above_ground: bool,
        world: &dyn PlanetaryWorld,
    ) -> Option<Vec3> {
        if !above_ground {
            return self
                .ladder_in_direction(horiz_facing, &GROUND_PROBES, world)
                .then_some(horiz_facing);
        }
        let ref_v = if self.up.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let axis_a = self.up.cross(ref_v).normalize_or_zero();
        let axis_b = self.up.cross(axis_a).normalize_or_zero();
        [axis_a, -axis_a, axis_b, -axis_b]
            .into_iter()
            .find(|&dir| dir.length_squared() > 1e-4 && self.ladder_in_direction(dir, &AIR_PROBES, world))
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
        let floor = world.constrain_to_surface(self.origin, EYE_SUPPORT_HEIGHT);
        let above_ground = (self.origin - floor).dot(self.up) > 0.05;
        let stride = order.surface_stride(self.up, 1.0);
        let forward_push = stride.dot(horiz_facing);
        // Zero raycasts when standing or walking away on solid ground
        if !above_ground && forward_push <= 0.25 && !order.jump_active() {
            return None;
        }
        let ladder_dir = self.adjacent_ladder_dir(horiz_facing, above_ground, world)?;
        let toward_ladder = stride.dot(ladder_dir);
        let strafe = stride.dot(horiz_facing.cross(self.up));

        if forward_push > 0.25 || (toward_ladder > 0.25 && !above_ground) || order.jump_active() {
            let candidate = self.origin + self.up * (CLIMB_SPEED * dt);
            let confined = world.confine_beneath_crust(candidate + self.up * HEAD_CLEARANCE)
                - self.up * HEAD_CLEARANCE;
            Some(confined)
        } else if forward_push < -0.25 {
            let candidate = self.origin - self.up * (DESCEND_SPEED * dt);
            if (candidate - floor).dot(self.up) <= 0.02 {
                return None;
            }
            Some(candidate)
        } else if strafe.abs() > 0.25 {
            None
        } else if above_ground {
            Some(self.origin)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use world::{
        BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MoldArchetype, PlanetaryWorld,
        WorldEarthworks,
    };
    use crate::controls::LocomotionTarget;
    use crate::order::LocomotionOrder;
    use super::{LadderClimb, EYE_SUPPORT_HEIGHT};

    #[test]
    fn ladder_only_climbs_within_arms_reach_and_never_from_blocks_away() {
        let mut world = BiomedCubeWorld::barren(16);
        let ground = world.constrain_to_surface(Vec3::new(0.25, 20.0, 0.25), 0.0);
        let ladder_eye = ground + Vec3::Y * 1.4;
        let builder = ground + Vec3::new(0.0, 0.0, 3.0);
        let ladder_mold = BlockMold::with_medium(
            MoldArchetype::FullCube,
            CardinalTurn::Forward,
            BlockMedium::BoardingLadder,
        );
        assert!(world.place_molded_surface_block(ladder_eye, Vec3::NEG_Y, builder, ladder_mold));

        let mut forward = LocomotionOrder::idle();
        forward.travel(Vec3::NEG_Z);

        // Standing 3 blocks (1.5 m) in front of the ladder must NOT climb into the sky
        let far_pos = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT, 1.5);
        assert!(
            LadderClimb::new(far_pos, Vec3::Y)
                .step(&forward, Vec3::NEG_Z, 0.05, &world)
                .is_none(),
            "Must not climb ladder from 1.5 m away"
        );

        // Standing directly at the ladder (0.45 m away) must climb upward
        let near_pos = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT, 0.45);
        let climbed = LadderClimb::new(near_pos, Vec3::Y)
            .step(&forward, Vec3::NEG_Z, 0.05, &world)
            .expect("Must climb when standing directly at ladder");
        assert!(climbed.y > near_pos.y);
    }

    #[test]
    fn descending_ladder_stops_at_ground_and_never_sinks_through_floor() {
        let mut world = BiomedCubeWorld::barren(16);
        let ground = world.constrain_to_surface(Vec3::new(0.25, 20.0, 0.25), 0.0);
        let ladder_eye = ground + Vec3::Y * 1.4;
        let builder = ground + Vec3::new(0.0, 0.0, 3.0);
        let ladder_mold = BlockMold::with_medium(
            MoldArchetype::FullCube,
            CardinalTurn::Forward,
            BlockMedium::BoardingLadder,
        );
        assert!(world.place_molded_surface_block(ladder_eye, Vec3::NEG_Y, builder, ladder_mold));

        let mut backward = LocomotionOrder::idle();
        backward.travel(Vec3::Z);

        let at_ground = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT, 0.45);
        assert!(
            LadderClimb::new(at_ground, Vec3::Y)
                .step(&backward, Vec3::NEG_Z, 0.05, &world)
                .is_none(),
            "Descending at ground floor must disengage instead of sinking through terrain"
        );
    }

    #[test]
    fn releasing_keys_mid_ladder_holds_position_even_when_looking_sideways_at_button() {
        let mut world = BiomedCubeWorld::barren(16);
        let ground = world.constrain_to_surface(Vec3::new(0.25, 20.0, 0.25), 0.0);
        let builder = ground + Vec3::new(0.0, 0.0, 3.0);
        let ladder_mold = BlockMold::with_medium(
            MoldArchetype::FullCube,
            CardinalTurn::Forward,
            BlockMedium::BoardingLadder,
        );
        for step in 0..3 {
            let eye = ground + Vec3::Y * (1.4 + (step as f32) * 0.5);
            assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, builder, ladder_mold));
        }

        // Perched 1.0 m above ground on the ladder, keys released, looking 90° right OR 45° left
        let mid_ladder = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT + 1.0, 0.45);
        let idle = LocomotionOrder::idle();
        for look in [Vec3::X, Vec3::NEG_X, Vec3::new(-1.0, 0.0, -1.0).normalize(), Vec3::Z] {
            let held = LadderClimb::new(mid_ladder, Vec3::Y)
                .step(&idle, look, 0.05, &world)
                .expect("Must hold onto ladder rungs at any 360° camera angle");
            assert!((held - mid_ladder).length() < 1e-5);
        }
    }
}
