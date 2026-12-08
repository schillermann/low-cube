use std::io::ErrorKind;
use glam::Vec3;
use world::{
    Callsign, PlanetaryWorld, SatchelManifest, SolarProportions, WorldEarthworks, WorldSeed,
};
use crate::{
    CleanHeaderTape, FactTape, LoopbackPlanet, Lz4VaultTape, VaultJournal, VaultTape,
    SIM_KERNEL_DT,
};

#[test]
fn lz4_vault_tape_detects_foreign_header_and_fails_fast_on_open() {
    let tmp = std::env::temp_dir().join(format!("lowcube_foreign_hdr_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("create temp dir");
    let path = tmp.join("legacy.wal");
    std::fs::write(&path, b"LCWAL02\n\x04\x00\x00\x00abcd").expect("write legacy header");

    let tape = Lz4VaultTape::new(path.clone());
    assert_eq!(
        tape.read_journal().expect("read_journal must classify foreign header"),
        VaultJournal::ForeignHeader
    );
    let err = tape
        .open_stream()
        .err()
        .expect("open_stream must fail fast on foreign LCWAL02 header");
    assert_eq!(err.kind(), ErrorKind::InvalidData);

    let fact_err = FactTape::new(tape)
        .read_facts()
        .err()
        .expect("FactTape without CleanHeaderTape must fail fast on foreign header");
    assert_eq!(fact_err.kind(), ErrorKind::InvalidData);
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn clean_header_tape_decorator_purges_foreign_wal_and_creates_lcwal03() {
    let tmp = std::env::temp_dir().join(format!("lowcube_clean_hdr_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("create temp dir");
    let path = tmp.join("legacy.wal");
    std::fs::write(&path, b"LCWAL02\n\x04\x00\x00\x00abcd").expect("write legacy header");

    let tape = CleanHeaderTape::new(Lz4VaultTape::new(path.clone()), path.clone());
    assert_eq!(
        tape.read_journal().expect("CleanHeaderTape must purge foreign header"),
        VaultJournal::Absent
    );
    assert!(!path.exists(), "foreign WAL file must be removed before reopening");
    let _stream = tape.open_stream().expect("open_stream must create fresh LCWAL03");
    let raw = std::fs::read(&path).expect("fresh WAL must exist");
    assert!(raw.starts_with(b"LCWAL03\n"));
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn loopback_planet_replaces_legacy_lcwal02_and_persists_dug_holes_across_restart() {
    let tmp = std::env::temp_dir().join(format!("lowcube_legacy_dig_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("create temp dir");
    let journal = tmp.join("chronicle.wal");
    std::fs::write(&journal, b"LCWAL02\n\x04\x00\x00\x00abcd").expect("seed legacy LCWAL02");

    let props = SolarProportions::compressed(32, 0.25).with_seed(WorldSeed::new(77));
    let probe = Vec3::new(2.25, props.earth_half() + 4.0, 2.25);
    let dug_elevation;
    {
        let mut planet = LoopbackPlanet::open(
            &journal,
            Callsign::host(),
            props,
            SatchelManifest::empty(),
        )
        .expect("LoopbackPlanet::open must recover from legacy LCWAL02");
        let before = planet.constrain_to_surface(probe, 0.0);
        let dug = planet.harvest_surface(before + Vec3::Y * 1.4, -Vec3::Y);
        assert!(dug.is_some(), "harvest_surface must dig a layer");
        let _ = planet.step_surface(SIM_KERNEL_DT);
        let after = planet.constrain_to_surface(probe, 0.0);
        assert!(
            before.y - after.y >= 0.45,
            "surface must drop by one layer after digging"
        );
        dug_elevation = after.y;
    }

    let raw = std::fs::read(&journal).expect("chronicle.wal must exist");
    assert!(
        raw.starts_with(b"LCWAL03\n"),
        "legacy LCWAL02 header must be replaced with LCWAL03"
    );

    let reopened = LoopbackPlanet::open(
        &journal,
        Callsign::host(),
        props,
        SatchelManifest::empty(),
    )
    .expect("reopening migrated LCWAL03 chronicle must succeed");
    let restored = reopened.constrain_to_surface(probe, 0.0);
    assert!(
        (restored.y - dug_elevation).abs() < 0.05,
        "dug hole must persist after restart (expected {dug_elevation}, got {})",
        restored.y
    );
    let _ = std::fs::remove_dir_all(&tmp);
}
