use glam::Vec3;
use crate::{
    AnchorOffset, ArrivalSites, BerthArrivalSites, BiomedCubeWorld, BlockMedium, BlockMold,
    BodyMotion, Brick8, BrickCell, BrickCoord, BrickDelta, ByteCodec, CardinalTurn, CosmicFrame,
    CraftIdentity, CraftPose, CrewBerthAnchor, GridBodyState, LocalSlot, Lz4Codec, MachineKind,
    ModuleSpec, MoldArchetype, PlanetaryWorld, PrioritizedArrivalSites, RawAtom, VehicleAxes,
    WorldEarthworks, WorldFact,
};

#[test]
fn lz4_codec_roundtrips_repetitive_and_varied_payloads() {
    let codec = Lz4Codec::new();
    let mut repetitive = Vec::new();
    for _ in 0..64 {
        repetitive.extend_from_slice(b"LOWCUBE_BRICK8_TITANIUM_HULL_001");
    }
    let mut packed = Vec::new();
    codec.compress(&repetitive, &mut packed);
    assert!(packed.len() < repetitive.len() / 4, "LZ4 must shrink repetitive payloads");
    let mut restored = Vec::new();
    assert!(codec.decompress(&packed, &mut restored).is_some());
    assert_eq!(restored, repetitive);
}

#[test]
fn lz4_codec_rejects_truncated_and_oversized_streams() {
    let codec = Lz4Codec::new();
    let mut out = Vec::new();
    assert!(codec.decompress(&[1, 2], &mut out).is_none());
    let oversized = (512 * 1024u32).to_le_bytes();
    assert!(codec.decompress(&oversized, &mut out).is_none());
}

#[test]
fn brick_delta_roundtrips_atoms_anchors_and_proxies() {
    let mut src = Brick8::empty();
    for idx in 0..32u16 {
        src.write_slot(LocalSlot::new(idx), BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::TitaniumHull)));
    }
    src.write_slot(
        LocalSlot::new(32),
        BrickCell::ModuleAnchor(ModuleSpec::machine(MachineKind::CrewBerth, CardinalTurn::from_code(1))),
    );
    src.write_slot(LocalSlot::new(33), BrickCell::ModuleProxy(AnchorOffset::new(1, 2, 0)));

    let delta = BrickDelta::from_brick(9, BrickCoord::new(-1, 2, 0), &src);
    let mut wire = Vec::new();
    WorldFact::BrickDelta { delta: delta.clone() }.inscribe(&mut wire);
    let (decoded, used) = WorldFact::decode(&wire).expect("BrickDelta WorldFact must decode");
    assert_eq!(used, wire.len());
    assert_eq!(decoded, WorldFact::BrickDelta { delta: delta.clone() });

    let mut dst = Brick8::empty();
    assert!(delta.apply_to(&mut dst));
    assert_eq!(dst.occupied_count(), src.occupied_count());
    assert_eq!(dst.cell_at(LocalSlot::new(32)), src.cell_at(LocalSlot::new(32)));
    assert_eq!(dst.cell_at(LocalSlot::new(33)), src.cell_at(LocalSlot::new(33)));
}

#[test]
fn grid_body_state_roundtrips_with_docked_parent_and_bricks() {
    let mut brick = Brick8::empty();
    brick.write_slot(LocalSlot::new(0), BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::CopperOre)));
    let delta = BrickDelta::from_brick(4, BrickCoord::new(0, 0, 0), &brick);
    let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
    let motion = BodyMotion::new(
        CraftPose::parked(Vec3::new(3.0, 24.0, -5.0), axes, Vec3::Z),
        Vec3::new(1.5, 0.0, -2.0),
        Vec3::new(0.0, 0.25, 0.0),
        Vec3::new(0.0, 9.81, 0.0),
    );
    let state = GridBodyState::new(
        CraftIdentity::new(77),
        motion,
        Some(CraftIdentity::new(12)),
        vec![delta],
    );
    let fact = WorldFact::GridBodyState { state };
    let mut wire = Vec::new();
    fact.inscribe(&mut wire);
    let (decoded, used) = WorldFact::decode(&wire).expect("GridBodyState must decode");
    assert_eq!(used, wire.len());
    assert_eq!(decoded, fact);
}

#[test]
fn berth_arrival_sites_prefers_intact_crew_berth_and_falls_back_to_earth_origin() {
    let mut world = BiomedCubeWorld::barren_beveled(32, 1.0);
    let mut earth_sites = Vec::new();
    PrioritizedArrivalSites::sanctuary().collect_sites(&world, &mut earth_sites);
    assert!(!earth_sites.is_empty(), "Earth must expose OriginStone arrival site");

    let mut unbound = Vec::new();
    BerthArrivalSites::for_anchor(CrewBerthAnchor::unbound()).collect_sites(&world, &mut unbound);
    assert_eq!(unbound, earth_sites);

    let ground = world.constrain_to_surface(Vec3::new(2.25, 12.0, 2.25), 1.0);
    let placed = world.place_molded_surface_block(
        ground + Vec3::Y * 1.5,
        -Vec3::Y,
        ground + Vec3::X * 3.0,
        BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::from_code(0), BlockMedium::CrewBerth),
    );
    assert!(placed, "CrewBerth block should place onto Earth surface");
    let bound = CrewBerthAnchor::bind_near(&world, ground, 6.0);
    assert!(bound.bound(), "bind_near must locate placed CrewBerth");

    let mut berth_sites = Vec::new();
    BerthArrivalSites::for_anchor(bound).collect_sites(&world, &mut berth_sites);
    assert_eq!(berth_sites.len(), 1);
    assert_ne!(berth_sites[0].0, earth_sites[0].0, "bound CrewBerth must override Earth origin on respawn");

    let missing = CrewBerthAnchor::bound_at(CosmicFrame::earth(), Vec3::new(-12.0, 16.0, -12.0));
    let mut fallback = Vec::new();
    BerthArrivalSites::for_anchor(missing).collect_sites(&world, &mut fallback);
    assert_eq!(fallback, earth_sites, "destroyed/missing CrewBerth must fall back to Earth origin");
}
