use glam::Vec3;
use shipyard::McrnDartBlueprint;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraftBlueprint, CraftIdentity,
    CraftPose, MoldArchetype, PlanetaryWorld, VesselDeck,
    VesselSink, WorldEarthworks, WorldFact,
};
use crate::{
    ChronicleLog, ChronicleStore, CompactedChronicle, DiskVaultChronicle, FactTape, Lz4VaultTape,
};

fn build_crane_with_dart(world: &mut dyn PlanetaryWorld) -> (Vec3, CraftBlueprint) {
    let spot = world.constrain_to_surface(Vec3::new(1.25, 10.0, 1.25), 1.0);
    let rig_eye = spot + Vec3::Y * 1.62;
    let rig_mold =
        BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(rig_eye, Vec3::NEG_Y, spot + Vec3::X * 2.0, rig_mold));
    let dart = McrnDartBlueprint::new().craft();
    assert!(world.build_rig_blueprint(rig_eye, Vec3::NEG_Y, &dart));
    (rig_eye, dart)
}

fn rig_craft_parts(world: &dyn PlanetaryWorld) -> usize {
    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    snaps
        .iter()
        .flat_map(|s| s.columns().rigs().iter())
        .map(|r| r.craft_cells().len())
        .sum()
}

#[test]
fn orphaned_helm_claim_in_wal_preserves_crane_craft_on_reboot() {
    let wal_path = std::env::temp_dir()
        .join(format!("lc_orphaned_claim_{}.wal", std::process::id()));
    let _ = std::fs::remove_file(&wal_path);

    let mut source = BiomedCubeWorld::barren(16);
    let (rig_eye, dart) = build_crane_with_dart(&mut source);
    let expected_parts = rig_craft_parts(&source);
    assert!(expected_parts >= 340, "Mounted MCRN Dart must populate crane cells, got {expected_parts}");
    let mut snaps = Vec::new();
    source.collect_sector_snapshots(&mut snaps);

    let mut raw_facts: Vec<WorldFact> = snaps
        .into_iter()
        .map(|snapshot| WorldFact::SectorSnapshot { snapshot })
        .collect();
    let cid = CraftIdentity::new(0xBEEF_1234);
    raw_facts.push(WorldFact::CraftCommissioned {
        blueprint: CraftBlueprint::new(cid, dart.parts().to_vec()),
    });
    raw_facts.push(WorldFact::HelmClaimed {
        craft: cid,
        pilot_slot: 1,
        eye: rig_eye + Vec3::Y * 2.0,
        direction: Vec3::NEG_Y,
    });
    FactTape::new(Lz4VaultTape::new(wal_path.clone()))
        .rewrite_facts(&raw_facts)
        .expect("write legacy wal");

    let mut rebooted_world = BiomedCubeWorld::barren(16);
    let _ = DiskVaultChronicle::replay_and_open(
        &wal_path,
        CompactedChronicle::wrapping(ChronicleLog::empty()),
        &mut rebooted_world,
    )
    .expect("replay legacy wal");

    assert_eq!(
        rig_craft_parts(&rebooted_world),
        expected_parts,
        "Orphaned HelmClaimed without HelmReleased must never detach the crane craft on reboot"
    );
    let _ = std::fs::remove_file(&wal_path);
}

