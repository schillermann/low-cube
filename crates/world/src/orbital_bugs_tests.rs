use glam::{Quat, Vec3};
use crate::{
    BiomedCubeWorld, BlockMedium, BlockMold, CosmicFrame, CraftPose, HeliosphereWorld,
    McrnDartBlueprint, MountDomain, OrbitalFleetWorld, PlanetaryWorld, SignalCommand,
    SolarEphemeris, SolarProportions, SurfaceCoat, VehicleAssembly, VehicleAxes, VesselDeck,
    WorldEarthworks,
};

fn deep_space_dart_world() -> (OrbitalFleetWorld<HeliosphereWorld>, CraftPose, f32) {
    let earth = BiomedCubeWorld::barren(16);
    let eph = SolarEphemeris::with_frame(
        SolarProportions::true_scale(16),
        0.0,
        CosmicFrame::DeepSpace([10, 0, 0]),
    );
    let mut world = OrbitalFleetWorld::wrapping(HeliosphereWorld::assembled(earth, eph, true));
    let bp = McrnDartBlueprint::new().craft();
    let lift = bp.wheel_ground_lift();
    let tilt = Quat::from_axis_angle(Vec3::new(0.4, 0.2, 0.9).normalize(), 0.9);
    let pose = CraftPose::parked(
        Vec3::new(25.0, 12.0, -18.0),
        VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
        Vec3::Z,
    )
    .rotated(tilt);
    let asm = VehicleAssembly::from_blueprint(bp, pose);
    assert!(world.park_moving_vehicle(asm, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));
    (world, pose, lift)
}

#[test]
fn test_orbital_fleet_aimed_face_coat_hologram_and_hatch_signal_work_in_deep_space() {
    let (mut world, pose, lift) = deep_space_dart_world();
    // Aim straight at the sealed CockpitHatch jamb panel at cell (1, -2, layer 10 => x=0.5, y=5.0+lift, z=-1.0).
    let hatch_local = Vec3::new(0.0, 5.25 + lift, -1.0);
    let panel_local = Vec3::new(0.5, 5.25 + lift, -1.0);
    let panel_world = pose.world_point_at(panel_local);
    let eye = pose.world_point_at(Vec3::new(0.5, 6.25 + lift, -1.0));
    let dir = (panel_world - eye).normalize();

    let face = world
        .aimed_surface_face(eye, dir)
        .expect("OrbitalFleetWorld must resolve aimed_surface_face on orbital ships in DeepSpace");
    assert_eq!(face.medium(), BlockMedium::CockpitHatch);
    assert_eq!(world.aimed_surface_medium(eye, dir), Some(BlockMedium::CockpitHatch));
    let hatch_world = pose.world_point_at(hatch_local);
    assert!(world.opaque_at(hatch_world), "Sealed hatch must be solid before toggling");

    // Actuate hatch open via apply_signal_at on the jamb panel (Bug #1).
    let target = face.transfer(|c, n, _, _| c - n * crate::AimedFace::HALF_SPAN);
    assert_eq!(world.apply_signal_at(target, SignalCommand::Toggle), Some(true));
    assert_eq!(world.apply_signal_at(target, SignalCommand::HatchStage(8)), Some(true));
    assert!(
        !world.opaque_at(hatch_world),
        "Opened orbital hatch must become passable immediately"
    );

    // Paint and build against the lifted cockpit wall (Bug #1 + Bug #2: no 0.88m wheel_ground_lift shift).
    let wall_eye = pose.world_point_at(Vec3::new(0.0, 6.25 + lift, 0.0));
    let wall_target = pose.world_point_at(Vec3::new(1.0, 6.25 + lift, 0.0));
    let wall_dir = (wall_target - wall_eye).normalize();
    let plan = world
        .plan_molded_block(wall_eye, wall_dir, wall_eye, BlockMold::cube().in_medium(BlockMedium::CarbonSilicate))
        .expect("Orbital ship must emit a CraftRig hologram preview aligned with wheel_ground_lift");
    assert_eq!(plan.domain(), MountDomain::CraftRig);

    let coat = SurfaceCoat::SignalRed;
    assert!(world.coat_surface(wall_eye, wall_dir, coat), "Painting orbital ship hull must succeed");
    assert_eq!(world.aimed_surface_coat(wall_eye, wall_dir), Some(coat));

    let before_parts = world.fleet().bodies()[0].blueprint().part_count();
    assert!(
        world.place_molded_surface_block(wall_eye, wall_dir, wall_eye, BlockMold::cube().in_medium(BlockMedium::CarbonSilicate)),
        "Placing block on lifted orbital ship must succeed"
    );
    assert_eq!(world.fleet().bodies()[0].blueprint().part_count(), before_parts + 1);
    assert_eq!(
        world.harvest_surface(wall_eye, wall_dir),
        Some(BlockMedium::CarbonSilicate),
        "Harvesting newly placed block at exact lifted ray must succeed"
    );
    assert_eq!(world.fleet().bodies()[0].blueprint().part_count(), before_parts);
}

