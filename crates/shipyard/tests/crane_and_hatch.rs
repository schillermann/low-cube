use glam::Vec3;
use shipyard::McrnDartBlueprint;
use world::{
    AimedFace, BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraftBlueprint, CraftPose,
    HatchForm, HatchPose, MoldArchetype, OrbitalFleetWorld, PlanetaryWorld, SignalCommand,
    VehicleAssembly, VesselDeck, VesselSink, WorldEarthworks,
};

struct HatchProbe(f32);

impl HatchProbe {
    fn progress_in(world: &dyn VesselDeck) -> f32 {
        let mut probe = Self(-1.0);
        world.present_vessels(&mut probe);
        probe.0
    }
}

impl VesselSink for HatchProbe {
    fn receive_vessel(&mut self, bp: &CraftBlueprint, _: CraftPose) {
        if let Some(p) = bp.parts().iter().find(|p| p.block_medium() == BlockMedium::CockpitHatch) {
            self.0 = HatchPose::from_code(p.canonical_key().3[0]).progress();
        }
    }
}

#[test]
fn mcrn_dart_mount_docks_boom_exclusively_at_door_frame_docking_marker() {
    let mut world = BiomedCubeWorld::barren(24);
    let spot = world.constrain_to_surface(Vec3::new(2.25, 24.0, 2.25), 0.0);
    let eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));

    // A craft without a CockpitHatch door-frame docking marker must be rejected by the crane!
    let hatchless_parts: Vec<_> = McrnDartBlueprint::new()
        .craft()
        .parts()
        .iter()
        .filter(|p| p.block_medium() != BlockMedium::CockpitHatch)
        .cloned()
        .collect();
    let hatchless = CraftBlueprint::commission(Vec3::ZERO, hatchless_parts);
    assert!(
        !world.build_rig_blueprint(eye, Vec3::NEG_Y, &hatchless),
        "Crane must refuse to dock a rocket lacking a CockpitHatch docking marker"
    );

    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &McrnDartBlueprint::new().craft()));

    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    let rig = snaps
        .iter()
        .flat_map(|s| s.columns().rigs().iter())
        .next()
        .expect("Expected mounted MCRN Dart rig");
    let (gq, hs, rs, turn) = rig.arm();
    let (du, dv) = match turn & 3 {
        0 => (1_i8, 0_i8),
        1 => (0, 1),
        2 => (-1, 0),
        _ => (0, -1),
    };
    let dock_rel = (i16::from(du) * i16::from(rs), i16::from(dv) * i16::from(rs));
    let dock_fq = i16::from(hs) * 2;
    let docked_hatch = rig.craft_cells().iter().find(|&&(ru, rv, fq, stamp)| {
        BlockMedium::from_code(stamp[2]) == BlockMedium::CockpitHatch
            && (ru, rv) == dock_rel
            && (fq - dock_fq).abs() <= 1
    });
    assert!(
        docked_hatch.is_some(),
        "Boom tip at rel={dock_rel:?}, hoist_q={dock_fq} (arm=({gq},{hs},{rs},{turn})) must dock directly onto the CockpitHatch doorway floor so the hollow crane arm encompasses the entire door"
    );
    assert!(rs >= 2, "Boom must bridge across ladder clearance to reach door-frame docking marker, got reach={rs}");
}

#[test]
fn adding_lower_wing_block_below_clearance_extends_crane_arm_outward() {
    let mut world = BiomedCubeWorld::barren(24);
    let spot = world.constrain_to_surface(Vec3::new(2.25, 24.0, 2.25), 0.0);
    let eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &McrnDartBlueprint::new().craft()));

    let read_arm = |w: &dyn PlanetaryWorld| {
        let mut snaps = Vec::new();
        w.collect_sector_snapshots(&mut snaps);
        let r = snaps.iter().flat_map(|s| s.columns().rigs().iter()).next().unwrap();
        (r.arm(), r.craft_cells().iter().map(|c| c.0).min().unwrap())
    };
    let (arm0, min_u0) = read_arm(&world);
    assert_eq!(min_u0, 3, "Entire MCRN Dart must keep 2 empty blocks clearance from vertical mast");

    let (wing_ru, wing_rv, wing_fq) = {
        let mut snaps = Vec::new();
        world.collect_sector_snapshots(&mut snaps);
        let r = snaps.iter().flat_map(|s| s.columns().rigs().iter()).next().unwrap();
        let &(ru, rv, fq, _) = r.craft_cells().iter().find(|c| c.0 == min_u0).unwrap();
        (ru, rv, fq)
    };
    let wing_y = spot.y + (f32::from(arm0.0) + f32::from(wing_fq)) * 0.25 + 0.25;
    let wing_eye = Vec3::new(spot.x + f32::from(wing_ru) * 0.5 - 0.75, wing_y, spot.z + f32::from(wing_rv) * 0.5);
    assert!(world.place_molded_surface_block(
        wing_eye,
        Vec3::X,
        wing_eye - Vec3::Z * 2.0,
        BlockMold::cube().in_medium(BlockMedium::TitaniumHull),
    ));
    let (arm1, min_u1) = read_arm(&world);
    assert_eq!(min_u1, 3, "Entire rocket must shift outward to maintain 2-block clearance");
    assert_eq!(arm1.2, arm0.2 + 1, "Crane arm must extend outward by +1 block when clearance is undercut");
}

