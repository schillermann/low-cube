use std::fs;
use glam::Vec3;
use world::{ClimateZone, CubePlanet, FacetedReliefFace, NullFace, PlanetaryWorld, RawAtom, VesselDeck as _};
use crate::black_box::PresenceSink;

struct PosSink(Vec3);
impl PresenceSink for PosSink {
    fn receive_presence(&mut self, presence: world::CompanionPresence) {
        self.0 = presence.transfer(|_, k, _, _| k.transfer(|pos, _, _, _, _| pos));
    }
}
use crate::argument_physics::ArgumentPhysics;
use crate::environment_physics::EnvironmentPhysics;
use crate::file_physics::FilePhysics;
use crate::gait::WalkGait;
use crate::physics::{EarthPhysics, PlanetaryPhysics, TunedPhysics};
use crate::server_physics::ServerPhysics;

fn evaluate_leap(physics: &dyn PlanetaryPhysics) -> f32 {
    let half = 8.0;
    let shelf = Box::new(
        FacetedReliefFace::in_zone(ClimateZone::Temperate, half, 16)
            .with_molded_block(0, 2, 0.0, RawAtom::turf_cube())
            .with_molded_block(0, 3, 0.0, RawAtom::turf_cube()),
    );
    let world = CubePlanet::new(vec![shelf], Box::new(NullFace));
    let mut flight = physics.surface_flight(1.0);

    let start_pos = world.constrain_to_surface(Vec3::new(0.25, 5.0, 0.85), 1.0);
    let stride = Vec3::new(0.0, 0.0, 0.1);

    flight.jump();
    let mut pos = start_pos;
    for _ in 0..5 {
        pos = flight.advance(1.0 / 60.0, pos, stride, &WalkGait::upright(), Vec3::Y, &world);
    }
    for _ in 0..120 {
        pos = flight.advance(1.0 / 60.0, pos, Vec3::ZERO, &WalkGait::upright(), Vec3::Y, &world);
    }
    pos.y
}

#[test]
fn test_earth_physics_clears_half_meter_shelf() {
    let final_y = evaluate_leap(&EarthPhysics::new());
    assert_eq!(final_y, 9.5);
}

#[test]
fn test_heavy_gravity_fails_to_clear_shelf() {
    let final_y = evaluate_leap(&TunedPhysics::new(35.0));
    assert_eq!(final_y, 9.0);
}

#[test]
fn test_low_gravity_clears_shelf() {
    let final_y = evaluate_leap(&TunedPhysics::new(5.0));
    assert_eq!(final_y, 9.5);
}

#[test]
fn test_argument_physics_parses_separate_value() {
    let args = vec!["--gravity".to_string(), "35".to_string()];
    let physics = ArgumentPhysics::new(args, Box::new(EarthPhysics::new()));
    let final_y = evaluate_leap(&physics);
    assert_eq!(final_y, 9.0);
}

#[test]
fn test_argument_physics_parses_inline_value() {
    let args = vec!["--gravity=35".to_string()];
    let physics = ArgumentPhysics::new(args, Box::new(EarthPhysics::new()));
    let final_y = evaluate_leap(&physics);
    assert_eq!(final_y, 9.0);
}

#[test]
fn test_argument_physics_fallback_when_empty() {
    let args = vec!["--other-flag".to_string()];
    let physics = ArgumentPhysics::new(args, Box::new(EarthPhysics::new()));
    let final_y = evaluate_leap(&physics);
    assert_eq!(final_y, 9.5);
}

#[test]
fn test_environment_physics_fallback_when_vars_unset() {
    let physics = EnvironmentPhysics::new(Box::new(EarthPhysics::new()));
    let final_y = evaluate_leap(&physics);
    assert_eq!(final_y, 9.5);
}

