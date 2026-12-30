use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, MeshTarget, PlanetaryWorld, Quad, WorldEarthworks as _,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{
    Avatar as _, AvatarMotor as _, AvatarOptics as _, AvatarPresence as _, HandGesture,
    PlanetaryAvatar,
};
use crate::controls::{InputTrigger, KeyMotion, KeyboardControls};

struct VertexLedger {
    points: Vec<Vec3>,
}

impl VertexLedger {
    const fn empty() -> Self {
        Self { points: Vec::new() }
    }
}

impl MeshTarget for VertexLedger {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, _, _, _, _, _| self.points.push(v0));
    }
}

#[test]
fn test_crane_lowers_built_car_and_clicking_seat_drives_steers_and_brakes() {
    let mut world = BiomedCubeWorld::beveled(32, 1.0);
    let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
    let rig_mold = BlockMold::cube().in_medium(BlockMedium::CantileverRig);
    let eng_mold = BlockMold::cube().turn_clockwise().in_medium(BlockMedium::SteeringWheel);
    let seat_mold = BlockMold::cube().in_medium(BlockMedium::PlanedPlanks);
    let wheel_mold = BlockMold::cube().in_medium(BlockMedium::CarWheel);
    let av_pos = Vec3::new(0.25, g0, 1.75);
    let aim = Vec3::new(0.0, -0.8, -0.6).normalize();
    assert!(world.place_molded_surface_block(Vec3::new(0.25, g0 + 1.5, 1.25), aim, av_pos, rig_mold));
    assert!(world.place_molded_surface_block(Vec3::new(0.25, g0 + 1.5, 0.25), Vec3::NEG_Y, av_pos, eng_mold));
    let hoist_eye = Vec3::new(1.75, g0 + 2.75, 1.25);
    assert!(world.place_molded_surface_block(hoist_eye, Vec3::NEG_Z, av_pos, seat_mold));
    assert!(world.place_molded_surface_block(Vec3::new(2.75, g0 + 2.75, 0.75), Vec3::NEG_X, av_pos, wheel_mold));
    assert!((world.constrain_to_surface(Vec3::new(1.75, 22.0, 0.75), 0.0).y - (g0 + 3.0)).abs() < 1e-4);

    let mut crane_hand = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(0.25, g0 + 1.0, 0.25), 1.0)).with_test_engines();
    crane_hand.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::EmptyPalm));
    crane_hand.rotate_degrees(0.0, 88.0);
    assert!(HandGesture::RightTap.perform(&mut crane_hand, &mut world));
    let g_seat = world.constrain_to_surface(Vec3::new(1.75, g0 + 1.0, 0.75), 0.0).y;
    assert!(g_seat < g0 + 1.0, "Lowered car seat must rest on ground (got {g_seat})");

    let mut pilot = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(1.75, g0 + 1.0, 1.75), 1.0));
    pilot.rotate_degrees(0.0, 58.0);
    let cam_pos = |a: &PlanetaryAvatar| a.view_projection_matrix(1.0).inverse().project_point3(Vec3::ZERO);
    let stand_eye = cam_pos(&pilot);
    assert!(HandGesture::Sit.perform(&mut pilot, &mut world));
    let seated_eye = cam_pos(&pilot);
    assert!((seated_eye.x - 1.75).abs() < 0.25 && (seated_eye.z - 0.75).abs() < 0.25 && seated_eye.y < stand_eye.y);
    assert!(HandGesture::RightTap.perform(&mut pilot, &mut world));

    let mut gas = KeyMotion::idle();
    gas.register_key(KeyCode::KeyW, true);
    for _ in 0..15 {
        pilot.step_motion(1.0 / 60.0, &gas, &world);
    }
    assert!(cam_pos(&pilot).x > seated_eye.x + 0.4);
    gas.register_key(KeyCode::KeyD, true);
    for _ in 0..20 {
        pilot.step_motion(1.0 / 60.0, &gas, &world);
    }
    let driven_eye = cam_pos(&pilot);
    assert!(driven_eye.distance(seated_eye) > 1.2 && (driven_eye.z - seated_eye.z).abs() > 0.15);

    let mut brake = KeyMotion::idle();
    brake.register_key(KeyCode::KeyS, true);
    for _ in 0..30 {
        pilot.step_motion(1.0 / 60.0, &brake, &world);
    }
    let stopped_eye = cam_pos(&pilot);
    pilot.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world);
    assert!(cam_pos(&pilot).distance(stopped_eye) < 1e-4);
    assert!(HandGesture::RightTap.perform(&mut pilot, &mut world));

    pilot.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::PedalCluster, HeldRelic::EmptyPalm));
    let frame = crate::attire::LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
    let mut turns = Vec::with_capacity(5);
    for step in 0..5 {
        let mut probe = crate::black_box::PresenceProbe::at_origin();
        pilot.report_presence(&mut probe);
        let mold = probe.presence().transfer(|_, _, _, attire| attire.transfer(|_, _, m| m.on_side(1.0)));
        let mut ledger = VertexLedger::empty();
        HeldRelic::PedalCluster.figure(mold).emit_showcase(&frame, &mut ledger);
        turns.push(ledger.points);
        if step < 4 {
            assert!(pilot.dispatch_trigger(InputTrigger::Key(KeyCode::KeyR)));
        }
    }
    assert!(turns[0] != turns[1] && turns[1] != turns[2] && turns[2] != turns[3] && turns[0] != turns[2] && turns[1] != turns[3] && turns[0] == turns[4]);
}

