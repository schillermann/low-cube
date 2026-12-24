use glam::{Quat, Vec3};
use world::{
    BiomedCubeWorld, CosmicFrame, CraftIdentity, CraftPose, HeliosphereWorld, HullVolume,
    McrnDartBlueprint, OrbitalFleetWorld, PlanetaryWorld, SignalCommand, SolarEphemeris,
    SolarProportions, VehicleAssembly, VehicleAxes, VesselDeck, WorldEarthworks,
};
use crate::avatar::{AirlockAvatar, Avatar, AvatarMotor, AvatarOptics, PlanetaryAvatar};
use crate::controls::{KeyboardControls, LocomotionTarget};
use crate::eva_hull::EvaHullGuard;
use crate::flight::SurfaceFlight;
use crate::zero_g_flight::ZeroGFlight;

struct ForwardKeys;

impl KeyboardControls for ForwardKeys {
    fn drive_locomotion(&self, fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(fwd);
    }
}

struct WalkKeys(Vec3);

impl KeyboardControls for WalkKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.travel(self.0);
    }
}

fn tilted_deep_space_dart() -> (OrbitalFleetWorld<HeliosphereWorld>, CraftIdentity, CraftPose, f32) {
    let earth = BiomedCubeWorld::barren(16);
    let eph = SolarEphemeris::with_frame(
        SolarProportions::true_scale(16),
        0.0,
        CosmicFrame::DeepSpace([148, -138, -255]),
    );
    let mut world = OrbitalFleetWorld::wrapping(HeliosphereWorld::assembled(earth, eph, true));
    let bp = McrnDartBlueprint::new().craft();
    let ship_id = bp.identity();
    let lift = bp.wheel_ground_lift();
    // Matches the ~74 deg sideways orientation of the MCRN Dart in deep space (World 2).
    let rot = Quat::from_xyzw(0.5531988, -0.46604663, 0.23924597, -0.6477137).normalize();
    let pose = CraftPose::parked(
        Vec3::new(-1942.7, 2141.5, -543.9),
        VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y),
        Vec3::Z,
    )
    .rotated(rot);
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(bp, pose), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO));
    let jamb_world = pose.world_point_at(Vec3::new(0.5, 5.5 + lift, -1.0));
    assert_eq!(world.apply_signal_at(jamb_world, SignalCommand::HatchStage(8)), Some(true));
    (world, ship_id, pose, lift)
}

fn equip_jetpack(avatar: &mut dyn Avatar) {
    let mut m = avatar.snapshot_manifest();
    m.credit_code(world::EVA_JETPACK_CODE, 1);
    assert!(m.equip_suit_code(world::EVA_JETPACK_CODE));
    avatar.commit_manifest(m);
}

fn aim_at(avatar: &mut PlanetaryAvatar, target_world: Vec3) {
    let eye = avatar.sight_cone().gaze(|e, _| e);
    let dir = (target_world - eye).normalize();
    let yaw_deg = dir.z.atan2(dir.x).to_degrees() + 90.0;
    let pitch_deg = (-dir.y).clamp(-0.99, 0.99).asin().to_degrees();
    avatar.rotate_degrees(yaw_deg, pitch_deg);
}

#[test]
fn open_mcrn_dart_hatch_clears_full_one_meter_doorway_while_jambs_stay_solid() {
    let (world, _, pose, lift) = tilted_deep_space_dart();
    for lx in [-0.42_f32, -0.25, 0.0, 0.25, 0.42] {
        let pt = pose.world_point_at(Vec3::new(lx, 5.8 + lift, -1.0));
        assert!(!world.opaque_at(pt), "Open 1.0 m doorway must be clear at local.x={lx:+.2}");
    }
    for lx in [-0.62_f32, 0.62] {
        let pt = pose.world_point_at(Vec3::new(lx, 5.8 + lift, -1.0));
        assert!(world.opaque_at(pt), "Airlock jamb must remain solid at local.x={lx:+.2}");
    }
    // Sealed blueprint still blocks the entire doorway.
    let sealed = McrnDartBlueprint::new().craft();
    assert!(HullVolume::new(&sealed).local_solid(Vec3::new(0.0, 5.8 + lift, -1.0)));
}

