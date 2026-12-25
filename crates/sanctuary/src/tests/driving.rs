use glam::{Quat, Vec3};
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CompanionPortal, CompanionPresence, CraftBlueprint,
    CraftPose, DrivenCraft, MeshTarget, PilotCraft, PlanetaryWorld, PresenceAttire,
    PresenceKinematics, Quad, SurfaceFrame, VehiclePart, VesselDeck, WorldEarthworks,
};
use crate::{HostedPlanet, JoinTarget, RemotePlanet, SanctuaryHost};

struct QuadTally(usize);
impl MeshTarget for QuadTally {
    fn push_quad(&mut self, _quad: Quad) {
        self.0 += 1;
    }
}

#[test]
fn test_large_blueprint_roundtrip_and_80_byte_pose_wire_budget() {
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut parts = Vec::with_capacity(96);
    parts.push(VehiclePart::new(
        (0, 0),
        0.0,
        BlockMold::cube().in_medium(BlockMedium::PlanedPlanks).atom_for(Vec3::NEG_Z, &frame),
    ));
    for idx in 1..96i32 {
        parts.push(VehiclePart::new(
            (idx % 12, idx / 12),
            0.0,
            BlockMold::cube().in_medium(BlockMedium::PlanedPlanks).atom_for(Vec3::NEG_Z, &frame),
        ));
    }
    let bp = CraftBlueprint::commission(Vec3::new(1.25, 16.0, 1.25), parts);
    let mut buf = Vec::new();
    bp.inscribe(&mut buf);
    let (decoded, used) = CraftBlueprint::decode(&buf).expect("decode 96-part blueprint");
    assert_eq!(used, buf.len());
    assert_eq!(decoded, bp, "Blueprints exceeding 64 blocks must serialize without truncation");

    let pose = CraftPose::new(
        Vec3::new(4.0, 16.0, 2.0),
        glam::Quat::IDENTITY,
        Vec3::X,
        (3.2, -0.5),
    );
    let driven = DrivenCraft::new(2, bp.identity(), pose);
    let mut pose_buf = Vec::new();
    driven.inscribe(&mut pose_buf);
    assert_eq!(pose_buf.len(), DrivenCraft::WIRE_BYTES, "Live DrivenCraft pulse wire size must be O(1) 60 bytes");
}