#[test]
fn hollow_crane_walks_inside_climbs_interior_ladder_and_walks_boom_to_rocket_door() {
    use shipyard::McrnDartBlueprint;
    use world::{CardinalTurn, MoldArchetype};

    let mut world = BiomedCubeWorld::barren(24);
    let spot = world.constrain_to_surface(Vec3::new(2.25, 24.0, 2.25), 0.0);
    let eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));
    assert!(world.build_rig_blueprint(eye, Vec3::NEG_Y, &McrnDartBlueprint::new().craft()));

    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    let (_, hs, rs, _) = snaps.iter().flat_map(|s| s.columns().rigs().iter()).next().unwrap().arm();
    let hoist_y = spot.y + f32::from(hs) * 0.5;
    let door_x = spot.x + f32::from(rs) * 0.5 - 0.25;

    // 1. Spawn outside rear doorway (-X) and walk +X into the hollow crane tower toward the interior console.
    let mut pilot = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(spot.x - 1.55, spot.y + 1.0, spot.z), 1.0));
    pilot.rotate_degrees(90.0, 0.0); // face +X (toward crane arm & rocket)
    let mut walk_fwd = KeyMotion::idle();
    walk_fwd.register_key(KeyCode::KeyW, true);
    let cam_pos = |a: &PlanetaryAvatar| a.view_projection_matrix(1.0).inverse().project_point3(Vec3::ZERO);
    for _ in 0..90 {
        pilot.step_motion(1.0 / 60.0, &walk_fwd, &world);
    }
    let in_tower = cam_pos(&pilot);
    assert!(
        in_tower.x > spot.x - 0.55 && in_tower.x < spot.x + 0.30,
        "Avatar must walk through rear entrance doorway into hollow tower interior (got {in_tower:?}, spot={spot:?})"
    );

    // 2. Turn left toward +Z interior ladder and climb all the way up to hoist_y inside the tower!
    pilot.rotate_degrees(90.0, 0.0); // face +Z (toward interior +lat ladder)
    for _ in 0..320 {
        pilot.step_motion(1.0 / 60.0, &walk_fwd, &world);
        if cam_pos(&pilot).y >= hoist_y + 1.45 {
            break;
        }
    }
    let at_top = cam_pos(&pilot);
    assert!(
        at_top.y >= hoist_y + 1.20,
        "Avatar must climb interior crane ladder up to crane arm deck hoist_y={hoist_y} (got y={})",
        at_top.y
    );

    // 3. Turn right toward +X (crane arm corridor) and walk straight through the hollow crane arm to the rocket door!
    pilot.rotate_degrees(-90.0, 0.0); // face +X (down the hollow crane arm)
    for _ in 0..140 {
        pilot.step_motion(1.0 / 60.0, &walk_fwd, &world);
    }
    let at_door = cam_pos(&pilot);
    assert!(
        at_door.y >= hoist_y + 1.20 && at_door.x > door_x - 0.65,
        "Avatar must walk along hollow crane arm floor straight to rocket door at x={door_x}, hoist_y={hoist_y} (got {at_door:?})"
    );
}

#[test]
fn slewing_crane_turntable_rotates_standing_avatar_with_tower() {
    use world::{CardinalTurn, MoldArchetype};

    let mut world = BiomedCubeWorld::barren(24);
    let spot = world.constrain_to_surface(Vec3::new(2.25, 24.0, 2.25), 0.0);
    let eye = spot + Vec3::Y * 1.62;
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(eye, Vec3::NEG_Y, spot - Vec3::X * 2.0, rig_mold));

    // Stand on the rotating turntable floor inside the crane tower behind the desk (-X) facing +X.
    let start_pos = world.constrain_to_surface(Vec3::new(spot.x - 0.35, spot.y + 1.5, spot.z), 1.0);
    let mut pilot = PlanetaryAvatar::at(start_pos);
    pilot.rotate_degrees(90.0, 0.0); // face +X toward control desk
    let idle = KeyMotion::idle();
    pilot.step_motion(1.0 / 60.0, &idle, &world);

    let op_eye = Vec3::new(spot.x - 0.35, spot.y + 1.26, spot.z);
    let slew_dir = (Vec3::new(spot.x + 0.44, spot.y + 1.26, spot.z - 0.22) - op_eye).normalize();
    assert!(world.adjust_rig(op_eye, slew_dir, 1, false), "Slew (+1) must initiate +90° turntable rotation");

    let dt = 1.0 / 60.0;
    for _ in 0..80 {
        let _ = world.step_surface(dt);
        pilot.step_motion(dt, &idle, &world);
    }

    let inv_vp = pilot.view_projection_matrix(1.0).inverse();
    let end_cam = inv_vp.project_point3(Vec3::ZERO);
    let end_fwd = (inv_vp.project_point3(Vec3::new(0.0, 0.0, 0.5)) - end_cam).normalize();
    let rel_x = end_cam.x - spot.x;
    let rel_z = end_cam.z - spot.z;
    assert!(
        rel_x.abs() < 0.05 && (rel_z + 0.23).abs() < 0.05,
        "Avatar standing on turntable floor must rotate +90° around mast to (0, -0.23) camera eye, got ({rel_x:.3}, {rel_z:.3})"
    );
    assert!(
        end_fwd.z > 0.95 && end_fwd.x.abs() < 0.15,
        "Avatar view direction must rotate +90° with the crane desk from +X to +Z, got {end_fwd:?}"
    );
}
