use glam::{Quat, Vec3};
use shipyard::UnnAscentPodBlueprint;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraftBlueprint, CraftPose,
    MoldArchetype, PlanetaryWorld, VehicleAssembly, VesselSink, WorldEarthworks,
};
use crate::{
    ChronicleLog, ChronicleStore, CompactedChronicle, DiskVaultChronicle,
    chronicled_planet::{ChronicledPlanet, FactJournal},
};

struct VaultJournal<'a>(&'a mut dyn ChronicleStore);
impl FactJournal for VaultJournal<'_> {
    fn inscribe_fact(&mut self, fact: world::WorldFact) {
        self.0.record(fact);
    }
}

fn rig_craft_parts(world: &dyn PlanetaryWorld) -> usize {
    let mut snaps = Vec::new();
    world.collect_sector_snapshots(&mut snaps);
    snaps.iter().flat_map(|s| s.columns().rigs().iter()).map(|r| r.craft_cells().len()).sum()
}

fn vessel_count(world: &dyn PlanetaryWorld) -> usize {
    struct Tally(usize);
    impl VesselSink for Tally {
        fn receive_vessel(&mut self, _: &CraftBlueprint, _: CraftPose) {
            self.0 += 1;
        }
    }
    let mut t = Tally(0);
    world.present_vessels(&mut t);
    t.0
}

#[test]
fn crane_desk_dock_and_undock_persist_across_wal_reboot_without_duplication() {
    let wal_path = std::env::temp_dir()
        .join(format!("lc_crane_dock_wal_{}.wal", std::process::id()));
    let _ = std::fs::remove_file(&wal_path);

    let spot;
    let op_eye;
    let button_dir;

    // Session 1: deploy empty crane + parked UNN Ascent Pod at 5.5m (exact TES-WORLD layout),
    // then press the crane desk Mag-Lock button to dock it back onto the crane.
    {
        let mut live = BiomedCubeWorld::barren(64);
        let mut vault = DiskVaultChronicle::replay_and_open(
            &wal_path,
            CompactedChronicle::wrapping(ChronicleLog::empty()),
            &mut live,
        )
        .expect("open wal");
        spot = live.constrain_to_surface(Vec3::new(0.25, 32.0, 0.25), 0.0);
        let pad = live.constrain_to_surface(Vec3::new(spot.x + 5.5, 32.0, spot.z), 0.0);
        let mut journal = VaultJournal(&mut vault);
        let mut world = ChronicledPlanet::new(&mut live, &mut journal);

        let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
        assert!(world.place_molded_surface_block(spot + Vec3::Y * 1.62, Vec3::NEG_Y, spot + Vec3::X * 2.5, rig_mold));

        let pod = UnnAscentPodBlueprint::new().craft();
        assert!(world.park_vehicle(VehicleAssembly::from_blueprint(
            pod,
            CraftPose::parked(pad, Quat::IDENTITY, Vec3::X),
        )));

        op_eye = Vec3::new(spot.x, spot.y + 1.12, spot.z - 1.90);
        button_dir = (Vec3::new(spot.x, spot.y + 0.96, spot.z - 0.975) - op_eye).normalize();
        assert!(world.toggle_rig_clamp(op_eye, button_dir).altered());
    }

    // Session 2 (cold reboot after dock): rocket must be ONLY on the crane (zero ground duplicate!),
    // then press Mag-Lock button again to undock it back to the ground.
    {
        let mut rebooted = BiomedCubeWorld::barren(64);
        let mut vault = DiskVaultChronicle::replay_and_open(
            &wal_path,
            CompactedChronicle::wrapping(ChronicleLog::empty()),
            &mut rebooted,
        )
        .expect("reboot after dock");
        assert!(rig_craft_parts(&rebooted) > 200, "Docked rocket must persist on crane after WAL reboot");
        assert_eq!(vessel_count(&rebooted), 1, "Docked rocket must NOT duplicate onto the ground after WAL reboot");

        let mut journal = VaultJournal(&mut vault);
        let mut world = ChronicledPlanet::new(&mut rebooted, &mut journal);
        assert!(world.toggle_rig_clamp(op_eye, button_dir).altered());
    }

    // Session 3 (cold reboot after undock): crane must be empty and rocket must stand cleanly on ground!
    let mut final_world = BiomedCubeWorld::barren(64);
    let _ = DiskVaultChronicle::replay_and_open(
        &wal_path,
        CompactedChronicle::wrapping(ChronicleLog::empty()),
        &mut final_world,
    )
    .expect("reboot after undock");
    assert_eq!(rig_craft_parts(&final_world), 0, "Crane must remain empty after WAL reboot following undock");
    assert_eq!(vessel_count(&final_world), 1, "Undocked rocket must persist once on ground after WAL reboot");
    let _ = std::fs::remove_file(&wal_path);
}