#[test]
fn test_file_physics_reads_custom_configuration() {
    let temp_path = std::env::temp_dir().join("test_server_gravity_elegant.toml");
    fs::write(
        &temp_path,
        "# Test config\n[physics]\ngravity = 35\n",
    )
    .expect("Failed to write temporary test config");

    let fallback = Box::new(EarthPhysics::new());
    let file_physics = FilePhysics::new(temp_path.to_str().unwrap().to_string(), fallback);
    let final_y = evaluate_leap(&file_physics);

    let _ = fs::remove_file(temp_path);
    assert_eq!(final_y, 9.0);
}

#[test]
fn test_file_physics_missing_file_falls_back_to_earth() {
    let fallback = Box::new(EarthPhysics::new());
    let file_physics = FilePhysics::new("non_existent_config_file_98765.toml".to_string(), fallback);
    let final_y = evaluate_leap(&file_physics);
    assert_eq!(final_y, 9.5);
}

#[test]
fn test_server_physics_fallback_chain() {
    let server_physics = ServerPhysics::new(Box::new(EarthPhysics::new()));
    let final_y = evaluate_leap(&server_physics);
    assert_eq!(final_y, 9.5);
}

#[test]
fn test_doorframe_blocks_one_block_narrow_gap_and_low_lintel_but_allows_two_block_wide_four_block_high_doorway() {
    use world::{BlockMold, Face, FacetedReliefFace};

    let mut face = FacetedReliefFace::in_zone(ClimateZone::Temperate, 8.0, 32);
    let (avatar_pos, eye) = (Vec3::new(0.25, 8.0, 0.75), Vec3::new(0.25, 8.92, 0.75));
    // Build left pillar at u = -1 (x in [-0.5, 0.0], z in [-0.5, 0.0]) and right pillar at u = 1 (x in [0.5, 1.0], z in [-0.5, 0.0]) with overhead lintel -> 1-block (0.5m) doorframe at u = 0
    for _ in 0..5 {
        assert!(face.place_molded_block(Vec3::new(-0.25, 8.92, 0.75), Vec3::new(0.0, -0.75, -0.75).normalize(), avatar_pos, BlockMold::cube()));
        assert!(face.place_molded_block(Vec3::new(0.75, 8.92, 0.75), Vec3::new(0.0, -0.75, -0.75).normalize(), avatar_pos, BlockMold::cube()));
    }
    assert!(face.place_molded_block(Vec3::new(0.25, 8.92, -0.25), Vec3::new(-1.0, 1.45, 0.0).normalize(), avatar_pos, BlockMold::cube()));
    let narrow_world = CubePlanet::new(vec![Box::new(face)], Box::new(NullFace));
    let mut flight = EarthPhysics::new().surface_flight(1.0);
    let mut pos = narrow_world.constrain_to_surface(Vec3::new(0.25, 12.0, 0.25), 1.0);
    let base_y = pos.y;
    for step in 0..45 {
        if step == 10 {
            flight.jump();
        }
        pos = flight.advance(1.0 / 60.0, pos, Vec3::new(0.0, 0.0, -0.05), &WalkGait::upright(), Vec3::Y, &narrow_world);
    }
    assert!(
        pos.z > -0.10 && pos.y <= base_y + 0.60,
        "1-block-wide (0.5m) doorway must block walking and jumping without catapulting avatar over lintel, got {pos:?}"
    );

    // Build 2-block-wide doorway (pillars at u = -1 and u = 2, opening at u = 0..1 -> x in [0.0, 1.0]) with 5th-block lintel (2.0m clearance)
    let mut wide_face = FacetedReliefFace::in_zone(ClimateZone::Temperate, 8.0, 32);
    for _ in 0..5 {
        assert!(wide_face.place_molded_block(Vec3::new(-0.25, 8.92, 0.75), Vec3::new(0.0, -0.75, -0.75).normalize(), avatar_pos, BlockMold::cube()));
        assert!(wide_face.place_molded_block(Vec3::new(1.25, 8.92, 0.75), Vec3::new(0.0, -0.75, -0.75).normalize(), avatar_pos, BlockMold::cube()));
    }
    assert!(wide_face.place_molded_block(Vec3::new(0.75, 8.92, -0.25), Vec3::new(-1.0, 1.45, 0.0).normalize(), avatar_pos, BlockMold::cube()));
    let wide_world = CubePlanet::new(vec![Box::new(wide_face)], Box::new(NullFace));
    let mut wide_pos = wide_world.constrain_to_surface(Vec3::new(0.50, 12.0, 0.25), 1.0);
    for _ in 0..30 {
        wide_pos = flight.advance(1.0 / 60.0, wide_pos, Vec3::new(0.0, 0.0, -0.05), &WalkGait::upright(), Vec3::Y, &wide_world);
    }
    assert!(wide_pos.z < -0.50 && (wide_pos.y - base_y).abs() < 0.05, "2-block-wide doorway with 4-block vertical clearance must allow passage, got {wide_pos:?}");
    let _ = eye;
}

