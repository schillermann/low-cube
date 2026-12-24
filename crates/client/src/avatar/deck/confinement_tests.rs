use glam::Vec3;
use world::{
    BlockMedium, BlockMold, CraftBlueprint, McrnDartBlueprint, OrbitalFleetWorld, PlanetaryWorld,
    SurfaceFrame, VehicleAssembly, VehicleAxes, VehiclePart, VesselDeck, WorldEarthworks,
};
use crate::avatar::{Avatar, AvatarMotor, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::controls::{KeyboardControls, LocomotionTarget};
use crate::flight::SurfaceFlight;
use crate::zero_g_flight::ZeroGFlight;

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

struct WalkTowardKeys(Vec3);

impl KeyboardControls for WalkTowardKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(self.0);
    }
}

fn open_deck_ship(origin: Vec3) -> VehicleAssembly {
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
    VehicleAssembly::from_blueprint(bp, world::CraftPose::parked(origin, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z))
}

fn eye_of(avatar: &PlanetaryAvatar) -> Vec3 {
    avatar.sight_cone().gaze(|eye, _| eye)
}

#[test]
fn test_hull_cabin_walls_blocks_walking_and_floating_out_of_sealed_mcrn_dart() {
    let origin = Vec3::new(0.0, 260.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let bp = McrnDartBlueprint::new().craft();
    let ship_id = bp.identity();
    let lift = bp.wheel_ground_lift();
    let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
    let asm = VehicleAssembly::from_blueprint(bp, world::CraftPose::parked(origin, axes, Vec3::Z));
    assert!(world.park_moving_vehicle(asm, Vec3::new(0.0, 40.0, 0.0), Vec3::ZERO, Vec3::ZERO));

    let cabin_center = origin + Vec3::Y * (6.12 + lift);
    let mut crew = PlanetaryAvatar::with_flight(
        cabin_center,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::terrestrial(1.0))),
    );
    for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let walk = WalkTowardKeys(dir);
        for _ in 0..30 {
            let _ = world.step_surface(0.02);
            crew.step_motion(0.02, &walk, &world);
        }
    }
    for _ in 0..30 {
        let _ = world.step_surface(0.02);
        crew.step_motion(0.02, &ThrustUpKeys, &world);
    }
    let ship_pose = world.resolve_deck_pose(ship_id).expect("MCRN Dart must stay in fleet").0;
    let local = ship_pose.local_point_of(eye_of(&crew));
    assert!(
        local.x.abs() < 0.85 && local.z.abs() < 0.85 && local.y < 8.5 + lift,
        "Sealed MCRN Dart bulkhead walls and ceiling must keep crew inside cockpit (got local={local:?})"
    );
}

#[test]
fn test_disembarking_moving_ship_inherits_newtonian_velocity_into_free_fall() {
    let origin = Vec3::new(0.0, 260.0, 0.0);
    let ship_vel = Vec3::new(0.0, 120.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let asm = open_deck_ship(origin);
    let ship_id = asm.identity();
    assert!(world.park_moving_vehicle(asm, ship_vel, Vec3::ZERO, Vec3::ZERO));

    let mut crew = PlanetaryAvatar::with_flight(
        origin + Vec3::new(0.0, 1.5, 1.0),
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::terrestrial(1.0))),
    );
    crew.step_motion(0.02, &IdleKeys, &world);
    let walk_out = WalkTowardKeys(Vec3::X);
    for _ in 0..40 {
        let _ = world.step_surface(0.02);
        crew.step_motion(0.02, &walk_out, &world);
    }
    let ship_origin = world.resolve_deck_pose(ship_id).expect("ship must remain live").0.origin();
    let separation_y = (eye_of(&crew).y - ship_origin.y).abs();
    assert!(
        separation_y < 6.0,
        "Disembarking astronaut must inherit 120 m/s ship velocity instead of dropping to 0 (sep_y={separation_y:.2})"
    );
}