#[test]
fn test_multiplayer_vehicle_ownership_lock_passenger_seat_and_smooth_glide() {
    let host = SanctuaryHost::bind(
        "127.0.0.1:0",
        Box::new(BiomedCubeWorld::barren(32)),
        32,
    )
    .expect("bind host");
    let addr = host.local_addr().expect("host addr");
    let mut host_world = HostedPlanet::new(host);
    let mut guest_a = RemotePlanet::new(
        Box::new(BiomedCubeWorld::barren(32)),
        crate::RemoteLink::bind(JoinTarget::Direct(addr)).expect("bind guest a"),
        std::collections::VecDeque::new(),
    );
    let mut guest_b = RemotePlanet::new(
        Box::new(BiomedCubeWorld::barren(32)),
        crate::RemoteLink::bind(JoinTarget::Direct(addr)).expect("bind guest b"),
        std::collections::VecDeque::new(),
    );
    for _ in 0..8 {
        let _ = guest_a.step_surface(0.03);
        let _ = guest_b.step_surface(0.03);
        let _ = host_world.step_surface(0.03);
    }
    assert!(guest_a.connected() && guest_b.connected());

    let g0 = host_world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
    let av_pos = Vec3::new(0.25, g0, 1.75);
    let crane_dir = Vec3::new(0.0, -0.8, -0.6).normalize();
    let seat_mold = BlockMold::cube().in_medium(BlockMedium::PlanedPlanks);
    let wheel_mold = BlockMold::cube().next_form().in_medium(BlockMedium::CarWheel);

    assert!(host_world.place_molded_surface_block(
        Vec3::new(0.25, g0 + 1.5, 1.25),
        crane_dir,
        av_pos,
        BlockMold::cube().in_medium(BlockMedium::CantileverRig),
    ));
    assert!(host_world.place_molded_surface_block(
        Vec3::new(0.25, g0 + 1.5, 1.25),
        crane_dir,
        av_pos,
        BlockMold::cube().in_medium(BlockMedium::PedalCluster),
    ));
    assert!(host_world.adjust_rig(Vec3::new(0.25, g0 + 1.5, 1.25), crane_dir, -1, false));
    for (eye, dir, mold) in [
        (Vec3::new(1.75, g0 + 2.40, 0.25), Vec3::NEG_Y, BlockMold::cube().turn_clockwise().in_medium(BlockMedium::SteeringWheel)),
        (Vec3::new(1.75, g0 + 1.25, 0.75), Vec3::NEG_Z, wheel_mold),
        (Vec3::new(1.75, g0 + 1.75, 1.25), Vec3::NEG_Z, seat_mold),
        (Vec3::new(2.75, g0 + 1.75, 0.75), Vec3::NEG_X, wheel_mold),
        (Vec3::new(2.75, g0 + 1.75, 0.75), Vec3::NEG_X, wheel_mold.next_form()),
        (Vec3::new(1.75, g0 + 2.35, 0.75), Vec3::NEG_Y, seat_mold),
    ] {
        assert!(host_world.place_molded_surface_block(eye, dir, av_pos, mold));
    }
    for _ in 0..8 {
        let _ = host_world.step_surface(0.03);
        let _ = guest_a.step_surface(0.03);
        let _ = guest_b.step_surface(0.03);
    }

    let seat_pos = Vec3::new(1.75, g0 + 2.2, 1.25);
    let steer_dir = (Vec3::new(1.75, g0 + 1.75, 0.25) - seat_pos).normalize();
    let pres = CompanionPresence::new(
        0,
        PresenceKinematics::new(seat_pos, Quat::IDENTITY, Quat::IDENTITY, (0.6, 0.0)),
        (0.0, 0.0, 0.0, 0.0),
        PresenceAttire::astronaut(),
    );
    guest_a.sync_presence(pres);
    guest_b.sync_presence(pres);

    // Simultaneous helm click by Guest A and Guest B within the same network window:
    let mut assembly_a = guest_a.board_vehicle(seat_pos, steer_dir, true).expect("guest A boards");
    let assembly_b = guest_b.board_vehicle(seat_pos, steer_dir, true).expect("guest B optimistic board");
    assert_eq!(assembly_a.identity(), assembly_b.identity(), "Deterministic CraftIdentity must match");
    let craft_id = assembly_a.identity();

    for _ in 0..8 {
        let _ = guest_a.step_surface(0.03);
        let _ = guest_b.step_surface(0.03);
        let _ = host_world.step_surface(0.03);
    }
    let a_revoked = guest_a.helm_revoked(craft_id);
    let b_revoked = guest_b.helm_revoked(craft_id);
    assert_ne!(a_revoked, b_revoked, "Exactly one simultaneous driver must keep the helm while the loser is revoked");

    if a_revoked {
        std::mem::swap(&mut guest_a, &mut guest_b);
        assembly_a = assembly_b;
    }

    let mut samples_x = Vec::new();
    for tick in 0..36 {
        let dt = 1.0 / 120.0;
        let next = assembly_a.origin() + Vec3::X * (14.0 * dt);
        let ground = guest_a.constrain_to_surface(next + Vec3::Y * 4.0, 0.0);
        assembly_a.relocate(ground, Vec3::Y);
        guest_a.sync_presence(CompanionPresence::new(
            0,
            PresenceKinematics::new(ground + Vec3::Y * 1.12, Quat::IDENTITY, Quat::IDENTITY, (0.6, 0.0)),
            (0.0, 0.0, 0.0, 0.0),
            PresenceAttire::astronaut(),
        ));
        guest_a.sync_pilot_craft(PilotCraft::Driving(DrivenCraft::new(
            0,
            craft_id,
            assembly_a.pose().with_motion((tick as f32) * 0.4, 0.25),
        )));
        let _ = guest_a.step_surface(dt);
        let _ = host_world.step_surface(dt);
        let _ = guest_b.step_surface(dt);
        host_world.blend_companions(0.5 * dt);

        if tick == 18 {
            let mut quads = QuadTally(0);
            host_world.emit_active_crafts(&mut quads);
            assert!(quads.0 > 10, "BlueprintCatalog must render 80-byte DrivenCraft poses");
            let mut active = Vec::new();
            host_world.active_crafts(&mut active);
            let live_origin = active[0].pose().origin();
            let surf_y = host_world.constrain_to_surface(Vec3::new(live_origin.x, g0 + 5.0, live_origin.z + 3.0), 0.0).y;
            let roof_probe = Vec3::new(live_origin.x, g0 + 5.0, live_origin.z);
            assert!(
                host_world.constrain_to_surface(roof_probe, 0.0).y > surf_y + 0.4,
                "Moving vehicle must physically support colliding/standing avatars"
            );
            let pass_aim_eye = Vec3::new(live_origin.x, live_origin.y + 1.8, live_origin.z - 0.5);
            assert!(
                host_world.board_passenger_seat(pass_aim_eye, Vec3::NEG_Y).is_some(),
                "Second CabinSeat on moving vehicle must be boardable by passengers"
            );
        }
        let mut active = Vec::new();
        host_world.active_crafts(&mut active);
        if tick >= 6 && !active.is_empty() {
            samples_x.push(active[0].pose().origin().x);
        }
    }
    let smooth_steps = samples_x.windows(2).filter(|w| (w[1] - w[0]).abs() > 1e-4 && (w[1] - w[0]).abs() < 0.25).count();
    assert!(smooth_steps >= 15);

    let final_pos = assembly_a.origin();
    let probe_above = final_pos + Vec3::Y * 4.0;
    assert!(guest_a.park_vehicle(assembly_a));
    guest_a.sync_pilot_craft(PilotCraft::Pedestrian);
    for _ in 0..8 {
        let _ = guest_a.step_surface(0.03);
        let _ = host_world.step_surface(0.03);
        let _ = guest_b.step_surface(0.03);
    }
    assert!(host_world.constrain_to_surface(probe_above, 0.0).y > final_pos.y + 0.5);
    assert!(guest_b.constrain_to_surface(probe_above, 0.0).y > final_pos.y + 0.5);
}

