use glam::Vec3;
use crate::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MeshTarget, MoldArchetype,
    PlanetaryWorld, Quad, WorldEarthworks,
};
use super::AirlockDrive;

struct QuadLog {
    quads: Vec<Quad>,
}

impl QuadLog {
    const fn empty() -> Self {
        Self { quads: Vec::new() }
    }
}

impl MeshTarget for QuadLog {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[test]
fn integrated_inner_and_outer_airlock_jamb_panels_cycle_mcrn_dart_hatch() {
    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.6;
    let avatar = spot + Vec3::new(0.0, 0.0, 3.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar, rig_mold));
    let dart = crate::McrnDartBlueprint::new().craft();
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &dart));

    // Aim at the widened right-hand exterior jamb panel
    let mut outer_panel = None;
    for y_step in 8..18 {
        let probe_eye = spot + Vec3::new(0.62, (y_step as f32) * 0.5, -3.0);
        if let Some(face) = world.aimed_surface_face(probe_eye, Vec3::Z) {
            if face.medium() == BlockMedium::CockpitHatch {
                outer_panel = Some(face);
                break;
            }
        }
    }
    let outer_panel = outer_panel.expect("Exterior widened airlock jamb panel must be aimable");

    // Press exterior jamb panel -> opens Expanse plug-pocket airlock through all 8 stages
    let mut drive = AirlockDrive::empty();
    assert!(drive.cycle_at(outer_panel, &mut world));
    assert_eq!(drive.active_count(), 1);
    let mut open_stages = 0;
    for _ in 0..10 {
        drive.advance(0.23);
        if drive.step_world(&mut world) {
            open_stages += 1;
        }
    }
    assert_eq!(open_stages, 8, "Airlock must open smoothly through all 8 Expanse stages");
    assert_eq!(drive.active_count(), 0);

    // While OPEN, aim from INSIDE the cabin at the interior jamb panel and close the airlock
    let panel_pos = outer_panel.transfer(|c, _, _, _| c);
    let inner_eye = Vec3::new(panel_pos.x, panel_pos.y, panel_pos.z + 1.0);
    let inner_panel = world
        .aimed_surface_face(inner_eye, Vec3::NEG_Z)
        .expect("Interior jamb panel must remain aimable when airlock is open");
    assert_eq!(inner_panel.medium(), BlockMedium::CockpitHatch);
    assert!(drive.cycle_at(inner_panel, &mut world));
    let mut close_stages = 0;
    for _ in 0..10 {
        drive.advance(0.23);
        if drive.step_world(&mut world) {
            close_stages += 1;
        }
    }
    assert_eq!(close_stages, 8, "Airlock must close smoothly through all 8 Expanse stages from inside");
}

#[test]
fn crane_mounted_rocket_presents_via_vessel_sink_and_opens_hatch_with_zero_terrain_rebuilds() {
    use crate::{CraftBlueprint, CraftPose, TerrainMesh, VesselDeck, VesselSink};

    struct FingerprintSink {
        fingerprints: Vec<u64>,
    }

    impl VesselSink for FingerprintSink {
        fn receive_vessel(&mut self, blueprint: &CraftBlueprint, _pose: CraftPose) {
            self.fingerprints.push(blueprint.hull_fingerprint());
        }
    }

    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.6;
    let avatar = spot + Vec3::new(0.0, 0.0, 3.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar, rig_mold));
    let dart = crate::McrnDartBlueprint::new().craft();
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &dart));

    let mut drain = QuadLog::empty();
    while world.drain_modified_patch(&mut drain).is_some() {}
    while world.drain_modified_slice(&mut drain).is_some() {}
    assert!(!world.pending_slices(), "Terrain slices must be clean before operating rocket hatch");

    let mut before = FingerprintSink { fingerprints: Vec::new() };
    world.present_vessels(&mut before);
    assert_eq!(before.fingerprints.len(), 1);

    let mut panel_face = None;
    for y_step in 8..18 {
        let probe_eye = spot + Vec3::new(0.62, (y_step as f32) * 0.5, -3.0);
        if let Some(face) = world.aimed_surface_face(probe_eye, Vec3::Z) {
            if face.medium() == BlockMedium::CockpitHatch {
                panel_face = Some(face);
                break;
            }
        }
    }
    let mut drive = AirlockDrive::empty();
    assert!(drive.cycle_at(panel_face.expect("Airlock jamb panel"), &mut world));
    assert!(!world.pending_slices(), "Operating crane-mounted rocket hatch must trigger ZERO terrain rebuilds");

    let mut after = FingerprintSink { fingerprints: Vec::new() };
    world.present_vessels(&mut after);
    assert_eq!(after.fingerprints.len(), 1);
    assert_ne!(before.fingerprints[0], after.fingerprints[0]);
}