#[test]
fn eva_jetpack_boards_tilted_deep_space_mcrn_dart_without_wall_clipping() {
    let (mut world, ship_id, pose, lift) = tilted_deep_space_dart();
    let start_world = pose.world_point_at(Vec3::new(0.0, 6.1 + lift, -2.5));
    let mut inner = PlanetaryAvatar::with_flight(
        start_world,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    aim_at(&mut inner, pose.world_point_at(Vec3::new(0.0, 6.1 + lift, 0.0)));
    let mut eva = AirlockAvatar::wrapping(Box::new(inner));
    equip_jetpack(&mut eva);

    let enter_dir = (pose.world_point_at(Vec3::new(0.0, 6.1 + lift, 0.0)) - start_world).normalize();
    let fly_in = WalkKeys(enter_dir);
    for step in 0..100 {
        let _ = world.step_surface(0.02);
        eva.step_motion(0.02, &fly_in, &world);
        let eye = eva.sight_cone().gaze(|e, _| e);
        assert!(
            !world.opaque_at(eye),
            "Astronaut eye must never slide into rocket wall during boarding (step={step}, local={:?})",
            pose.local_point_of(eye)
        );
    }
    let live_pose = world.resolve_deck_dynamics(ship_id).expect("dart live").0;
    let final_eye = live_pose.local_point_of(eva.sight_cone().gaze(|e, _| e));
    assert!(
        final_eye.z > -0.65 && final_eye.x.abs() < 0.72,
        "Jetpack astronaut must enter tilted MCRN Dart cockpit cleanly through open hatch (final_eye={final_eye:?})"
    );
}

#[test]
fn eva_jetpack_oblique_approach_near_door_and_ladder_never_clips_into_hull_wall() {
    let (mut world, _, pose, lift) = tilted_deep_space_dart();
    let cases = [
        ("diag_corner", Vec3::new(-1.0, 6.2 + lift, -2.2), Vec3::new(0.0, 6.0 + lift, 0.0)),
        ("near_ladder", Vec3::new(0.0, 5.2 + lift, -2.1), Vec3::new(0.0, 5.8 + lift, 0.0)),
        ("high_lintel", Vec3::new(0.0, 6.7 + lift, -2.3), Vec3::new(0.0, 6.3 + lift, 0.0)),
    ];
    for (label, start_local, target_local) in cases {
        let start_world = pose.world_point_at(start_local);
        let mut inner = PlanetaryAvatar::with_flight(
            start_world,
            Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
        );
        aim_at(&mut inner, pose.world_point_at(target_local));
        let mut eva = AirlockAvatar::wrapping(Box::new(inner));
        equip_jetpack(&mut eva);

        for step in 0..80 {
            let _ = world.step_surface(0.02);
            eva.step_motion(0.02, &ForwardKeys, &world);
            let eye = eva.sight_cone().gaze(|e, _| e);
            assert!(
                !world.opaque_at(eye),
                "Approach `{label}` clipped eye into solid hull at step {step} (local={:?})",
                pose.local_point_of(eye)
            );
        }
    }
}

struct RollKeys(f32);

impl KeyboardControls for RollKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
        target.roll(self.0);
    }
}

fn thrust_120hz(guard: &EvaHullGuard<'_>, start: Vec3, dir: Vec3) -> Vec3 {
    let dt = 1.0 / 120.0_f32;
    let (mut p, mut v) = (start, Vec3::ZERO);
    for _ in 0..120 {
        let next_v = v + dir * (6.8 * dt);
        (p, v) = guard.step_clear(p, (v + next_v) * (0.5 * dt), next_v);
    }
    p
}

#[test]
fn eva_120hz_jetpack_escapes_embedded_hull_overlap_without_tunneling_inward() {
    let (mut world, _, pose, lift) = tilted_deep_space_dart();
    let jamb_world = pose.world_point_at(Vec3::new(0.5, 5.5 + lift, -1.0));
    assert_eq!(world.apply_signal_at(jamb_world, SignalCommand::HatchStage(0)), Some(false));
    let embedded = pose.world_point_at(Vec3::new(-1.25, 6.24 + lift, -0.87));
    let guard = EvaHullGuard::new(Vec3::Y, &world);
    assert!(!guard.clear_at(embedded), "Test setup must start overlapping the tilted hull");

    let p_out = thrust_120hz(&guard, embedded, Vec3::NEG_X);
    assert!(guard.clear_at(p_out), "Outward 120 Hz thrust must finish clear of hull");
    assert!((p_out - embedded).length() > 2.0, "Outward 120 Hz jetpack must escape freely, not deadlock");

    let p_in = thrust_120hz(&guard, embedded, Vec3::X);
    let local_in = pose.local_point_of(p_in);
    assert!(guard.clear_at(p_in), "Inward thrust from overlap must depenetrate clear");
    assert!(
        local_in.x < -1.1 || local_in.z < -1.25,
        "Inward thrust must slide outside hull and never tunnel into cabin (local_in={local_in:?})"
    );
}

#[test]
fn eva_extract_clear_and_idle_nudge_free_embedded_hull_overlap() {
    let (world, _, pose, lift) = tilted_deep_space_dart();
    let embedded = pose.world_point_at(Vec3::new(-1.25, 6.24 + lift, -0.87));
    let guard = EvaHullGuard::new(Vec3::Y, &world);
    assert!(!guard.clear_at(embedded));

    let extracted = guard.extract_clear(embedded);
    assert!(guard.clear_at(extracted), "Checkpoint extraction must immediately reach clear surface");
    assert!(pose.local_point_of(extracted).x < -1.2, "Extraction must push outward, never into cabin");

    let mut cur = embedded;
    for _ in 0..20 {
        (cur, _) = guard.step_clear(cur, Vec3::ZERO, Vec3::ZERO);
    }
    assert!(guard.clear_at(cur), "Idle depenetration must smoothly free embedded astronaut");
}

