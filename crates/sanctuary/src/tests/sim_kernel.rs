use glam::Vec3;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, BodyMotion, Brick8, BrickCell, BrickCoord,
    BrickDelta, Callsign, CardinalTurn, CraftIdentity, CraftPose, LocalSlot, MoldArchetype,
    PlanetaryWorld, RawAtom, SatchelManifest, SolarProportions, VehicleAxes, WorldEarthworks,
    WorldFact, WorldSeed, GridBodyState,
};
use crate::{
    BlackboxBus, ChronicleLog, ChronicleStore, HorizonStream, KernelBus, LoopbackPlanet, RingBus,
    SanctuaryEnvelope, SpatialFactIndex, SIM_KERNEL_DT,
};

#[test]
fn sim_kernel_advances_exact_120hz_ticks() {
    let seed = WorldSeed::new(42);
    let world = Box::new(BiomedCubeWorld::barren_seeded_beveled(32, 1.0, seed));
    let mut planet = LoopbackPlanet::ephemeral(world, Callsign::host(), SatchelManifest::empty());
    // 60 frames at 1/60s = 120 SimKernel ticks at 120 Hz.
    for _ in 0..60 {
        let _ = planet.step_surface(1.0 / 60.0);
    }
    assert_eq!(planet.ticks_elapsed(), 120);
}

#[test]
fn blackbox_bus_decorator_records_petitions_with_tick_stamps() {
    let mut bus = BlackboxBus::wrapping(RingBus::local_loopback());
    bus.advance_tick(15);
    let fact = WorldFact::Harvested {
        eye: Vec3::new(0.0, 20.0, 0.0),
        direction: -Vec3::Y,
    };
    bus.push_inbound(SanctuaryEnvelope::GuestPetition { fact: fact.clone() });
    assert_eq!(bus.recorded_count(), 1);
    let tape = bus.tape_snapshot();
    assert_eq!(tape[0].0, 15);
    assert_eq!(tape[0].1, SanctuaryEnvelope::GuestPetition { fact });
}

#[test]
fn loopback_planet_assigns_earth_origin_spawn_and_persists_lz4_wal() {
    let tmp = std::env::temp_dir().join(format!("lowcube_stage9_wal_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let journal = tmp.join("realm.wal");
    let props = SolarProportions::compressed(32, 0.25).with_seed(WorldSeed::new(99));
    {
        let mut planet = LoopbackPlanet::open(
            &journal,
            Callsign::host(),
            props,
            SatchelManifest::empty(),
        )
        .expect("LoopbackPlanet::open must succeed");
        assert!(
            planet.assigned_spawn_point().is_some(),
            "LoopbackPlanet must expose Earth OriginStone spawn point"
        );
        let ground = planet.constrain_to_surface(Vec3::new(2.25, props.earth_half() + 4.0, 2.25), 1.0);
        let placed = planet.place_molded_surface_block(
            ground + Vec3::Y * 1.5,
            -Vec3::Y,
            ground + Vec3::X * 3.0,
            BlockMold::with_medium(
                MoldArchetype::FullCube,
                CardinalTurn::from_code(0),
                BlockMedium::TitaniumHull,
            ),
        );
        assert!(placed);
        let _ = planet.step_surface(SIM_KERNEL_DT);
    }
    let raw_wal = std::fs::read(&journal).expect("LZ4 WAL file must exist");
    assert!(raw_wal.starts_with(b"LCWAL03\n"), "WAL must carry LCWAL03 LZ4 header");

    let reopened = LoopbackPlanet::open(
        &journal,
        Callsign::host(),
        props,
        SatchelManifest::empty(),
    )
    .expect("Reopening LZ4 WAL must succeed");
    assert!(reopened.assigned_spawn_point().is_some());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn host_chronicle_envelope_compresses_brick_deltas_with_lz4() {
    let mut brick = Brick8::empty();
    for idx in 0..48u16 {
        brick.write_slot(
            LocalSlot::new(idx),
            BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::TitaniumHull)),
        );
    }
    let delta = BrickDelta::from_brick(3, BrickCoord::new(0, 0, 0), &brick);
    let env = SanctuaryEnvelope::HostChronicle {
        base_seq: 12,
        facts: vec![
            WorldFact::BrickDelta { delta: delta.clone() },
            WorldFact::BrickDelta { delta: delta.clone() },
            WorldFact::BrickDelta { delta },
        ],
    };
    let mut wire = Vec::new();
    env.inscribe(&mut wire);
    assert_eq!(wire[0], 8, "repetitive HostChronicle batch must use LZ4 tag 8");
    let decoded = SanctuaryEnvelope::decode(&wire).expect("LZ4 HostChronicle must decode");
    assert_eq!(decoded, env);
}

#[test]
fn horizon_stream_delivers_brick_delta_and_grid_body_state() {
    let mut log = ChronicleLog::empty();
    let mut brick = Brick8::empty();
    brick.write_slot(LocalSlot::new(0), BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::IronOre)));
    let delta = BrickDelta::from_brick(0, BrickCoord::new(0, 0, 0), &brick);
    let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
    let state = GridBodyState::new(
        CraftIdentity::new(5),
        BodyMotion::stationary(CraftPose::parked(Vec3::new(0.0, 17.0, 0.0), axes, Vec3::Z)),
        None,
        vec![delta.clone()],
    );
    log.record(WorldFact::BrickDelta { delta });
    log.record(WorldFact::GridBodyState { state });

    let mut index = SpatialFactIndex::empty();
    let props = SolarProportions::compressed(32, 0.25);
    index.sync_with(&log, props.earth_half());

    let mut stream = HorizonStream::empty();
    stream.gather_horizon(Vec3::new(0.0, 17.0, 0.0), &[], &index, props, 0.0);
    let (seq, batch) = stream
        .batch_from(0, &log)
        .expect("HorizonStream must deliver BrickDelta and GridBodyState");
    assert_eq!(seq, 0);
    assert_eq!(batch.len(), 2);
}