#[test]
fn mcrn_dart_split_bakes_ladders_into_gpu_hull_and_parked_queries_stay_consistent() {
    use crate::{CraftPose, SurfaceFrame, VehicleAxes, VesselDeck};

    let dart = crate::McrnDartBlueprint::new().craft();
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let axes = VehicleAxes::new(frame.tangent(), frame.bitangent(), frame.normal());
    let parked = CraftPose::parked(Vec3::ZERO, axes, Vec3::Z);

    let (mut cpu, mut local, mut kin) = (QuadLog::empty(), QuadLog::empty(), QuadLog::empty());
    dart.emit_at(parked, &mut cpu);
    dart.emit_local_hull(&mut local);
    dart.emit_kinematic_parts(parked, &mut kin);
    assert_eq!(local.quads.len() + kin.quads.len(), cpu.quads.len());

    let mut world = BiomedCubeWorld::barren(16);
    let spot = Vec3::new(2.25, 16.0, 2.25);
    let ground = world.constrain_to_surface(spot, 0.0);
    let crane_eye = ground + Vec3::new(0.0, 1.4, 0.0);
    let crane_dir = Vec3::NEG_Y;
    let crane_mold = BlockMold::cube().in_medium(BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(crane_eye, crane_dir, ground + Vec3::new(0.0, 0.0, 3.0), crane_mold));
    assert!(world.build_rig_blueprint(crane_eye, crane_dir, &dart));

    for step in 0..32 {
        let angle = (step as f32) * (std::f32::consts::TAU / 32.0);
        let eye = ground + Vec3::new(angle.cos() * 4.0, 1.5, angle.sin() * 4.0);
        let dir = (ground + Vec3::new(angle.cos() * 2.5, 0.0, angle.sin() * 2.5) - eye).normalize();
        let _ = world.plan_molded_block(eye, dir, eye - Vec3::Y, BlockMold::cube());
    }
}