#[test]
fn test_high_g_burn_harness_keeps_pilot_strapped_in_seat_on_helm_release() {
    let origin = Vec3::new(0.0, 260.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let bp = McrnDartBlueprint::new().craft();
    let ship_id = bp.identity();
    let lift = bp.wheel_ground_lift();
    let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
    let asm = VehicleAssembly::from_blueprint(bp, world::CraftPose::parked(origin, axes, Vec3::Z));
    assert!(world.park_moving_vehicle(asm, Vec3::new(0.0, 20.0, 0.0), Vec3::ZERO, Vec3::new(0.0, 35.0, 0.0)));

    let mut pilot = PlanetaryAvatar::with_flight(
        origin + Vec3::Y * (6.12 + lift),
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::terrestrial(1.0))),
    );
    pilot.step_motion(0.02, &IdleKeys, &world);
    assert!(pilot.act_hand(1.0, &mut world), "Pilot must board MCRN Dart helm in flight");
    let _ = pilot.release_hand(&mut world);
    for _ in 0..20 {
        pilot.step_motion(0.05, &ThrustUpKeys, &world);
    }
    assert!(pilot.act_hand(1.0, &mut world), "Releasing helm during >2G burn must transition to harnessed seat");
    let walk = WalkTowardKeys(Vec3::X);
    for _ in 0..10 {
        let _ = world.step_surface(0.05);
        pilot.step_motion(0.05, &walk, &world);
    }
    let ship_pose = world.resolve_deck_pose(ship_id).expect("MCRN Dart must stay live").0;
    let local = ship_pose.local_point_of(eye_of(&pilot));
    assert!(
        local.x.abs() < 0.45 && local.z.abs() < 0.45,
        "High-G harness must hold crew in crash couch during >2G burn (local={local:?})"
    );
}

#[test]
fn test_sealed_mcrn_dart_hatch_blocks_while_open_hatch_allows_eva() {
    let sealed = McrnDartBlueprint::new().craft();
    let lift = sealed.wheel_ground_lift();
    let doorway = Vec3::new(0.0, 5.55 + lift, -1.0);
    assert!(world::HullVolume::new(&sealed).local_solid(doorway), "Sealed MCRN Dart cockpit hatch must block EVA exit");

    let mut open_hatch = BlockMold::atom_from_stamp([
        world::HatchForm::FloorPocket.sealed_archetype().code(),
        world::WedgeHeading::South.code(),
        BlockMedium::CockpitHatch.code(),
    ]);
    assert!(open_hatch.step_camera_turn(1), "CockpitHatch atom must toggle open");
    let open = CraftBlueprint::commission(Vec3::ZERO, vec![VehiclePart::new((0, -2), 5.0, open_hatch)]);
    assert!(!world::HullVolume::new(&open).local_solid(Vec3::new(0.0, 5.55, -1.0)), "Open cockpit hatch must permit EVA exit");
}

#[test]
fn test_tilted_deep_space_cockpit_keeps_eye_and_body_inside_sealed_mcrn_dart() {
    use world::{CosmicFrame, SolarEphemeris, SolarProportions, WorldSeed};
    let prop = SolarProportions::true_scale(128).with_seed(WorldSeed::new(31278086));
    let eph = SolarEphemeris::with_frame(prop, 0.0, CosmicFrame::DeepSpace([148, -138, -255]));
    let earth = world::BiomedCubeWorld::barren_seeded_beveled(128, 1.0, WorldSeed::new(31278086));
    let mut world = OrbitalFleetWorld::wrapping(world::HeliosphereWorld::assembled(earth, eph, true));

    let bp = McrnDartBlueprint::new().craft();
    let ship_id = bp.identity();
    let lift = bp.wheel_ground_lift();
    let origin = Vec3::new(-1942.7, 2141.5, -543.9);
    let rot = glam::Quat::from_rotation_x(0.95) * glam::Quat::from_rotation_z(-0.6);
    let pose = world::CraftPose::parked(origin, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z).rotated(rot);
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(bp, pose), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));

    let mut crew = PlanetaryAvatar::with_flight(
        pose.world_point_at(Vec3::new(0.0, 6.12 + lift, 0.0)),
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    crew.step_motion(0.02, &IdleKeys, &world);
    for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let walk = WalkTowardKeys(pose.hull_rotation() * dir);
        for _ in 0..30 {
            let _ = world.step_surface(0.02);
            crew.step_motion(0.02, &walk, &world);
        }
        let live_pose = world.resolve_deck_pose(ship_id).expect("dart live").0;
        let loc_eye = live_pose.local_point_of(eye_of(&crew));
        assert!(
            loc_eye.x.abs() < 0.74 && loc_eye.z.abs() < 0.74 && loc_eye.y < 8.5 + lift,
            "Tilted deep-space cockpit eye must never clip outside sealed bulkhead walls (loc_eye={loc_eye:?})"
        );
    }
}