#[test]
fn test_mcrn_dart_ladder_and_open_hatch_walkthrough() {
    use winit::keyboard::KeyCode;
    use world::{
        BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MoldArchetype,
        SignalCommand, WorldEarthworks,
    };
    use crate::attire::{CrewPhysique, EvaAttire};
    use crate::avatar::{AvatarMotor, AvatarPresence, PlanetaryAvatar};
    use crate::controls::{InputTrigger, KeyMotion, KeyboardControls};
    use crate::flight::SurfaceFlight;

    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.6;
    let avatar = spot + Vec3::new(0.0, 0.0, 3.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar, rig_mold));
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &shipyard::McrnDartBlueprint::new().craft()));

    struct HatchSpot(Option<(world::CraftPose, Vec3)>);
    impl world::VesselSink for HatchSpot {
        fn receive_vessel(&mut self, bp: &world::CraftBlueprint, pose: world::CraftPose) {
            if let Some(p) = bp.parts().iter().find(|p| p.block_medium() == BlockMedium::CockpitHatch) {
                let (ox, oy, eq, _) = p.canonical_key();
                let lift = bp.wheel_ground_lift();
                self.0 = Some((pose, Vec3::new(ox as f32 * 0.5, eq as f32 * 0.0625 + lift + 1.0, oy as f32 * 0.5)));
            }
        }
    }
    let mut hspot = HatchSpot(None);
    world.present_vessels(&mut hspot);
    let (hpose, hlocal) = hspot.0.expect("MCRN Dart must have CockpitHatch");
    let hatch_center = [-0.5, 0.0, 0.5, 1.0]
        .into_iter()
        .find_map(|dy| {
            let probe = hpose.world_point_at(hlocal + Vec3::new(0.0, dy, -2.0));
            let face = world.aimed_surface_face(probe, Vec3::Z)?;
            (face.medium() == BlockMedium::CockpitHatch)
                .then(|| face.transfer(|c, n, _, _| c - n * 0.25))
        })
        .expect("MCRN Dart must expose CockpitHatch");
    let sill_y = hatch_center.y - 0.25;

    let mut forward = KeyMotion::idle();
    forward.register_trigger(InputTrigger::Key(KeyCode::KeyW), true);

    // Closed hatch must block walking into the cockpit
    let mut blocked = PlanetaryAvatar::at(Vec3::new(hatch_center.x, sill_y - 2.0, hatch_center.z - 1.15));
    blocked.rotate_view(std::f32::consts::PI / 0.001, 0.0);
    for _ in 0..120 {
        blocked.step_motion(1.0 / 60.0, &forward, &world);
    }
    let mut sink = PosSink(Vec3::ZERO);
    blocked.report_presence(&mut sink);
    assert!(sink.0.z < hatch_center.z - 0.20, "Closed CockpitHatch must block entry, got {:?}", sink.0);

    // Open hatch to stage 8 -> all crew builds climb the ladder (even over raised terrain where in_deep_shaft is false)
    // and walk cleanly through into the cabin without top-of-ladder jitter
    assert!(world.apply_signal_at(hatch_center, SignalCommand::HatchStage(8)).is_none());
    assert!(world.apply_signal_at(hatch_center + Vec3::X * 0.5, SignalCommand::HatchStage(8)).is_some());
    let plinth_eye = Vec3::new(hatch_center.x, sill_y - 1.0, hatch_center.z - 0.90);
    let _ = world.place_molded_surface_block(plinth_eye, Vec3::NEG_Y, avatar, BlockMold::cube());
    for start_dz in [-1.15, -0.95, -0.85] {
        for phys in [CrewPhysique::OrbitalCadet, CrewPhysique::DeckVanguard, CrewPhysique::from_region_bytes([41, 51, 51, 50])] {
            let mut player = PlanetaryAvatar::with_attire(
                Vec3::new(hatch_center.x, sill_y - 1.5, hatch_center.z + start_dz),
                Box::new(SurfaceFlight::terrestrial(1.0)),
                EvaAttire::astronaut().with_physique(phys),
            );
            player.rotate_view(std::f32::consts::PI / 0.001, 0.0);
            for _ in 0..150 {
                player.step_motion(1.0 / 60.0, &forward, &world);
            }
            player.report_presence(&mut sink);
            assert!(
                sink.0.z > hatch_center.z + 0.30 && (sink.0.y - (sill_y + 1.0)).abs() < 0.30,
                "Open MCRN Dart hatch (start_dz={start_dz}) must let player walk into cabin, got {:?} (hatch {hatch_center:?})",
                sink.0
            );
        }
    }
}

