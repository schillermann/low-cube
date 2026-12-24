use glam::Vec3;
use world::{
    BlockMedium, BlockMold, CompanionPortal, CraftBlueprint, DeckDynamics, MagBootGrip,
    OrbitalFleetWorld, PlanetaryWorld, SurfaceFrame, VehicleAssembly, VehicleAxes, VehiclePart,
    VesselBerth, VesselDeck, WorldEarthworks,
};
use crate::avatar::{AvatarMotor, AvatarPresence, PlanetaryAvatar};
use crate::controls::{KeyboardControls, LocomotionTarget};
use super::kinematics::{
    BallisticFloat, CabinState, DeckDynamicsField, DeckMotion, DeckOrder, InertialDeck,
    MagBootDeck,
};

struct IdleKeys;

impl KeyboardControls for IdleKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, _target: &mut dyn LocomotionTarget) {}
}

struct ThrustUpKeys;

impl KeyboardControls for ThrustUpKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(Vec3::Y);
        target.jump();
    }
}

fn orbital_ship_assembly(origin: Vec3) -> VehicleAssembly {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut parts = Vec::new();
    for gx in -2..=2 {
        for gz in -2..=2 {
            parts.push(VehiclePart::new(
                (gx, gz),
                0.0,
                BlockMold::cube().in_medium(BlockMedium::PlanedPlanks).atom_for(Vec3::NEG_Z, &frame),
            ));
        }
    }
    parts.push(VehiclePart::new(
        (0, 0),
        0.5,
        BlockMold::cube().in_medium(BlockMedium::TitaniumHull).atom_for(Vec3::NEG_Z, &frame),
    ));
    parts.push(VehiclePart::new(
        (0, 1),
        0.5,
        BlockMold::cube().in_medium(BlockMedium::FlightConsole).atom_for(Vec3::NEG_Z, &frame),
    ));
    parts.push(VehiclePart::new(
        (0, -1),
        0.0,
        BlockMold::cube().in_medium(BlockMedium::RocketNozzle).atom_for(Vec3::NEG_Z, &frame),
    ));
    let bp = CraftBlueprint::commission(origin, parts);
    let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
    VehicleAssembly::from_blueprint(bp, world::CraftPose::parked(origin, axes, Vec3::Z))
}

#[test]
fn test_thrust_gravity_pulls_crew_down_onto_deck_during_1g_burn() {
    let field = DeckDynamicsField::new(DeckDynamics::thrust_only(9.81));
    let order = DeckOrder::new(Vec3::ZERO, 0.0, false, false);
    let motion = InertialDeck::new(BallisticFloat::new(order, Vec3::Y), &field, order);
    let next = motion.advance(CabinState::new(Vec3::new(0.0, 2.0, 0.0), Vec3::ZERO, Vec3::Y), 0.1);
    let (pos, vel, up) = next.transfer(|p, v, u| (p, v, u));
    assert!(vel.y < -0.9 && pos.y < 2.0, "1g burn must accelerate crew toward deck floor");
    assert!((up - Vec3::Y).length() < 1e-4, "Apparent up must align with thrust vector");
}

#[test]
fn test_centrifugal_ring_and_coriolis_deflect_jumping_crew_in_spinning_station() {
    let omega = Vec3::new(0.0, 0.0, 0.5);
    let field = DeckDynamicsField::new(DeckDynamics::new(Vec3::ZERO, omega, Vec3::ZERO));
    let order = DeckOrder::new(Vec3::ZERO, 1.0, true, false);
    let motion = InertialDeck::new(BallisticFloat::new(order, Vec3::Y), &field, order);
    let start = CabinState::new(Vec3::new(20.0, 0.0, 0.0), Vec3::ZERO, Vec3::NEG_X);
    let next = motion.advance(start, 0.1);
    let (_, vel, up) = next.transfer(|p, v, u| (p, v, u));
    assert!(up.x < -0.99, "Spinning ring apparent up must point inward toward rotation hub");
    assert!(vel.x < -1.0, "Jump must propel astronaut radially inward toward hub");
    assert!(vel.y.abs() > 0.1, "Coriolis deflection must bend radial jump sideways, got {vel:?}");
}