#[test]
fn test_unpiloted_free_flight_ship_stops_on_planetary_crust_instead_of_falling_through() {
    let earth = BiomedCubeWorld::barren(16);
    let eph = SolarEphemeris::new(SolarProportions::true_scale(16), 0.0);
    let mut world = OrbitalFleetWorld::wrapping(HeliosphereWorld::assembled(earth, eph, true));
    let ground = world.constrain_to_surface(Vec3::new(0.25, 24.0, 0.25), 0.0);
    let bp = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(
        ground + Vec3::Y * 8.0,
        VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
        Vec3::Z,
    );
    let asm = VehicleAssembly::from_blueprint(bp, pose);
    assert!(world.park_moving_vehicle(asm, Vec3::new(0.0, -14.0, 0.0), Vec3::ZERO, Vec3::ZERO));

    for _ in 0..180 {
        world.step_surface(1.0 / 60.0);
    }
    let settled_origin = world.fleet().bodies()[0].pose().origin();
    let alt = settled_origin.y - ground.y;
    assert!(
        alt >= -0.05,
        "Unpiloted falling rocket must stop on planetary crust instead of falling through (alt={alt:.3})"
    );
    assert!(
        world.fleet().bodies()[0].motion().linear_vel().y >= -0.05,
        "Downward velocity must be arrested on crust contact"
    );
}

#[test]
fn test_reconcile_cosmic_frame_applies_velocity_shift_to_orbital_fleet() {
    let earth = BiomedCubeWorld::barren(16);
    let props = SolarProportions::true_scale(16);
    let eph = SolarEphemeris::new(props, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(HeliosphereWorld::assembled(earth, eph, true));
    let far_probe = Vec3::new(90_000.0, 0.0, 0.0);
    let bp = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(far_probe, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    let initial_vel = Vec3::new(5.0, 0.0, 0.0);
    assert!(world.park_moving_vehicle(
        VehicleAssembly::from_blueprint(bp, pose),
        initial_vel,
        Vec3::ZERO,
        Vec3::ZERO,
    ));

    let handoff = world
        .reconcile_cosmic_frame(far_probe, initial_vel)
        .expect("Far probe outside Earth bubble must hand off to DeepSpace");
    let expected_vel = handoff.next_vel();
    let actual_vel = world.fleet().bodies()[0].motion().linear_vel();
    assert!(
        (actual_vel - expected_vel).length() < 1e-2,
        "Orbital fleet velocity must receive full frame velocity shift (expected={expected_vel:?}, actual={actual_vel:?})"
    );
}

#[test]
fn test_vehicle_axes_repeated_rotations_stay_orthonormal() {
    let mut pose = CraftPose::parked(
        Vec3::ZERO,
        VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
        Vec3::Z,
    );
    let step = Quat::from_euler(glam::EulerRot::XYZ, 0.0073, -0.0051, 0.0097);
    for _ in 0..10_000 {
        pose = pose.rotated(step);
    }
    let m = pose.model_matrix();
    let (t, n, b) = (m.x_axis.truncate(), m.y_axis.truncate(), m.z_axis.truncate());
    assert!((t.length() - 1.0).abs() < 1e-4, "tangent unit length drifted: {}", t.length());
    assert!((n.length() - 1.0).abs() < 1e-4, "normal unit length drifted: {}", n.length());
    assert!((b.length() - 1.0).abs() < 1e-4, "bitangent unit length drifted: {}", b.length());
    assert!(t.dot(n).abs() < 1e-4 && t.dot(b).abs() < 1e-4 && n.dot(b).abs() < 1e-4, "axes sheared");
}

#[test]
fn test_decoded_skewed_craft_pose_orthonormalizes_world_local_round_trip() {
    // Reproduces legacy world_2 save axes with ~5e-5 non-orthogonality
    let skewed = VehicleAxes::new(
        Vec3::new(0.4511291, -0.8255815, -0.33896565),
        Vec3::new(0.8683937, 0.49369314, -0.046470203),
        Vec3::new(-0.20573434, 0.27342403, -0.9396343),
    );
    let raw = CraftPose::parked(Vec3::new(-1942.75, 2141.55, -543.82), skewed, Vec3::X);
    let mut bytes = Vec::new();
    raw.inscribe(&mut bytes);
    let (decoded, _) = CraftPose::decode(&bytes).expect("decode pose");
    let local = Vec3::new(0.55, 7.68, -0.02);
    let round_trip = decoded.local_point_of(decoded.world_point_at(local));
    assert!(
        (round_trip - local).length() < 1e-5,
        "Decoded CraftPose must round-trip local<->world with zero sideways drift, got err={:?}",
        round_trip - local
    );
}
