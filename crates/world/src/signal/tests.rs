use glam::Vec3;
use crate::{
    AimedFace, BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, MeshTarget, MoldArchetype,
    PlanetaryWorld, Quad, WorldEarthworks,
};
use super::{PairingOutcome, RadioChannel, SignalRelay};

struct QuadCollector {
    quads: Vec<Quad>,
}

impl QuadCollector {
    const fn empty() -> Self {
        Self { quads: Vec::new() }
    }

    fn count(&self) -> usize {
        self.quads.len()
    }
}

impl MeshTarget for QuadCollector {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[test]
fn pairing_assigns_channel_and_toggles_link_on_repeat() {
    let mut relay = SignalRelay::empty();
    let btn_face = AimedFace::new(Vec3::new(0.25, 4.75, 0.25), Vec3::Y, (Vec3::X, Vec3::Z), BlockMedium::SignalButton);
    let beacon_face = AimedFace::new(Vec3::new(2.25, 4.75, 0.25), Vec3::Y, (Vec3::X, Vec3::Z), BlockMedium::LaserBeacon);

    assert_eq!(relay.pair_at(Some(btn_face)), PairingOutcome::Armed(RadioChannel::from_code(0)));
    assert!(relay.pairing_armed());
    assert_eq!(relay.pair_at(Some(beacon_face)), PairingOutcome::Linked(RadioChannel::from_code(0)));
    assert!(!relay.pairing_armed());
    assert_eq!(relay.link_count(), 1);
    assert_eq!(relay.active_pulse_count(), 1);

    // Second pairing on the same pair unlinks it
    assert_eq!(relay.pair_at(Some(btn_face)), PairingOutcome::Armed(RadioChannel::from_code(0)));
    assert_eq!(relay.pair_at(Some(beacon_face)), PairingOutcome::Unlinked(RadioChannel::from_code(0)));
    assert_eq!(relay.link_count(), 0);
}

#[test]
fn xray_highlights_linked_target_when_aiming_at_button_and_vice_versa() {
    let mut relay = SignalRelay::empty();
    let btn_face = AimedFace::new(Vec3::new(0.25, 4.75, 0.25), Vec3::Y, (Vec3::X, Vec3::Z), BlockMedium::SignalButton);
    let beacon_face = AimedFace::new(Vec3::new(2.25, 4.75, 0.25), Vec3::Y, (Vec3::X, Vec3::Z), BlockMedium::LaserBeacon);
    let _ = relay.pair_at(Some(btn_face));
    let _ = relay.pair_at(Some(beacon_face));

    let mut target_xray = QuadCollector::empty();
    relay.emit_xray(Some(btn_face), &mut target_xray);
    assert!(target_xray.count() > 0, "Aiming at button must emit through-walls wireframe on target");

    let mut button_xray = QuadCollector::empty();
    relay.emit_xray(Some(beacon_face), &mut button_xray);
    assert!(button_xray.count() > 0, "Aiming at target must emit through-walls wireframe on button");

    let mut idle_xray = QuadCollector::empty();
    relay.emit_xray(None, &mut idle_xray);
    assert_eq!(idle_xray.count(), 0, "Looking away must keep view clean without cable clutter");
}

#[test]
fn pressing_linked_signal_button_toggles_world_beacon_and_emits_pulse() {
    let mut world = BiomedCubeWorld::barren(16);
    let avatar = Vec3::new(0.0, 9.5, 3.0);
    let btn_eye = Vec3::new(0.25, 9.8, 0.25);
    let beacon_eye = Vec3::new(1.75, 9.8, 0.25);
    let down = Vec3::NEG_Y;

    let btn_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::SignalButton);
    let beacon_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::LaserBeacon);
    assert!(world.place_molded_surface_block(btn_eye, down, avatar, btn_mold));
    assert!(world.place_molded_surface_block(beacon_eye, down, avatar, beacon_mold));

    let btn_face = world.aimed_surface_face(btn_eye, down).expect("placed SignalButton face");
    let beacon_face = world.aimed_surface_face(beacon_eye, down).expect("placed LaserBeacon face");
    assert_eq!(btn_face.medium(), BlockMedium::SignalButton);
    assert_eq!(beacon_face.medium(), BlockMedium::LaserBeacon);

    let mut relay = SignalRelay::empty();
    assert_eq!(relay.pair_at(Some(btn_face)), PairingOutcome::Armed(RadioChannel::from_code(0)));
    assert_eq!(relay.pair_at(Some(beacon_face)), PairingOutcome::Linked(RadioChannel::from_code(0)));
    relay.advance(1.0); // retire link confirmation pulse
    assert_eq!(relay.active_pulse_count(), 0);

    assert!(relay.press_at(btn_face, &mut world));
    assert_eq!(relay.active_pulse_count(), 1);
    let mut pulse_quads = QuadCollector::empty();
    relay.emit_world_cues(&mut pulse_quads);
    assert!(pulse_quads.count() > 0);

    relay.advance(1.0);
    assert_eq!(relay.active_pulse_count(), 0);
}

