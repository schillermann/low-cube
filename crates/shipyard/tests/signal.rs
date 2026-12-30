use glam::Vec3;
use shipyard::McrnDartBlueprint;
use world::{
    AimedFace, BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraftBlueprint, CraftPose,
    HatchPose, MeshTarget, MoldArchetype, PlanetaryWorld, Quad, SignalCommand, VesselDeck,
    VesselSink, WorldEarthworks,
};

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

struct HatchProgress {
    progress: f32,
    pose: CraftPose,
    hatch_local: Vec3,
    outward: Vec3,
    panel_side: Vec3,
}

impl HatchProgress {
    fn sample(world: &dyn VesselDeck) -> (f32, CraftPose, Vec3, Vec3, Vec3) {
        let mut sink = Self {
            progress: -1.0,
            pose: CraftPose::parked(Vec3::ZERO, glam::Quat::IDENTITY, Vec3::Z),
            hatch_local: Vec3::ZERO,
            outward: Vec3::NEG_Z,
            panel_side: Vec3::X,
        };
        world.present_vessels(&mut sink);
        (sink.progress, sink.pose, sink.hatch_local, sink.outward, sink.panel_side)
    }

    fn of(world: &dyn VesselDeck) -> f32 {
        Self::sample(world).0
    }
}

impl VesselSink for HatchProgress {
    fn receive_vessel(&mut self, blueprint: &CraftBlueprint, pose: CraftPose) {
        self.pose = pose;
        let lift = blueprint.wheel_ground_lift();
        if let Some(part) = blueprint.parts().iter().find(|p| p.block_medium() == BlockMedium::CockpitHatch) {
            let (ox, oy, eq, st) = part.canonical_key();
            self.progress = HatchPose::from_code(st[0]).progress();
            self.hatch_local = Vec3::new(ox as f32 * 0.5, eq as f32 * 0.0625 + lift + 1.0, oy as f32 * 0.5);
            let (out, side) = match st[1] & 3 {
                0 => (Vec3::Z, Vec3::NEG_X),
                1 => (Vec3::X, Vec3::NEG_Z),
                2 => (Vec3::NEG_Z, Vec3::X),
                _ => (Vec3::NEG_X, Vec3::Z),
            };
            self.outward = out;
            self.panel_side = side;
        }
    }
}

fn face_target(face: AimedFace) -> Vec3 {
    face.transfer(|center, normal, _, _| center - normal * AimedFace::HALF_SPAN)
}

#[test]
fn integrated_inner_and_outer_airlock_jamb_panels_cycle_mcrn_dart_hatch() {
    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.6;
    let avatar = spot - Vec3::new(0.0, 0.0, 3.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar, rig_mold));
    let dart = McrnDartBlueprint::new().craft();
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &dart));

    let (_, pose, h, out, side) = HatchProgress::sample(&world);
    let mut outer_panel = None;
    for dy in [-0.5, 0.0, 0.5, 1.0] {
        let target_pt = pose.world_point_at(h + side * 0.62 + Vec3::Y * dy);
        let probe_eye = pose.world_point_at(h + side * 0.62 + Vec3::Y * dy + out * 1.4);
        let dir = (target_pt - probe_eye).normalize();
        if let Some(face) = world.aimed_surface_face(probe_eye, dir) {
            if face.medium() == BlockMedium::CockpitHatch {
                outer_panel = Some(face);
                break;
            }
        }
    }
    let outer_panel = outer_panel.expect("Exterior widened airlock jamb panel must be aimable");

    // Press exterior jamb panel -> opens Expanse plug-pocket airlock smoothly through all stages
    assert_eq!(world.apply_signal_at(face_target(outer_panel), SignalCommand::Toggle), Some(true));
    assert!(HatchProgress::of(&world) > 0.0 && HatchProgress::of(&world) < 0.25);
    for _ in 0..8 {
        let _ = world.step_surface(0.23);
    }
    assert!((HatchProgress::of(&world) - 1.0).abs() < 1e-4, "Airlock must open fully to stage 8");

    // While OPEN, aim from INSIDE the cabin at the interior jamb panel and close the airlock
    let panel_pos = outer_panel.transfer(|c, _, _, _| c);
    let inner_eye = panel_pos - out * 1.0;
    let inner_panel = world
        .aimed_surface_face(inner_eye, out)
        .expect("Interior jamb panel must remain aimable when airlock is open");
    assert_eq!(inner_panel.medium(), BlockMedium::CockpitHatch);
    assert_eq!(world.apply_signal_at(face_target(inner_panel), SignalCommand::Toggle), Some(false));
    for _ in 0..8 {
        let _ = world.step_surface(0.23);
    }
    assert!(HatchProgress::of(&world).abs() < 1e-4, "Airlock must close fully to stage 0 from inside");
}