#[test]
fn uncommitted_helm_claim_is_not_persisted_across_crash() {
    let wal_path = std::env::temp_dir()
        .join(format!("lc_uncommitted_claim_{}.wal", std::process::id()));
    let _ = std::fs::remove_file(&wal_path);

    let mut source = BiomedCubeWorld::barren(16);
    let (rig_eye, _dart) = build_crane_with_dart(&mut source);
    let expected_parts = rig_craft_parts(&source);
    assert!(expected_parts >= 340, "Mounted MCRN Dart must populate crane cells, got {expected_parts}");
    let mut snaps = Vec::new();
    source.collect_sector_snapshots(&mut snaps);

    {
        let mut live_world = BiomedCubeWorld::barren(16);
        let mut vault = DiskVaultChronicle::replay_and_open(
            &wal_path,
            CompactedChronicle::wrapping(ChronicleLog::empty()),
            &mut live_world,
        )
        .expect("open wal");
        for snapshot in snaps {
            vault.record(WorldFact::SectorSnapshot { snapshot });
        }
        let before = vault.total();
        vault.record(WorldFact::HelmClaimed {
            craft: CraftIdentity::new(0xCAFE_5678),
            pilot_slot: 1,
            eye: rig_eye + Vec3::Y * 2.0,
            direction: Vec3::NEG_Y,
        });
        assert_eq!(vault.total(), before + 1, "Live chronicle must still broadcast HelmClaimed to peers");
    }

    let mut rebooted_world = BiomedCubeWorld::barren(16);
    let _ = DiskVaultChronicle::replay_and_open(
        &wal_path,
        CompactedChronicle::wrapping(ChronicleLog::empty()),
        &mut rebooted_world,
    )
    .expect("replay after crash");

    assert_eq!(
        rig_craft_parts(&rebooted_world),
        expected_parts,
        "Crash before HelmReleased must leave craft intact on crane"
    );
    let _ = std::fs::remove_file(&wal_path);
}

#[test]
fn committed_crane_takeoff_and_park_survives_reboot_without_duplication() {
    let wal_path = std::env::temp_dir()
        .join(format!("lc_committed_park_{}.wal", std::process::id()));
    let _ = std::fs::remove_file(&wal_path);

    let mut source = BiomedCubeWorld::barren(16);
    let _ = build_crane_with_dart(&mut source);
    let mut snaps = Vec::new();
    source.collect_sector_snapshots(&mut snaps);
    let (board_eye, board_dir) = snaps
        .iter()
        .flat_map(|s| {
            let sec = s.sector();
            s.columns().rigs().iter().filter_map(move |rig| {
                let &(su, sv, sfq, _) = rig.craft_cells().iter().find(|(_, _, _, st)| {
                    BlockMedium::from_code(st[2]) == BlockMedium::FlightConsole
                })?;
                let (mu, mv) = world::SectorSnapshot::unpack_uv(rig.local_uv(), sec.0, sec.1);
                let target = Vec3::new(
                    (mu + i32::from(su)) as f32 * 0.5 + 0.25,
                    8.0 + (rig.arm().0 as f32 + sfq as f32) * 0.25 + 0.25,
                    (mv + i32::from(sv)) as f32 * 0.5 + 0.25,
                );
                let eye = target + Vec3::new(0.0, 0.2, -1.0);
                Some((eye, (target - eye).normalize()))
            })
        })
        .next()
        .expect("Expected WallConsole on mounted MCRN Dart");

    let assembly = source
        .board_vehicle(board_eye, board_dir, true)
        .expect("board MCRN Dart from crane");
    let cid = assembly.identity();
    let bp = assembly.blueprint().clone();
    let pad = source.constrain_to_surface(Vec3::new(-3.25, 10.0, -3.25), 0.0);
    let parked_pose = CraftPose::parked(pad + Vec3::Y * 0.5, glam::Quat::IDENTITY, Vec3::Z);

    {
        let mut live_world = BiomedCubeWorld::barren(16);
        let mut vault = DiskVaultChronicle::replay_and_open(
            &wal_path,
            CompactedChronicle::wrapping(ChronicleLog::empty()),
            &mut live_world,
        )
        .expect("open wal");
        for snapshot in snaps {
            vault.record(WorldFact::SectorSnapshot { snapshot });
        }
        vault.record(WorldFact::CraftCommissioned { blueprint: bp });
        vault.record(WorldFact::HelmClaimed {
            craft: cid,
            pilot_slot: 1,
            eye: board_eye,
            direction: board_dir,
        });
        vault.record(WorldFact::HelmReleased { craft: cid, pose: parked_pose });
    }

    let mut rebooted_world = BiomedCubeWorld::barren(16);
    let _ = DiskVaultChronicle::replay_and_open(
        &wal_path,
        CompactedChronicle::wrapping(ChronicleLog::empty()),
        &mut rebooted_world,
    )
    .expect("replay after committed park");

    assert_eq!(
        rig_craft_parts(&rebooted_world),
        0,
        "Crane must be empty after reboot once craft departed and parked elsewhere"
    );
    struct ParkedProbe {
        poses: Vec<(CraftIdentity, Vec3)>,
    }
    impl VesselSink for ParkedProbe {
        fn receive_vessel(&mut self, blueprint: &CraftBlueprint, pose: CraftPose) {
            self.poses.push((blueprint.identity(), pose.origin()));
        }
    }
    let mut probe = ParkedProbe { poses: Vec::new() };
    rebooted_world.present_vessels(&mut probe);
    assert_eq!(
        probe.poses.len(),
        1,
        "Craft parked via HelmReleased must be reconstructed into world fleet on cold reboot"
    );
    assert_eq!(probe.poses[0].0, cid, "Reconstructed parked craft must keep its CraftIdentity");
    assert!(
        (probe.poses[0].1.x - parked_pose.origin().x).abs() < 0.75
            && (probe.poses[0].1.z - parked_pose.origin().z).abs() < 0.75,
        "Reconstructed parked craft must stand at its committed landing pad, got {:?}",
        probe.poses[0].1
    );
    let _ = std::fs::remove_file(&wal_path);
}

