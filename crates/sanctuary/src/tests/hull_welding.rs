use glam::{Quat, Vec3};
use world::{
    BlockMedium, BlockMold, CelestialSystem, CompanionPortal, CompanionPresence, HullIntegrity,
    PlanetaryWorld, PresenceAttire, PresenceKinematics, RelicCatalog, SatchelManifest,
    SolarProportions, WorldEarthworks,
};
use crate::{
    ChronicleLog, CompactedChronicle, HandshakeIdentity, JoinTarget, MemorySurvivors, RemoteLink,
    RemotePlanet, SanctuaryHost,
};
use super::pump_pair;

fn dial_guest(host: &mut SanctuaryHost, addr: std::net::SocketAddr, prop: SolarProportions, secret: u8) -> RemotePlanet {
    let mut link = RemoteLink::bind_with_identity(
        JoinTarget::Direct(addr),
        HandshakeIdentity::from_secret_bytes([secret; 32]),
    )
    .expect("bind guest");
    for _ in 0..8 {
        let _ = host.tick(0.02);
        if link.step_cosmos_handshake(0.02).is_some() {
            break;
        }
    }
    assert!(link.connected());
    RemotePlanet::from_cosmos_link(link, prop, 0.5)
}

#[test]
fn p2p_frame_placement_dismantle_weld_and_damage_replicate_without_duping() {
    let prop = SolarProportions::compressed(16, 0.002);
    let starter = SatchelManifest::parse_server_kit("alloy_hull:2", "weld-test");
    let world = CelestialSystem::barren_heliosphere(prop, 0.5);
    let chronicle = Box::new(CompactedChronicle::wrapping(ChronicleLog::empty()));
    let survivors = Box::new(MemorySurvivors::with_starter(starter));
    let mut host = SanctuaryHost::bind_cosmos_with_stores("127.0.0.1:0", world, prop, chronicle, survivors)
        .expect("bind host");
    let addr = host.local_addr().expect("addr");

    let mut alice = dial_guest(&mut host, addr, prop, 11);
    let mut bob = dial_guest(&mut host, addr, prop, 22);
    pump_pair(&mut host, &mut alice, &mut bob, 6);

    let stand = alice.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 0.0);
    let presence = |pos: Vec3| {
        CompanionPresence::new(
            0,
            PresenceKinematics::new(pos, Quat::IDENTITY, Quat::IDENTITY, (0.0, 0.0)),
            (0.0, 0.0, 0.0, 0.0),
            PresenceAttire::astronaut(),
        )
    };
    alice.sync_presence(presence(stand));
    bob.sync_presence(presence(stand + Vec3::X * 1.5));
    pump_pair(&mut host, &mut alice, &mut bob, 4);

    let eye = stand + Vec3::new(1.0, 1.55, 0.0);
    let dir = Vec3::NEG_Y;
    let frame = BlockMold::cube().in_medium(BlockMedium::AlloyHull).as_frame();

    // Placing an open Frame replicates HullIntegrity::Frame across P2P and consumes zero blocks.
    assert!(alice.place_molded_surface_block(eye, dir, stand, frame));
    pump_pair(&mut host, &mut alice, &mut bob, 6);
    assert_eq!(bob.aimed_surface_medium(eye, dir), Some(BlockMedium::AlloyHull));
    assert_eq!(bob.aimed_surface_integrity(eye, dir), Some(HullIntegrity::Frame));

    // Dismantling the unwelded Frame clears it cleanly on both peers without crediting free blocks.
    assert!(alice.harvest_surface(eye, dir).is_some());
    pump_pair(&mut host, &mut alice, &mut bob, 6);
    assert_ne!(bob.aimed_surface_medium(eye, dir), Some(BlockMedium::AlloyHull));

    // Re-place Frame, weld -> replicates Intact, then damage -> replicates Damaged -> Frame.
    assert!(alice.place_molded_surface_block(eye, dir, stand, frame));
    pump_pair(&mut host, &mut alice, &mut bob, 6);
    assert_eq!(alice.weld_frame(eye, dir), Some(BlockMedium::AlloyHull));
    pump_pair(&mut host, &mut alice, &mut bob, 6);
    assert_eq!(bob.aimed_surface_integrity(eye, dir), Some(HullIntegrity::Intact));
    assert_eq!(alice.damage_hull(eye, dir), Some(HullIntegrity::Damaged));
    pump_pair(&mut host, &mut alice, &mut bob, 6);
    assert_eq!(bob.aimed_surface_integrity(eye, dir), Some(HullIntegrity::Damaged));

    assert_eq!(alice.damage_hull(eye, dir), Some(HullIntegrity::Frame));
    pump_pair(&mut host, &mut alice, &mut bob, 6);
    assert_eq!(bob.aimed_surface_integrity(eye, dir), Some(HullIntegrity::Frame));

    // Reconnect Alice to inspect authoritative server survivor manifest: 2 -> 1 AlloyHull (0 duping on Frame dismantle).
    drop(alice);
    let alice_rejoined = dial_guest(&mut host, addr, prop, 11);
    let manifest = alice_rejoined.assigned_survivor().expect("survivor").manifest();
    assert_eq!(
        manifest.count_of(RelicCatalog::from_medium(BlockMedium::AlloyHull)),
        1,
        "Placing & dismantling unwelded Frame must credit 0; welding once must deduct exactly 1 AlloyHull"
    );
}