#[test]
fn test_mag_boots_latch_in_zero_g_and_kick_off_on_space() {
    let field = DeckDynamicsField::new(DeckDynamics::new(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));
    let stride = Vec3::new(0.25, 0.0, 0.0);

    let latched_order = DeckOrder::new(stride, 0.0, true, false);
    let latched_grip = MagBootGrip::evaluate_with_clearance(Some(0.0), Vec3::Y, false, 0.0, 0.0);
    let latched_motion = MagBootDeck::new(
        InertialDeck::new(BallisticFloat::new(latched_order, Vec3::Y), &field, latched_order),
        latched_grip,
        latched_order,
    );
    let (pos, vel, _) = latched_motion
        .advance(CabinState::new(Vec3::ZERO, Vec3::new(0.0, 0.5, 0.0), Vec3::Y), 0.1)
        .transfer(|p, v, u| (p, v, u));
    assert!((pos.x - 0.25).abs() < 1e-4 && vel.length() < 1e-5, "Latched mag-boots must walk without floating");

    let kick_order = DeckOrder::new(Vec3::ZERO, 1.0, true, false);
    let kick_grip = MagBootGrip::evaluate_with_clearance(Some(0.0), Vec3::Y, true, 0.0, 0.0);
    let kick_motion = MagBootDeck::new(
        InertialDeck::new(BallisticFloat::new(kick_order, Vec3::Y), &field, kick_order),
        kick_grip,
        kick_order,
    );
    let (kick_pos, kick_vel, _) = kick_motion
        .advance(CabinState::new(Vec3::ZERO, Vec3::ZERO, Vec3::Y), 0.1)
        .transfer(|p, v, u| (p, v, u));
    assert!(kick_vel.y > 0.5 && kick_pos.y > 0.0, "Space kick-off must release mag-boots into 0g float");
}

#[test]
fn test_releasing_helm_in_flight_lifts_seat_lock_and_keeps_ship_moving() {
    let space_origin = Vec3::new(0.0, 260.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let assembly = orbital_ship_assembly(space_origin);
    let ship_id = assembly.identity();
    assert!(world.park_moving_vehicle(assembly, Vec3::new(0.0, 8.0, 0.0), Vec3::ZERO, Vec3::ZERO));

    let mut pilot = PlanetaryAvatar::at(space_origin + Vec3::new(0.0, 1.5, 1.0));
    pilot.rotate_view(0.0, 260.0);
    // Stand aboard the orbital ship, retake helm via short click, burn upward, then release helm while moving.
    pilot.step_motion(0.02, &IdleKeys, &world);
    assert!(pilot.act_hand(1.0, &mut world), "Free-hand click on moving orbital ship helm must board directly");
    let _ = pilot.release_hand(&mut world);
    for _ in 0..10 {
        pilot.step_motion(0.05, &ThrustUpKeys, &world);
    }
    assert!(pilot.act_hand(1.0, &mut world), "Clicking helm in flight must release pilot onto free deck");
    let before = world.resolve_deck_dynamics(ship_id).expect("ship must remain live in orbital fleet").0.origin();
    for _ in 0..10 {
        let _ = world.step_surface(0.05);
        pilot.step_motion(0.05, &IdleKeys, &world);
    }
    let after = world.resolve_deck_dynamics(ship_id).expect("ship must still exist in orbital fleet").0.origin();
    assert!(
        (after - before).length() > 1.0,
        "Ship must keep flying after pilot releases helm in flight (before={before:?}, after={after:?})"
    );
}

#[test]
fn test_docked_ship_crew_resolves_nested_vessel_berth() {
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let make_docked = |origin: Vec3| {
        let mut parts = Vec::new();
        for gx in -1..=1 {
            for gz in -1..=1 {
                parts.push(VehiclePart::new(
                    (gx, gz),
                    0.0,
                    BlockMold::cube().in_medium(BlockMedium::PlanedPlanks).atom_for(Vec3::NEG_Z, &frame),
                ));
            }
        }
        parts.push(VehiclePart::new(
            (0, 0),
            0.5,
            BlockMold::cube().in_medium(BlockMedium::DockingRing).atom_for(Vec3::NEG_Z, &frame),
        ));
        let bp = CraftBlueprint::commission(origin, parts);
        let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
        VehicleAssembly::from_blueprint(bp, world::CraftPose::parked(origin, axes, Vec3::Z))
    };
    let host_asm = make_docked(Vec3::new(0.0, 260.0, 0.0));
    let host_id = host_asm.identity();
    let mut guest_asm = make_docked(Vec3::new(0.0, 262.0, 0.0));
    guest_asm.rotate_3d(glam::Quat::from_rotation_x(std::f32::consts::PI));
    let guest_id = guest_asm.identity();
    assert!(world.park_moving_vehicle(host_asm, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));
    assert!(world.park_moving_vehicle(guest_asm, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));
    assert!(world.couple_docking_rings(), "Nearby facing docking rings must couple");
    let nested = world.resolve_nested_berth(VesselBerth::aboard(guest_id));
    assert_eq!(nested, VesselBerth::nested(guest_id, host_id));

    let mut crew = PlanetaryAvatar::at(Vec3::new(0.0, 261.2, 0.0));
    crew.step_motion(0.02, &IdleKeys, &world);
    crew.sync_world_presence(&mut world);
    let _ = world.pump_portal(0.01);
}

#[test]
fn test_zero_g_cockpit_floats_weightlessly_when_engine_is_off() {
    let origin = Vec3::new(0.0, 260.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let bp = world::McrnDartBlueprint::new().craft();
    let ship_id = bp.identity();
    let lift = bp.wheel_ground_lift();
    let pose = world::CraftPose::parked(origin, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(bp, pose), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));

    struct StepRight;
    impl KeyboardControls for StepRight {
        fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
            target.travel(Vec3::X);
        }
    }
    let mut crew = PlanetaryAvatar::at(pose.world_point_at(Vec3::new(0.0, 6.12 + lift, 0.0)));
    crew.step_motion(0.02, &IdleKeys, &world);
    for _ in 0..8 {
        crew.step_motion(0.02, &StepRight, &world);
    }
    let mut probe = crate::black_box::PresenceProbe::at_origin();
    crew.report_presence(&mut probe);
    let live = world.resolve_deck_dynamics(ship_id).expect("dart live").0;
    let local = live.local_point_of(probe.position());
    assert!(
        local.y > 6.3 + lift,
        "Engine-off 0g cockpit must allow free weightless floating without clamping crew down (local={local:?})"
    );
}