#[test]
fn test_moving_orbital_craft_persists_velocity_and_acceleration_across_wal_reboot() {
    let wal_path = std::env::temp_dir().join("sanctuary_orbital_motion_wal_test.wal");
    let _ = std::fs::remove_file(&wal_path);
    let bp = shipyard::McrnDartBlueprint::new().craft();
    let cid = bp.identity();
    let pose = CraftPose::parked(
        Vec3::new(0.0, 220.0, 0.0),
        glam::Quat::IDENTITY,
        Vec3::Z,
    );
    let lin_vel = Vec3::new(14.5, -3.2, 8.0);
    let ang_vel = Vec3::new(0.0, 0.25, 0.0);
    let accel = Vec3::new(0.0, 19.62, 0.0);

    {
        let earth = BiomedCubeWorld::barren(16);
        let eph = world::SolarEphemeris::with_frame(
            world::SolarProportions::true_scale(16),
            0.0,
            world::CosmicFrame::DeepSpace([4, 0, 0]),
        );
        let mut live = world::OrbitalFleetWorld::wrapping(world::HeliosphereWorld::assembled(earth, eph, true));
        let mut vault = DiskVaultChronicle::replay_and_open(
            &wal_path,
            CompactedChronicle::wrapping(ChronicleLog::empty()),
            &mut live,
        )
        .expect("open orbital wal");
        struct VaultJournal<'a>(&'a mut dyn ChronicleStore);
        impl crate::chronicled_planet::FactJournal for VaultJournal<'_> {
            fn inscribe_fact(&mut self, fact: WorldFact) {
                self.0.record(fact);
            }
        }
        let mut journal = VaultJournal(&mut vault);
        let mut chronicled = crate::chronicled_planet::ChronicledPlanet::new(&mut live, &mut journal);
        assert!(chronicled.park_moving_vehicle(
            world::VehicleAssembly::from_blueprint(bp.clone(), pose),
            lin_vel,
            ang_vel,
            accel,
        ));
    }

    let earth = BiomedCubeWorld::barren(16);
    let eph = world::SolarEphemeris::with_frame(
        world::SolarProportions::true_scale(16),
        0.0,
        world::CosmicFrame::DeepSpace([4, 0, 0]),
    );
    let mut rebooted = world::OrbitalFleetWorld::wrapping(world::HeliosphereWorld::assembled(earth, eph, true));
    let _ = DiskVaultChronicle::replay_and_open(
        &wal_path,
        CompactedChronicle::wrapping(ChronicleLog::empty()),
        &mut rebooted,
    )
    .expect("replay orbital wal");
    let body = rebooted.fleet().find(cid).expect("Moving orbital craft must survive WAL reboot");
    assert!((body.motion().linear_vel() - lin_vel).length() < 1e-3);
    assert!((body.motion().angular_vel() - ang_vel).length() < 1e-4);
    assert!((body.motion().proper_accel() - accel).length() < 1e-3);
    let _ = std::fs::remove_file(&wal_path);
}