#[test]
fn clicking_door_leaf_does_not_open_hatch_only_side_panel_does() {
    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.6;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot + Vec3::Z * 3.0, rig_mold));
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &crate::McrnDartBlueprint::new().craft()));

    let mut leaf_face = None;
    let mut opposite_jamb_face = None;
    let mut panel_face = None;
    for y_step in 8..18 {
        let y = (y_step as f32) * 0.5;
        if leaf_face.is_none() {
            if let Some(f) = world.aimed_surface_face(spot + Vec3::new(0.0, y, -3.0), Vec3::Z) {
                if f.medium() == BlockMedium::CockpitHatch { leaf_face = Some(f); }
            }
        }
        if opposite_jamb_face.is_none() {
            if let Some(f) = world.aimed_surface_face(spot + Vec3::new(-0.62, y, -3.0), Vec3::Z) {
                if f.medium() == BlockMedium::CockpitHatch { opposite_jamb_face = Some(f); }
            }
        }
        if panel_face.is_none() {
            if let Some(f) = world.aimed_surface_face(spot + Vec3::new(0.62, y, -3.0), Vec3::Z) {
                if f.medium() == BlockMedium::CockpitHatch { panel_face = Some(f); }
            }
        }
    }

    let mut drive = AirlockDrive::empty();
    let leaf_face = leaf_face.expect("Center door leaf must be aimable");
    assert!(
        !drive.cycle_at(leaf_face, &mut world),
        "Clicking the door leaf itself must NOT open the hatch"
    );
    let leaf_pos = leaf_face.transfer(|c, _, _, _| c);
    let outside_eye = Vec3::new(leaf_pos.x, leaf_pos.y, leaf_pos.z - 1.2);
    assert!(
        world.board_vehicle(outside_eye, Vec3::Z, true).is_none(),
        "Right-clicking closed door leaf must NOT teleport player into cockpit helm"
    );
    assert!(
        world.board_vehicle(outside_eye, Vec3::Z, false).is_none(),
        "Left-clicking closed door leaf must NOT teleport player onto cockpit CrashCouch"
    );
    assert!(
        !drive.cycle_at(opposite_jamb_face.expect("Opposite jamb must be aimable"), &mut world),
        "Clicking the non-panel jamb must NOT open the hatch"
    );
    assert_eq!(drive.active_count(), 0);
    assert!(
        drive.cycle_at(panel_face.expect("Control panel jamb must be aimable"), &mut world),
        "Clicking the control panel beside the door must open the hatch"
    );
    assert_eq!(drive.active_count(), 1);
}

#[test]
fn parked_mcrn_dart_blocks_door_leaf_and_right_jamb_seating_at_eye_height() {
    use crate::{CraftPose, VehicleAssembly, VehicleAxes};

    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let dart = crate::McrnDartBlueprint::new().craft();
    let lift = dart.wheel_ground_lift();
    let pose = CraftPose::parked(spot, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::X);
    world.park_vehicle(VehicleAssembly::from_blueprint(dart, pose));

    let mut drive = AirlockDrive::empty();
    for layer in 10..=14 {
        let y = spot.y + (layer as f32) * 0.5 + lift + 0.25;
        for (label, x_off) in [("center leaf", 0.0_f32), ("right jamb", -0.55_f32)] {
            let eye = Vec3::new(spot.x + x_off, y, spot.z - 2.2);
            let face = world
                .aimed_surface_face(eye, Vec3::Z)
                .unwrap_or_else(|| panic!("Parked Dart {label} at layer {layer} must be aimable"));
            assert_eq!(
                face.medium(),
                BlockMedium::CockpitHatch,
                "Parked Dart {label} at layer {layer} must intercept ray as CockpitHatch, not interior"
            );
            assert!(
                !drive.cycle_at(face, &mut world),
                "Clicking parked Dart {label} at layer {layer} must NOT cycle the hatch"
            );
            assert!(
                world.board_vehicle(eye, Vec3::Z, false).is_none(),
                "Right-clicking parked Dart {label} at layer {layer} must NOT seat player inside rocket"
            );
            assert!(
                world.board_vehicle(eye, Vec3::Z, true).is_none(),
                "Helm-clicking parked Dart {label} at layer {layer} must NOT embark inside rocket"
            );
        }
    }

    let panel_eye = Vec3::new(spot.x + 0.55, spot.y + 12.0 * 0.5 + lift + 0.25, spot.z - 2.2);
    let panel_face = world
        .aimed_surface_face(panel_eye, Vec3::Z)
        .expect("Parked Dart left control panel must be aimable");
    assert_eq!(panel_face.medium(), BlockMedium::CockpitHatch);
    assert!(
        world.board_vehicle(panel_eye, Vec3::Z, false).is_none(),
        "Control panel must never seat player"
    );
    assert!(
        drive.cycle_at(panel_face, &mut world),
        "Clicking left control panel on parked Dart must open the hatch"
    );
    assert_eq!(drive.active_count(), 1);
}