#[test]
fn test_cockpit_wall_click_never_mounts_bulkhead_plate_as_passenger_seat() {
    let origin = Vec3::new(0.0, 260.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let bp = McrnDartBlueprint::new().craft();
    let lift = bp.wheel_ground_lift();
    let pose = world::CraftPose::parked(origin, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(bp, pose), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));

    let eye = pose.world_point_at(Vec3::new(0.0, 6.5 + lift, 0.0));
    for wall_dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        assert!(
            world.board_passenger_seat(eye, wall_dir).is_none(),
            "Bulkhead walls and panels must never be boardable as passenger seats (dir={wall_dir:?})"
        );
    }
}

#[test]
fn test_vacuum_eva_under_orbital_gravity_falls_in_space_instead_of_walking_on_invisible_floor() {
    use world::{CosmicFrame, GravityField, SolarEphemeris, SolarProportions};
    let prop = SolarProportions::true_scale(128);
    let eph = SolarEphemeris::with_frame(prop, 0.0, CosmicFrame::earth());
    let earth = world::BiomedCubeWorld::barren_beveled(128, 1.0);
    let world = OrbitalFleetWorld::wrapping(world::HeliosphereWorld::assembled(earth, eph, true));
    // 220m above Earth center (earth_half=64, near_earth<=128): Vacuum contact with nonzero Earth gravity (> 0.01 m/s^2).
    let orbit_pos = Vec3::new(0.0, 220.0, 0.0);
    assert!(!world.surface_contact(orbit_pos, 1.0).landable(), "220m orbit must be vacuum");
    assert!(world.apply_pull(orbit_pos, 1.0).length_squared() > 1e-4, "220m orbit must have nonzero gravity");

    let mut eva = PlanetaryAvatar::with_flight(
        orbit_pos,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let start_y = eye_of(&eva).y;
    let walk = WalkTowardKeys(Vec3::X);
    for _ in 0..40 {
        eva.step_motion(0.02, &walk, &world);
    }
    let after_y = eye_of(&eva).y;
    assert!(
        after_y < start_y - 0.15,
        "Astronaut in vacuum orbit under gravity must free-fall instead of walking on an invisible floor (start={start_y:.2}, after={after_y:.2})"
    );
}

#[test]
fn test_mcrn_dart_wall_volume_has_no_vertical_layer_seam_gaps() {
    let bp = McrnDartBlueprint::new().craft();
    let (lift, vol) = (bp.wheel_ground_lift(), world::HullVolume::new(&bp));
    for step in 1..24 {
        let y = 5.0 + lift + (step as f32) * 0.1;
        for pt in [Vec3::new(1.0, y, 0.0), Vec3::new(-1.0, y, 0.0), Vec3::new(0.0, y, 1.0), Vec3::new(0.0, y, -1.0)] {
            assert!(vol.local_solid(pt), "MCRN Dart bulkhead wall must have no seam gap at {pt:?}");
        }
    }
}

#[test]
fn test_armed_mag_boots_pull_hovering_crew_down_onto_zero_g_cockpit_floor() {
    let origin = Vec3::new(0.0, 260.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let bp = McrnDartBlueprint::new().craft();
    let lift = bp.wheel_ground_lift();
    let pose = world::CraftPose::parked(origin, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(bp, pose), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));
    let mut crew = PlanetaryAvatar::with_flight(
        origin + Vec3::new(0.45, 6.45 + lift, 0.0),
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::terrestrial(1.0))),
    );
    let mut m = crew.snapshot_manifest();
    m.credit_code(world::MAG_BOOTS_CODE, 1);
    assert!(m.equip_suit_code(world::MAG_BOOTS_CODE));
    crew.commit_manifest(m);
    assert!(crew.dispatch_trigger(crate::controls::InputTrigger::Key(winit::keyboard::KeyCode::KeyB)));
    for _ in 0..80 {
        crew.step_motion(0.02, &IdleKeys, &world);
    }
    assert!(eye_of(&crew).y < origin.y + 6.90 + lift);
}
