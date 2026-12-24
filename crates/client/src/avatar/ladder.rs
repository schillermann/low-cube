use glam::Vec3;
use world::{BlockMedium, PlanetaryWorld};
use crate::envelope::BodyEnvelope;
use crate::flight::GravitationalFlight;
use crate::order::LocomotionOrder;

const CLIMB_SPEED: f32 = 2.6;
const DESCEND_SPEED: f32 = 2.2;
const LADDER_REACH: f32 = 0.72;
const EYE_SUPPORT_HEIGHT: f32 = 1.0;
const HEAD_CLEARANCE: f32 = 0.72;
const GROUND_PROBES: [f32; 2] = [-0.75, 0.0];
const UPPER_AIR_PROBES: [f32; 4] = [-0.96, -0.45, 0.0, 0.55];
const AIR_PROBES: [f32; 5] = [-1.08, -0.96, -0.45, 0.0, 0.55];

/// Polymorphic outcome of a single pedestrian locomotion step (`OnRung` vs `OnTerrain`).
#[derive(Clone, Copy, Debug)]
pub(super) enum MotionStep {
    OnRung(Vec3),
    OnTerrain(Vec3),
}

/// Focused contract for composing pedestrian movement behaviors via decorators.
pub(super) trait PedestrianMotion {
    fn ground_flight(&mut self);

    fn advance(
        &mut self,
        origin: Vec3,
        order: &LocomotionOrder,
        facing: Vec3,
        up: Vec3,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> MotionStep;
}

/// Gravitational surface-and-aerial pedestrian locomotion backed by `GravitationalFlight` (`3` fields).
pub(super) struct FlightMotion<'a> {
    flight: &'a mut dyn GravitationalFlight,
    envelope: BodyEnvelope,
    pace: f32,
}

impl<'a> FlightMotion<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(flight: &'a mut dyn GravitationalFlight, envelope: BodyEnvelope, pace: f32) -> Self {
        Self { flight, envelope, pace }
    }
}

impl PedestrianMotion for FlightMotion<'_> {
    fn ground_flight(&mut self) {
        self.flight.ground();
    }

    fn advance(
        &mut self,
        origin: Vec3,
        order: &LocomotionOrder,
        _facing: Vec3,
        up: Vec3,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> MotionStep {
        self.flight.apply_envelope(self.envelope);
        MotionStep::OnTerrain(order.advance_flight(self.flight, dt, origin, up, self.pace, world))
    }
}

/// Decorator layering `BoardingLadder` climbing, 360° rung-hold, and top-rung mantling over `PedestrianMotion` (`1` field).
pub(super) struct RungMotion<M> {
    inner: M,
}

impl<M: PedestrianMotion> RungMotion<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: M) -> Self {
        Self { inner }
    }
}

impl<M: PedestrianMotion> PedestrianMotion for RungMotion<M> {
    fn ground_flight(&mut self) {
        self.inner.ground_flight();
    }