#[test]
fn crane_mounted_rocket_presents_via_vessel_sink_and_opens_hatch_with_zero_terrain_rebuilds() {
    use world::TerrainMesh;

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
    let avatar = spot - Vec3::new(0.0, 0.0, 3.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar, rig_mold));
    let dart = McrnDartBlueprint::new().craft();
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &dart));

    let mut drain = QuadLog::empty();
    while world.drain_modified_patch(&mut drain).is_some() {}
    while world.drain_modified_slice(&mut drain).is_some() {}
    assert!(!world.pending_slices(), "Terrain slices must be clean before operating rocket hatch");

    let mut before = FingerprintSink { fingerprints: Vec::new() };
    world.present_vessels(&mut before);
    assert_eq!(before.fingerprints.len(), 1);

    let (_, pose, h, out, side) = HatchProgress::sample(&world);
    let mut panel_face = None;
    for dy in [-0.5, 0.0, 0.5, 1.0] {
        let target_pt = pose.world_point_at(h + side * 0.62 + Vec3::Y * dy);
        let probe_eye = pose.world_point_at(h + side * 0.62 + Vec3::Y * dy + out * 1.4);
        let dir = (target_pt - probe_eye).normalize();
        if let Some(face) = world.aimed_surface_face(probe_eye, dir) {
            if face.medium() == BlockMedium::CockpitHatch {
                panel_face = Some(face);
                break;
            }
        }
    }
    let panel = panel_face.expect("Airlock jamb panel");
    assert_eq!(world.apply_signal_at(face_target(panel), SignalCommand::Toggle), Some(true));
    assert!(!world.pending_slices(), "Operating crane-mounted rocket hatch must trigger ZERO terrain rebuilds");
    for _ in 0..8 {
        let _ = world.step_surface(0.23);
    }
    assert!(!world.pending_slices(), "Stepping crane-mounted rocket hatch must trigger ZERO terrain rebuilds");
    assert!((HatchProgress::of(&world) - 1.0).abs() < 1e-4);

    let mut after = FingerprintSink { fingerprints: Vec::new() };
    world.present_vessels(&mut after);
    assert_eq!(after.fingerprints.len(), 1);
    assert_ne!(before.fingerprints[0], after.fingerprints[0]);
}

#[test]
fn mcrn_dart_split_bakes_ladders_into_gpu_hull_and_parked_queries_stay_consistent() {
    use world::{CraftPose, SurfaceFrame, VesselDeck};

    let dart = McrnDartBlueprint::new().craft();
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let axes = frame.orientation();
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
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::Z * 3.0, rig_mold));
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &McrnDartBlueprint::new().craft()));

    let (_, pose, h, out, side) = HatchProgress::sample(&world);
    let mut leaf_face = None;
    let mut opposite_jamb_face = None;
    let mut panel_face = None;
    for dy in [-0.5, 0.0, 0.5, 1.0] {
        let aim = |s: f32| {
            let p = pose.world_point_at(h + side * s + Vec3::Y * dy + out * 1.4);
            let d = (pose.world_point_at(h + side * s + Vec3::Y * dy) - p).normalize();
            world.aimed_surface_face(p, d)
        };
        if leaf_face.is_none() {
            if let Some(f) = aim(0.0) {
                if f.medium() == BlockMedium::CockpitHatch { leaf_face = Some(f); }
            }
        }
        if opposite_jamb_face.is_none() {
            if let Some(f) = aim(-0.62) {
                if f.medium() == BlockMedium::CockpitHatch { opposite_jamb_face = Some(f); }
            }
        }
        if panel_face.is_none() {
            if let Some(f) = aim(0.62) {
                if f.medium() == BlockMedium::CockpitHatch { panel_face = Some(f); }
            }
        }
    }

    let leaf_face = leaf_face.expect("Center door leaf must be aimable");
    assert!(
        world.apply_signal_at(face_target(leaf_face), SignalCommand::Toggle).is_none(),
        "Clicking the door leaf itself must NOT open the hatch"
    );
    let leaf_pos = leaf_face.transfer(|c, _, _, _| c);
    let outside_eye = leaf_pos + out * 1.2;
    assert!(
        world.board_vehicle(outside_eye, -out, true).is_none(),
        "Right-clicking closed door leaf must NOT teleport player into cockpit helm"
    );
    assert!(
        world.board_vehicle(outside_eye, -out, false).is_none(),
        "Left-clicking closed door leaf must NOT teleport player onto cockpit CrashCouch"
    );
    let opp = opposite_jamb_face.expect("Opposite jamb must be aimable");
    assert!(
        world.apply_signal_at(face_target(opp), SignalCommand::Toggle).is_none(),
        "Clicking the non-panel jamb must NOT open the hatch"
    );
    let panel = panel_face.expect("Control panel jamb must be aimable");
    assert_eq!(
        world.apply_signal_at(face_target(panel), SignalCommand::Toggle),
        Some(true),
        "Clicking the control panel beside the door must open the hatch"
    );
}