#[test]
fn wal_replay_settles_crane_slew_without_ghost_animation_or_dropped_clicks() {
    let wal_path = std::env::temp_dir().join(format!("low_cube_crane_slew_wal_{}.wal", std::process::id()));
    let _ = std::fs::remove_file(&wal_path);

    let mut live_world = BiomedCubeWorld::barren(16);
    let spot = live_world.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 0.0);
    let eye = spot + Vec3::Y * 1.62;
    let op_eye = Vec3::new(0.25, spot.y + 1.12, -1.65);
    let slew_dir = (Vec3::new(0.25 + 0.20, spot.y + 1.12, 0.25 - 0.855) - op_eye).normalize();
    {
        use crate::ChronicleStore as _;
        let mut disk = crate::DiskVaultChronicle::replay_and_open(
            &wal_path,
            crate::ChronicleLog::empty(),
            &mut live_world,
        )
        .expect("open fresh crane WAL");
        let rig_mold = BlockMold::cube().in_medium(BlockMedium::CantileverRig);
        let hull_mold = BlockMold::cube().in_medium(BlockMedium::TitaniumHull);
        let av = spot - Vec3::X * 2.0;
        disk.record(world::WorldFact::MoldPlaced { eye, direction: Vec3::NEG_Y, avatar_pos: av, mold: rig_mold });
        disk.record(world::WorldFact::MoldPlaced { eye, direction: Vec3::NEG_Y, avatar_pos: av, mold: hull_mold });
        disk.record(world::WorldFact::RigAdjusted { eye: op_eye, direction: slew_dir, delta_steps: 1, rotate_quarter: false });
        disk.record(world::WorldFact::RigAdjusted { eye: op_eye, direction: slew_dir, delta_steps: 1, rotate_quarter: false });
    }

    let mut reloaded = BiomedCubeWorld::barren(16);
    let _reopened = crate::DiskVaultChronicle::replay_and_open(
        &wal_path,
        crate::ChronicleLog::empty(),
        &mut reloaded,
    )
    .expect("replay crane WAL");
    let _ = std::fs::remove_file(&wal_path);

    let mut snaps = Vec::new();
    reloaded.collect_sector_snapshots(&mut snaps);
    let rig = snaps
        .iter()
        .flat_map(|s| s.columns().rigs().iter())
        .next()
        .expect("Replayed crane must exist");
    assert_eq!(rig.arm().3, 2, "Both 90-degree slews must replay without lock-out");
    assert_eq!((rig.craft_cells()[0].0, rig.craft_cells()[0].1), (-3, 0));
    assert!(
        !reloaded.step_surface(0.1),
        "Replayed crane must rest immediately after world load without re-playing slew animation"
    );
}