#[test]
fn eva_collar_roll_near_hull_never_swings_body_into_wall() {
    let (mut world, _, pose, lift) = tilted_deep_space_dart();
    let clear_start = EvaHullGuard::new(Vec3::Y, &world)
        .extract_clear(pose.world_point_at(Vec3::new(-1.25, 6.24 + lift, -0.87)));
    let inner = PlanetaryAvatar::with_flight(
        clear_start,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let mut eva = AirlockAvatar::wrapping(Box::new(inner));
    equip_jetpack(&mut eva);

    let roll = RollKeys(1.0);
    for step in 0..60 {
        let _ = world.step_surface(1.0 / 120.0);
        eva.step_motion(1.0 / 120.0, &roll, &world);
        let eye = eva.sight_cone().gaze(|e, _| e);
        assert!(
            !world.opaque_at(eye),
            "Alt+A/D EVA roll near hull must never swing eye into solid wall (step={step})"
        );
    }
}

#[test]
fn cabin_walls_120hz_escapes_embedded_bulkhead_overlap_without_tunneling() {
    let (mut world, ship_id, pose, lift) = tilted_deep_space_dart();
    let embedded_world = pose.world_point_at(Vec3::new(-0.78, 6.12 + lift, 0.0));
    let mut crew = PlanetaryAvatar::with_flight(
        embedded_world,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::terrestrial(1.0))),
    );
    let toward_center = (pose.world_point_at(Vec3::new(0.0, 6.12 + lift, 0.0)) - embedded_world).normalize();
    let walk_in = WalkKeys(toward_center);
    for _ in 0..60 {
        let _ = world.step_surface(1.0 / 120.0);
        crew.step_motion(1.0 / 120.0, &walk_in, &world);
    }
    let live_pose = world.resolve_deck_dynamics(ship_id).expect("dart live").0;
    let local_eye = live_pose.local_point_of(crew.sight_cone().gaze(|e, _| e));
    assert!(
        local_eye.x > -0.60 && local_eye.x < 0.70,
        "120 Hz cabin walk must escape bulkhead overlap into clear cockpit (local_eye={local_eye:?})"
    );
}

struct IdleKeys;

impl KeyboardControls for IdleKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, _target: &mut dyn LocomotionTarget) {}
}

#[test]
fn opening_airlock_auto_aligns_body_to_tilted_rocket_while_keeping_gaze_on_door() {
    let (mut world, _, pose, lift) = tilted_deep_space_dart();
    let jamb_world = pose.world_point_at(Vec3::new(0.5, 5.5 + lift, -1.0));
    // Re-seal then open to stage 1 (just commanded open) to verify immediate alignment while door slides.
    assert_eq!(world.apply_signal_at(jamb_world, SignalCommand::HatchStage(0)), Some(false));
    let start_world = pose.world_point_at(Vec3::new(0.8, 6.4 + lift, -3.5));
    assert!(world.open_hatch_up_near(start_world).is_none(), "Sealed door must not auto-align");

    assert_eq!(world.apply_signal_at(jamb_world, SignalCommand::HatchStage(1)), Some(false));
    assert!(world.open_hatch_up_near(start_world).is_some(), "Unsealing door must activate 3.8 m approach zone");

    let mut inner = PlanetaryAvatar::with_flight(
        start_world,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let door_world = pose.world_point_at(Vec3::new(0.0, 6.1 + lift, -1.0));
    aim_at(&mut inner, door_world);
    let initial_dir = inner.sight_cone().gaze(|_, d| d);
    let mut eva = AirlockAvatar::wrapping(Box::new(inner));
    equip_jetpack(&mut eva);

    for _ in 0..80 {
        let _ = world.step_surface(1.0 / 120.0);
        eva.step_motion(1.0 / 120.0, &IdleKeys, &world);
    }
    let (aligned_eye, aligned_dir) = eva.sight_cone().gaze(|e, d| (e, d));
    let aligned_up = (aligned_eye - start_world).normalize();
    let ship_up = pose.normal().normalize();
    assert!(
        aligned_up.dot(ship_up) > 0.98,
        "Astronaut body must auto-align upright to tilted rocket upon opening hatch (dot={})",
        aligned_up.dot(ship_up)
    );
    assert!(
        aligned_dir.dot(initial_dir) > 0.98,
        "Crosshair gaze must stay locked on open doorway during horizon roll (dot={})",
        aligned_dir.dot(initial_dir)
    );
}