#[test]
fn mcrn_dart_mounts_floor_pocket_cockpit_hatch() {
    let mut world = BiomedCubeWorld::barren(16);
    let spot = world.constrain_to_surface(Vec3::new(2.25, 16.0, 2.25), 0.0);
    let eye = spot + Vec3::Y * 1.6;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot + Vec3::Z * 3.0, rig_mold));
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &McrnDartBlueprint::new().craft()));

    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    let hatch_stamp = snaps
        .iter()
        .flat_map(|s| s.columns().rigs().iter())
        .flat_map(|rig| rig.craft_cells().iter())
        .find(|(_, _, _, stamp)| BlockMedium::from_code(stamp[2]) == BlockMedium::CockpitHatch)
        .map(|(_, _, _, stamp)| *stamp)
        .expect("McrnDartBlueprint must include a CockpitHatch");
    let pose = HatchPose::from_code(hatch_stamp[0]);
    assert_eq!(pose.form(), HatchForm::FloorPocket);
    assert!(!pose.passable());
}

#[test]
fn moving_and_spinning_orbital_dart_hatch_opens_fully_and_reverses_mid_motion() {
    let mut world = OrbitalFleetWorld::wrapping(BiomedCubeWorld::barren(16));
    let bp = McrnDartBlueprint::new().craft();
    let lift = bp.wheel_ground_lift();
    let pose = CraftPose::parked(Vec3::new(0.0, 260.0, 0.0), glam::Quat::IDENTITY, Vec3::Z);
    assert!(world.park_moving_vehicle(
        VehicleAssembly::from_blueprint(bp, pose),
        Vec3::new(20.0, 0.0, 15.0),
        Vec3::new(0.0, 2.5, 0.0),
        Vec3::ZERO,
    ));
    let eye = pose.world_point_at(Vec3::new(0.62, 6.0 + lift, -2.6));
    let face = world.aimed_surface_face(eye, Vec3::Z).expect("panel");
    let target = face.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
    assert_eq!(world.apply_signal_at(target, SignalCommand::Toggle), Some(true));
    for _ in 0..100 {
        let _ = world.step_surface(0.02);
    }
    let open = HatchProbe::progress_in(&world);
    assert!((open - 1.0).abs() < 1e-4, "Moving+spinning ship hatch must reach 100% stage 8, got {open}");

    let moved_pose = world.fleet().bodies()[0].pose();
    let moved_eye = moved_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, -2.6));
    let moved_dir = (moved_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, 0.0)) - moved_eye).normalize();
    let face2 = world.aimed_surface_face(moved_eye, moved_dir).expect("panel after move+spin");
    let target2 = face2.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
    assert_eq!(world.apply_signal_at(target2, SignalCommand::Toggle), Some(false));
    for _ in 0..35 {
        let _ = world.step_surface(0.02);
    }
    let mid = HatchProbe::progress_in(&world);
    assert!(mid > 0.1 && mid < 0.9, "Hatch must be mid-close before reversal, got {mid}");

    let mid_pose = world.fleet().bodies()[0].pose();
    let mid_eye = mid_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, -2.6));
    let mid_dir = (mid_pose.world_point_at(Vec3::new(0.62, 6.0 + lift, 0.0)) - mid_eye).normalize();
    let face3 = world.aimed_surface_face(mid_eye, mid_dir).expect("panel mid-motion");
    let target3 = face3.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
    assert_eq!(world.apply_signal_at(target3, SignalCommand::Toggle), Some(true));
    for _ in 0..100 {
        let _ = world.step_surface(0.02);
    }
    let reopened = HatchProbe::progress_in(&world);
    assert!((reopened - 1.0).abs() < 1e-4, "Mid-motion reversed hatch must reach 100% open, got {reopened}");
}