    fn advance(
        &mut self,
        origin: Vec3,
        order: &LocomotionOrder,
        facing: Vec3,
        up: Vec3,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> MotionStep {
        RungGrip::new(origin, up).resolve(order, facing, dt, world, &mut self.inner)
    }
}

/// Encapsulated ladder-rung probe and top-ledge mantle geometry (`2` fields).
struct RungGrip {
    origin: Vec3,
    up: Vec3,
}

impl RungGrip {
    const fn new(origin: Vec3, up: Vec3) -> Self {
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

    fn adjacent_ladder_dir(&self, horiz_facing: Vec3, above_ground: bool, world: &dyn PlanetaryWorld) -> Option<Vec3> {
        if !above_ground {
            return self.ladder_in_direction(horiz_facing, &GROUND_PROBES, world).then_some(horiz_facing);
        }
        let ref_v = if self.up.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let axis_a = self.up.cross(ref_v).normalize_or_zero();
        let axis_b = self.up.cross(axis_a).normalize_or_zero();
        [axis_a, -axis_a, axis_b, -axis_b]
            .into_iter()
            .find(|&dir| dir.length_squared() > 1e-4 && self.ladder_in_direction(dir, &AIR_PROBES, world))
    }

    fn resolve(
        &self,
        order: &LocomotionOrder,
        facing: Vec3,
        dt: f32,
        world: &dyn PlanetaryWorld,
        fallback: &mut dyn PedestrianMotion,
    ) -> MotionStep {
        if !world.surface_contact(self.origin, EYE_SUPPORT_HEIGHT).landable() {
            return fallback.advance(self.origin, order, facing, self.up, dt, world);
        }
        let horiz = facing - self.up * facing.dot(self.up);
        let horiz_facing = if horiz.length_squared() > 1e-4 {
            horiz.normalize()
        } else {
            return fallback.advance(self.origin, order, facing, self.up, dt, world);
        };
        let floor = world.constrain_to_surface(self.origin, EYE_SUPPORT_HEIGHT);
        let above_ground = (self.origin - floor).dot(self.up) > 0.05;
        let stride = order.surface_stride(self.up, 1.0);
        let forward_push = stride.dot(horiz_facing);
        if !above_ground && forward_push <= 0.25 && !order.jump_active() {
            return fallback.advance(self.origin, order, facing, self.up, dt, world);
        }
        let Some(ladder_dir) = self.adjacent_ladder_dir(horiz_facing, above_ground, world) else {
            return fallback.advance(self.origin, order, facing, self.up, dt, world);
        };
        let toward_ladder = stride.dot(ladder_dir);
        let strafe = stride.dot(horiz_facing.cross(self.up));

        if forward_push > 0.25 || (toward_ladder > 0.25 && !above_ground) || order.jump_active() {
            let at_top_rung = above_ground
                && forward_push > 0.25
                && !self.ladder_in_direction(ladder_dir, &UPPER_AIR_PROBES, world);
            let next = if at_top_rung {
                let ledge_surf = world.constrain_to_surface(self.origin + ladder_dir * 0.45, EYE_SUPPORT_HEIGHT);
                if (ledge_surf - self.origin).dot(self.up) <= 0.12 {
                    self.origin + ladder_dir * (CLIMB_SPEED * dt)
                } else {
                    let candidate = self.origin + self.up * (CLIMB_SPEED * dt);
                    world.confine_beneath_crust(candidate + self.up * HEAD_CLEARANCE) - self.up * HEAD_CLEARANCE
                }
            } else {
                let candidate = self.origin + self.up * (CLIMB_SPEED * dt);
                world.confine_beneath_crust(candidate + self.up * HEAD_CLEARANCE) - self.up * HEAD_CLEARANCE
            };
            fallback.ground_flight();
            MotionStep::OnRung(next)
        } else if forward_push < -0.25 {
            let candidate = self.origin - self.up * (DESCEND_SPEED * dt);
            if (candidate - floor).dot(self.up) > 0.02 {
                fallback.ground_flight();
                MotionStep::OnRung(candidate)
            } else {
                fallback.advance(self.origin, order, facing, self.up, dt, world)
            }
        } else if strafe.abs() > 0.25 || !above_ground {
            fallback.advance(self.origin, order, facing, self.up, dt, world)
        } else {
            fallback.ground_flight();
            MotionStep::OnRung(self.origin)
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
    use super::{MotionStep, PedestrianMotion, RungMotion, EYE_SUPPORT_HEIGHT};

    struct GroundedFloor;
    impl PedestrianMotion for GroundedFloor {
        fn ground_flight(&mut self) {}
        fn advance(&mut self, origin: Vec3, _: &LocomotionOrder, _: Vec3, _: Vec3, _: f32, _: &dyn PlanetaryWorld) -> MotionStep {
            MotionStep::OnTerrain(origin)
        }
    }

    #[test]
    fn ladder_only_climbs_within_arms_reach_and_never_from_blocks_away() {
        let mut world = BiomedCubeWorld::barren(16);
        let ground = world.constrain_to_surface(Vec3::new(0.25, 20.0, 0.25), 0.0);
        let ladder_eye = ground + Vec3::Y * 1.4;
        let builder = ground + Vec3::new(0.0, 0.0, 3.0);
        let ladder_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::BoardingLadder);
        assert!(world.place_molded_surface_block(ladder_eye, Vec3::NEG_Y, builder, ladder_mold));

        let mut forward = LocomotionOrder::idle();
        forward.travel(Vec3::NEG_Z);
        let mut rung = RungMotion::new(GroundedFloor);

        let far_pos = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT, 1.5);
        assert!(matches!(rung.advance(far_pos, &forward, Vec3::NEG_Z, Vec3::Y, 0.05, &world), MotionStep::OnTerrain(_)));

        let near_pos = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT, 0.45);
        let MotionStep::OnRung(climbed) = rung.advance(near_pos, &forward, Vec3::NEG_Z, Vec3::Y, 0.05, &world) else {
            panic!("Must climb when standing directly at ladder");
        };
        assert!(climbed.y > near_pos.y);
    }

    #[test]
    fn descending_ladder_stops_at_ground_and_never_sinks_through_floor() {
        let mut world = BiomedCubeWorld::barren(16);
        let ground = world.constrain_to_surface(Vec3::new(0.25, 20.0, 0.25), 0.0);
        let ladder_eye = ground + Vec3::Y * 1.4;
        let builder = ground + Vec3::new(0.0, 0.0, 3.0);
        let ladder_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::BoardingLadder);
        assert!(world.place_molded_surface_block(ladder_eye, Vec3::NEG_Y, builder, ladder_mold));

        let mut backward = LocomotionOrder::idle();
        backward.travel(Vec3::Z);
        let mut rung = RungMotion::new(GroundedFloor);

        let at_ground = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT, 0.45);
        assert!(matches!(rung.advance(at_ground, &backward, Vec3::NEG_Z, Vec3::Y, 0.05, &world), MotionStep::OnTerrain(_)));
    }

    #[test]
    fn releasing_keys_mid_ladder_holds_position_even_when_looking_sideways_at_button() {
        let mut world = BiomedCubeWorld::barren(16);
        let ground = world.constrain_to_surface(Vec3::new(0.25, 20.0, 0.25), 0.0);
        let builder = ground + Vec3::new(0.0, 0.0, 3.0);
        let ladder_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::BoardingLadder);
        for step in 0..3 {
            let eye = ground + Vec3::Y * (1.4 + (step as f32) * 0.5);
            assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, builder, ladder_mold));
        }

        let mid_ladder = ground + Vec3::new(0.0, EYE_SUPPORT_HEIGHT + 1.0, 0.45);
        let idle = LocomotionOrder::idle();
        let mut rung = RungMotion::new(GroundedFloor);
        for look in [Vec3::X, Vec3::NEG_X, Vec3::new(-1.0, 0.0, -1.0).normalize(), Vec3::Z] {
            let MotionStep::OnRung(held) = rung.advance(mid_ladder, &idle, look, Vec3::Y, 0.05, &world) else {
                panic!("Must hold onto ladder rungs at any 360° camera angle");
            };
            assert!((held - mid_ladder).length() < 1e-5);
        }
    }
}