#[test]
fn test_parked_mcrn_dart_ladder_climbs_from_ground_level() {
    use winit::keyboard::KeyCode;
    use world::{
        BiomedCubeWorld, BlockMedium, VehicleAssembly,
        WorldEarthworks,
    };
    use crate::avatar::{AvatarMotor, AvatarPresence, PlanetaryAvatar};
    use crate::controls::{InputTrigger, KeyMotion, KeyboardControls};

    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.07, 40.0, 3.21), 0.0);
    let axes = glam::Quat::IDENTITY;
    let dart = shipyard::McrnDartBlueprint::new().craft();
    let assembly = VehicleAssembly::from_blueprint(dart, world::CraftPose::parked(spot, axes, Vec3::X));
    assert!(world.park_vehicle(assembly));

    let mut ladder_hit = None;
    for y_step in 0..8 {
        let probe = spot + Vec3::new(0.0, 0.25 + (y_step as f32) * 0.5, -3.0);
        if let Some(face) = world.aimed_surface_face(probe, Vec3::Z) {
            if face.medium() == BlockMedium::BoardingLadder {
                ladder_hit = Some(face.transfer(|c, _, _, _| c));
                break;
            }
        }
    }
    let lad = ladder_hit.expect("Parked MCRN Dart must expose climbable BoardingLadder rungs");
    let ground = world.constrain_to_surface(Vec3::new(lad.x, spot.y + 4.0, lad.z - 0.55), 1.0);
    let mut player = PlanetaryAvatar::at(ground);
    player.rotate_view(std::f32::consts::PI / 0.001, 0.0);
    let mut forward = KeyMotion::idle();
    forward.register_trigger(InputTrigger::Key(KeyCode::KeyW), true);
    for _ in 0..90 {
        player.step_motion(1.0 / 60.0, &forward, &world);
    }
    let mut sink = PosSink(Vec3::ZERO);
    player.report_presence(&mut sink);
    assert!(
        sink.0.y > ground.y + 1.5,
        "Player standing at ground {:?} must climb parked MCRN Dart ladder (got {:?}, lad={lad:?})",
        ground, sink.0
    );
    let cabin_eye = spot + Vec3::new(0.45, 7.1, -0.35);
    let couch_pos = spot + Vec3::new(0.0, 6.2, 0.0);
    let perched = world
        .board_vehicle(cabin_eye, (couch_pos - cabin_eye).normalize(), false)
        .expect("Clicking CrashCouch inside off-grid parked MCRN Dart must perch player in seat");
    assert!(perched.cockpit_screen_feed().is_some(), "Perched CrashCouch must retain live cockpit flatscreen feed");
}