#[test]
fn test_higher_g_forces_progressively_slow_deck_movement_and_pin_crew_at_high_g() {
    let step_under_g = |g_load: f32, jump: bool, g_vest: bool| -> (f32, f32) {
        let field = DeckDynamicsField::new(DeckDynamics::thrust_only(g_load * 9.81));
        let order = DeckOrder::new(Vec3::new(0.6, 0.0, 0.0), if jump { 1.0 } else { 0.0 }, true, g_vest);
        let motion = InertialDeck::new(BallisticFloat::new(order, Vec3::Y), &field, order);
        let (pos, vel, _) = motion
            .advance(CabinState::new(Vec3::ZERO, Vec3::ZERO, Vec3::Y), 0.1)
            .transfer(|p, v, u| (p, v, u));
        (pos.x, vel.y)
    };
    let (d1, v1) = step_under_g(1.0, true, false);
    let (d2, v2) = step_under_g(2.0, true, false);
    let (d35, _) = step_under_g(3.5, false, false);
    let (d45, _) = step_under_g(4.5, false, false);
    let (d45_vest, _) = step_under_g(4.5, false, true);
    let (_, v2_vest) = step_under_g(2.0, true, true);
    assert!(d1 > d2 && d2 > d35 && d35 > d45, "Higher G-loads must progressively slow stride ({d1:.3} > {d2:.3} > {d35:.3} > {d45:.3})");
    assert!(d45.abs() < 1e-5, "Crew must be pinned flat to the deck at >=4.5G (got d={d45:.4})");
    assert!(v1 > 1.0 && v2 <= 0.0, "Jumping must work at 1G ({v1:.2}) and be impossible at >=2G ({v2:.2})");
    assert!(
        d45_vest > 0.05 && v2_vest > v2 + 1.0,
        "GCompressionVest must allow movement at 4.5G ({d45_vest:.3}) and upward leap impulse at 2G ({v2_vest:.2} vs bare {v2:.2})"
    );
}

#[test]
fn test_sneak_in_zero_g_cabin_descends_back_onto_deck_floor() {
    let field = DeckDynamicsField::new(DeckDynamics::new(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));
    let descend = DeckOrder::new(Vec3::ZERO, -1.0, false, false);
    let motion = InertialDeck::new(BallisticFloat::new(descend, Vec3::Y), &field, descend);
    let (pos, vel, _) = motion
        .advance(CabinState::new(Vec3::new(0.0, 7.0, 0.0), Vec3::ZERO, Vec3::Y), 0.1)
        .transfer(|p, v, u| (p, v, u));
    assert!(vel.y < -0.5 && pos.y < 7.0, "Holding sneak in 0g float must descend toward deck floor");
}

#[test]
fn test_vacuum_eva_stops_against_sealed_exterior_rocket_hull_and_cannot_clip_through() {
    let earth = world::BiomedCubeWorld::barren(16);
    let eph = world::SolarEphemeris::with_frame(
        world::SolarProportions::true_scale(16),
        0.0,
        world::CosmicFrame::DeepSpace([10, 0, 0]),
    );
    let mut world = OrbitalFleetWorld::wrapping(world::HeliosphereWorld::assembled(earth, eph, true));
    let bp = world::McrnDartBlueprint::new().craft();
    let lift = bp.wheel_ground_lift();
    let pose = world::CraftPose::parked(
        Vec3::new(0.0, 0.0, 0.0),
        VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
        Vec3::Z,
    );
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(bp, pose), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));

    struct FlyTowardHull;
    impl KeyboardControls for FlyTowardHull {
        fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
            target.travel(Vec3::NEG_X);
        }
    }
    let start = pose.world_point_at(Vec3::new(3.0, 6.2 + lift, 0.0));
    let mut eva = PlanetaryAvatar::at(start);
    for _ in 0..80 {
        eva.step_motion(0.02, &FlyTowardHull, &world);
    }
    let mut probe = crate::black_box::PresenceProbe::at_origin();
    eva.report_presence(&mut probe);
    let local = pose.local_point_of(probe.position());
    assert!(
        local.x > 1.20,
        "EVA astronaut flying from outside must stop against the sealed exterior hull wall, got local={local:?}"
    );
}