#[test]
fn pressing_button_linked_to_rocket_hatch_runs_two_phase_expanse_plug_slide() {
    let mut world = BiomedCubeWorld::barren(16);
    let avatar = Vec3::new(0.0, 9.5, 3.0);
    let btn_eye = Vec3::new(0.25, 9.8, 0.25);
    let hatch_eye = Vec3::new(1.75, 9.8, 0.25);
    let down = Vec3::NEG_Y;

    let btn_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::SignalButton);
    let hatch_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CockpitHatch);
    assert!(world.place_molded_surface_block(btn_eye, down, avatar, btn_mold));
    assert!(world.place_molded_surface_block(hatch_eye, down, avatar, hatch_mold));

    let btn_face = world.aimed_surface_face(btn_eye, down).expect("placed SignalButton");
    let hatch_face = world.aimed_surface_face(hatch_eye, down).expect("placed CockpitHatch");
    assert_eq!(hatch_face.medium(), BlockMedium::CockpitHatch);

    let mut relay = SignalRelay::empty();
    assert_eq!(relay.pair_at(Some(btn_face)), PairingOutcome::Armed(RadioChannel::from_code(0)));
    assert_eq!(relay.pair_at(Some(hatch_face)), PairingOutcome::Linked(RadioChannel::from_code(0)));

    // Pressing button initiates 2-phase Expanse plug-pocket motion (inward retract -> sideways slide)
    assert!(relay.press_at(btn_face, &mut world));
    assert_eq!(relay.active_hatch_count(), 1);

    let mut steps_applied = 0;
    for _ in 0..10 {
        relay.advance(0.09);
        if relay.step_world_signals(&mut world) {
            steps_applied += 1;
        }
    }
    assert_eq!(steps_applied, 8, "Expanse hatch must step smoothly through all 8 inward+sideways stages");
    assert_eq!(relay.active_hatch_count(), 0, "Completed hatch motion must retire cleanly");
}