#[test]
fn parked_mcrn_dart_blocks_door_leaf_and_right_jamb_seating_at_eye_height() {
    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let dart = McrnDartBlueprint::new().craft();
    let lift = dart.wheel_ground_lift();
    let pose = CraftPose::parked(spot, glam::Quat::IDENTITY, Vec3::X);
    world.park_vehicle(VehicleAssembly::from_blueprint(dart, pose));

    for layer in 10..=14 {
        let y = spot.y + (layer as f32) * 0.5 + lift + 0.25;
        for (label, x_off) in [("center leaf", 0.0_f32), ("right jamb", -0.55_f32)] {
            let eye = Vec3::new(spot.x + x_off, y, spot.z - 2.2);
            let face = world
                .aimed_surface_face(eye, Vec3::Z)
                .unwrap_or_else(|| panic!("Parked Dart {label} at layer {layer} must be aimable"));
            let target = face.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
            assert_eq!(face.medium(), BlockMedium::CockpitHatch);
            assert!(world.apply_signal_at(target, SignalCommand::Toggle).is_none());
            assert!(world.board_vehicle(eye, Vec3::Z, false).is_none());
            assert!(world.board_vehicle(eye, Vec3::Z, true).is_none());
        }
    }

    let panel_eye = Vec3::new(spot.x + 0.55, spot.y + 12.0 * 0.5 + lift + 0.25, spot.z - 2.2);
    let panel_face = world.aimed_surface_face(panel_eye, Vec3::Z).expect("Parked Dart left control panel");
    let panel_target = panel_face.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
    assert_eq!(panel_face.medium(), BlockMedium::CockpitHatch);
    assert!(world.board_vehicle(panel_eye, Vec3::Z, false).is_none());
    assert_eq!(world.apply_signal_at(panel_target, SignalCommand::Toggle), Some(true));
    for _ in 0..8 {
        let _ = world.step_surface(0.23);
    }
    assert!((HatchProbe::progress_in(&world) - 1.0).abs() < 1e-4);
}

#[test]
fn off_grid_parked_rocket_door_opener_toggles_cleanly() {
    let mut world = BiomedCubeWorld::barren(32);
    let ground = world.constrain_to_surface(Vec3::new(0.0, 40.0, 4.5), 0.0);
    let dart = McrnDartBlueprint::new().craft();
    let lift = dart.wheel_ground_lift();
    // Parked on cell boundary (0.0, z=4.5) instead of 0.25-aligned grid center.
    let pose = CraftPose::parked(Vec3::new(0.0, ground.y, 4.5), glam::Quat::IDENTITY, Vec3::X);
    world.park_vehicle(VehicleAssembly::from_blueprint(dart, pose));

    let panel_eye = Vec3::new(0.62, ground.y + 12.0 * 0.5 + lift + 0.25, 4.5 - 2.2);
    let face = world.aimed_surface_face(panel_eye, Vec3::Z).expect("Off-grid parked door opener panel");
    let target = face.transfer(|c, n, _, _| c - n * AimedFace::HALF_SPAN);
    assert!(face.medium().boarding_access());
    assert_eq!(world.apply_signal_at(target, SignalCommand::Toggle), Some(true));
}

#[test]
fn crane_rejects_blueprint_while_undocked_rocket_occupies_pad() {
    let mut world = BiomedCubeWorld::barren(64);
    let spot = world.constrain_to_surface(Vec3::new(0.25, 40.0, 0.25), 0.0);
    let rig_mold = BlockMold::with_medium(
        MoldArchetype::FullCube,
        CardinalTurn::Forward,
        BlockMedium::CantileverRig,
    );
    let eye = spot + Vec3::Y * 1.62;
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot + Vec3::X * 2.5, rig_mold));

    let dart = McrnDartBlueprint::new().craft();
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &dart));

    let op_eye = Vec3::new(spot.x - 0.35, spot.y + 1.26, spot.z);
    let button_dir = (Vec3::new(spot.x + 0.265, spot.y + 0.97, spot.z) - op_eye).normalize();
    assert!(world.toggle_rig_clamp(op_eye, button_dir).altered());

    assert!(
        !world.build_rig_blueprint(eye, Vec3::NEG_Y, &dart),
        "Empty crane must refuse building a second rocket over an undocked craft occupying its pad"
    );

    struct Tally(usize);
    impl world::VesselSink for Tally {
        fn receive_vessel(&mut self, _: &world::CraftBlueprint, _: CraftPose) {
            self.0 += 1;
        }
    }
    let mut tally = Tally(0);
    world.present_vessels(&mut tally);
    assert_eq!(tally.0, 1, "Only the single undocked rocket may exist after rejected build");
}