#[test]
fn unlinked_button_beside_mcrn_dart_hatch_on_crane_auto_links_and_opens_door() {
    let mut world = BiomedCubeWorld::barren(32);
    let spot = world.constrain_to_surface(Vec3::new(3.25, 40.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.6;
    let avatar = spot + Vec3::new(0.0, 0.0, 3.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, avatar, rig_mold));
    let dart = crate::McrnDartBlueprint::new().craft();
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &dart));

    // Locate the SignalButton mounted beside the aft CockpitHatch on the crane-mounted MCRN Dart
    let mut btn_face = None;
    for y_step in 6..18 {
        for x_off in -4..=4 {
            let probe_eye = spot + Vec3::new((x_off as f32) * 0.5, (y_step as f32) * 0.5, -3.0);
            if let Some(face) = world.aimed_surface_face(probe_eye, Vec3::Z) {
                if face.medium() == BlockMedium::SignalButton {
                    btn_face = Some(face);
                    break;
                }
            }
        }
        if btn_face.is_some() {
            break;
        }
    }
    let btn_face = btn_face.expect("MCRN Dart on crane must expose aimable SignalButton");

    // Verify clicking the SIDE (-X) face of the button from the ladder auto-links & opens the closed hatch
    let side_face = btn_face.transfer(|center, normal, _, medium| {
        let block_center = center - normal * AimedFace::HALF_SPAN;
        AimedFace::new(block_center + Vec3::NEG_X * AimedFace::HALF_SPAN, Vec3::NEG_X, (Vec3::Z, Vec3::Y), medium)
    });
    let mut relay = SignalRelay::empty();
    assert!(relay.press_at(side_face, &mut world), "Pressing MCRN Dart button from side must succeed");
    assert_eq!(relay.link_count(), 1, "Clicking side face of button from ladder must auto-link to CockpitHatch");
    assert_eq!(relay.active_hatch_count(), 1, "Pressing button must start Expanse plug-pocket hatch animation");

    let mut stages = 0;
    for _ in 0..10 {
        relay.advance(0.09);
        if relay.step_world_signals(&mut world) {
            stages += 1;
        }
    }
    assert_eq!(stages, 8, "Crane-mounted MCRN Dart CockpitHatch must animate through all 8 stages");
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

    // Drain initial terrain slice dirtiness from placing the crane mast
    let mut drain = QuadCollector::empty();
    while world.drain_modified_patch(&mut drain).is_some() {}
    while world.drain_modified_slice(&mut drain).is_some() {}
    assert!(!world.pending_slices(), "Terrain slices must be clean before operating rocket hatch");

    let mut before = FingerprintSink { fingerprints: Vec::new() };
    world.present_vessels(&mut before);
    assert_eq!(before.fingerprints.len(), 1, "Crane-mounted MCRN Dart must present via RiggedVessels -> VesselSink");

    // Press the rocket's SignalButton -> Expanse hatch updates blueprint fingerprint with ZERO terrain rebuilds
    let mut btn_face = None;
    for y_step in 6..18 {
        for x_off in -4..=4 {
            let probe_eye = spot + Vec3::new((x_off as f32) * 0.5, (y_step as f32) * 0.5, -3.0);
            if let Some(face) = world.aimed_surface_face(probe_eye, Vec3::Z) {
                if face.medium() == BlockMedium::SignalButton {
                    btn_face = Some(face);
                    break;
                }
            }
        }
        if btn_face.is_some() {
            break;
        }
    }
    let mut relay = SignalRelay::empty();
    assert!(relay.press_at(btn_face.expect("SignalButton"), &mut world));
    assert!(!world.pending_slices(), "Operating crane-mounted rocket hatch must trigger ZERO terrain rebuilds");

    let mut after = FingerprintSink { fingerprints: Vec::new() };
    world.present_vessels(&mut after);
    assert_eq!(after.fingerprints.len(), 1);
    assert_ne!(
        before.fingerprints[0], after.fingerprints[0],
        "Opening rocket hatch must change CraftBlueprint hull_fingerprint for VesselStage GPU refresh"
    );
}

#[test]
fn mcrn_dart_split_bakes_ladders_into_gpu_hull_and_parked_queries_stay_consistent() {
    use crate::{CraftPose, SurfaceFrame, VehicleAxes, VesselDeck};

    let dart = crate::McrnDartBlueprint::new().craft();
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let axes = VehicleAxes::new(frame.tangent(), frame.bitangent(), frame.normal());
    let parked = CraftPose::parked(Vec3::ZERO, axes, Vec3::Z);

    let (mut cpu, mut local, mut kin) = (QuadCollector::empty(), QuadCollector::empty(), QuadCollector::empty());
    dart.emit_at(parked, &mut cpu);
    dart.emit_local_hull(&mut local);
    dart.emit_kinematic_parts(parked, &mut kin);
    assert_eq!(
        local.quads.len() + kin.quads.len(),
        cpu.quads.len(),
        "GPU VesselStage local+kinematic split must exactly equal full MCRN Dart emission"
    );

    let mut world = BiomedCubeWorld::barren(16);
    let spot = Vec3::new(2.25, 16.0, 2.25);
    let ground = world.constrain_to_surface(spot, 0.0);
    let crane_eye = ground + Vec3::new(0.0, 1.4, 0.0);
    let crane_dir = Vec3::NEG_Y;
    let crane_mold = BlockMold::cube().in_medium(BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(crane_eye, crane_dir, ground + Vec3::new(0.0, 0.0, 3.0), crane_mold));
    assert!(world.build_rig_blueprint(crane_eye, crane_dir, &dart));

    // Aiming at ground cells around the crane-mounted rocket must resolve planned_mount without cloning BrickStructure
    for step in 0..32 {
        let angle = (step as f32) * (std::f32::consts::TAU / 32.0);
        let eye = ground + Vec3::new(angle.cos() * 4.0, 1.5, angle.sin() * 4.0);
        let dir = (ground + Vec3::new(angle.cos() * 2.5, 0.0, angle.sin() * 2.5) - eye).normalize();
        let _ = world.plan_molded_block(eye, dir, eye - Vec3::Y, BlockMold::cube());
    }
}
