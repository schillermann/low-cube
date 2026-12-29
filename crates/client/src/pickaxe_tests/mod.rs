mod wince;

use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, MeshTarget, MiningEdge, PlanetaryWorld, Quad,
    SatchelManifest, SurfaceFind, WorldEarthworks as _,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{
    Avatar as _, AvatarMotor as _, AvatarPresence as _, PlanetaryAvatar,
};
use crate::controls::KeyMotion;

struct QuadTally {
    count: usize,
}

impl QuadTally {
    const fn empty() -> Self {
        Self { count: 0 }
    }
}

impl MeshTarget for QuadTally {
    fn push_quad(&mut self, _quad: Quad) {
        self.count += 1;
    }
}

#[test]
fn test_bare_gloves_reject_stone_and_ores_while_digging_earth_and_planks() {
    for hard in [
        BlockMedium::CrustRock,
        BlockMedium::GoldOre,
        BlockMedium::VitrifiedBasalt,
        BlockMedium::TitaniumHull,
    ] {
        assert!(!hard.yields_to(MiningEdge::BarePalm), "{hard:?} must reject starter RegolithBit");
    }
    for tier_one in [
        BlockMedium::TurfEarth,
        BlockMedium::Sand,
        BlockMedium::PlanedPlanks,
        BlockMedium::QuarriedStone,
        BlockMedium::CopperOre,
        BlockMedium::IronOre,
    ] {
        assert!(tier_one.yields_to(MiningEdge::BarePalm), "{tier_one:?} must yield to starter RegolithBit");
    }

    let mut world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let stand = world.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 1.0);
    let probe = Vec3::new(0.25, 16.0, -0.75);
    let ground_y = world.constrain_to_surface(probe, 0.0).y;
    let aim_eye = Vec3::new(0.25, stand.y + 0.8, 0.25);
    let aim_dir = (Vec3::new(0.25, ground_y + 0.1, -0.75) - aim_eye).normalize();

    for medium in [BlockMedium::QuarriedStone, BlockMedium::GoldOre] {
        assert!(world.place_molded_surface_block(
            aim_eye,
            aim_dir,
            stand,
            BlockMold::cube().in_medium(medium),
        ));
        let top_before = world.constrain_to_surface(probe, 0.0).y;
        let mut miner = PlanetaryAvatar::at(stand);
        miner.rotate_degrees(0.0, 66.0);
        miner.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::SuitRadio, HeldRelic::EmptyPalm));
        for _ in 0..6 {
            assert!(!miner.use_right_hand(&mut world), "SuitRadio must not mine {medium:?}");
            assert!(!miner.use_left_hand(&mut world), "Bare palm must not mine {medium:?}");
        }
        for _ in 0..80 {
            miner.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world);
            assert!(!miner.step_digging(&mut world), "Sustained hold must not scar or harvest {medium:?}");
        }
        let _ = miner.release_hand(&mut world);
        assert!(
            (world.constrain_to_surface(probe, 0.0).y - top_before).abs() < 1e-4,
            "{medium:?} height must remain intact against bare hands and transceiver"
        );
        assert_eq!(world.harvest_surface(aim_eye, aim_dir), Some(medium));
    }
}

#[test]
fn test_rig_wrench_pierces_crust_ores_and_stone_and_syncs_multiplayer_manifest() {
    let mut manifest = SatchelManifest::empty();
    manifest.credit_code(HeldRelic::TitaniumBillet.code(), 1);
    manifest.credit_code(HeldRelic::CopperOre.code(), 3);
    manifest.credit_code(HeldRelic::GoldOre.code(), 1);
    assert!(manifest.apply_recipe(17), "Recipe #17 must assemble RigWrench from TitaniumBillet + CopperOre");
    assert!(manifest.apply_recipe(18), "Recipe #18 must assemble SuitRadio from CopperOre + GoldOre");
    let mut wire = Vec::new();
    manifest.inscribe_sparse(&mut wire);
    let (decoded_manifest, _) = SatchelManifest::decode_sparse(&wire).expect("decode manifest");
    assert_eq!(decoded_manifest.count_of(HeldRelic::CoreDrill.code()), 1);
    assert_eq!(decoded_manifest.count_of(HeldRelic::SuitRadio.code()), 1);

    let mut world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let stand = world.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 1.0);
    let probe = Vec3::new(0.25, 16.0, -0.75);
    let ground_y = world.constrain_to_surface(probe, 0.0).y;
    let aim_eye = Vec3::new(0.25, stand.y + 0.8, 0.25);
    let aim_dir = (Vec3::new(0.25, ground_y + 0.1, -0.75) - aim_eye).normalize();

    let mut miner = PlanetaryAvatar::at(stand);
    miner.rotate_degrees(0.0, 66.0);
    miner.apply_attire(EvaAttire::eva_equipped());

    // Tier 1 RegolithNozzle must reject QuarriedStone until CarbideBore is mounted
    assert!(world.place_molded_surface_block(
        aim_eye,
        aim_dir,
        stand,
        BlockMold::cube().in_medium(BlockMedium::QuarriedStone),
    ));
    assert!(!miner.use_right_hand(&mut world));
    for _ in 0..60 {
        miner.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
        assert!(!miner.step_digging(&mut world), "Starter RegolithNozzle must not mine QuarriedStone");
    }
    let _ = miner.release_hand(&mut world);
    let _ = world.harvest_surface(aim_eye, aim_dir);

    use crate::attire::DrillBit;
    use crate::avatar::SatchelPort as _;
    for (nozzle, stratum, required_ticks) in [
        (DrillBit::CarbideBore, BlockMedium::QuarriedStone, 216usize),
        (DrillBit::CarbideBore, BlockMedium::CopperOre, 216),
        (DrillBit::CarbideBore, BlockMedium::IronOre, 216),
        (DrillBit::PlasmaCutter, BlockMedium::GoldOre, 288),
        (DrillBit::PlasmaCutter, BlockMedium::CrustRock, 288),
    ] {
        miner.mount_bit(nozzle);
        assert!(world.place_molded_surface_block(
            aim_eye,
            aim_dir,
            stand,
            BlockMold::cube().in_medium(stratum),
        ));
        let elevated = world.constrain_to_surface(probe, 0.0).y;
        assert!(!miner.use_right_hand(&mut world));
        let mut cleaved = false;
        for _ in 0..(required_ticks - 1) {
            miner.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
            if miner.step_digging(&mut world) {
                cleaved = true;
            }
        }
        assert!(cleaved, "Multi-Tool with {nozzle:?} must dismantle {stratum:?} in {required_ticks} ticks");
        let _ = miner.release_hand(&mut world);
        assert!((elevated - world.constrain_to_surface(probe, 0.0).y - 0.5).abs() < 1e-4);
    }

    let eva = EvaAttire::eva_equipped();
    let decoded = EvaAttire::from_multiplayer_bytes(eva.multiplayer_bytes());
    assert_eq!(decoded.held_pair(), (HeldRelic::CoreDrill, HeldRelic::EmptyPalm));

    let mut bare_quads = QuadTally::empty();
    let mut armed_quads = QuadTally::empty();
    let mut avatar = PlanetaryAvatar::at(stand);
    avatar.emit_appearance(&mut bare_quads);
    avatar.apply_attire(eva);
    avatar.emit_appearance(&mut armed_quads);
    assert!(armed_quads.count > bare_quads.count + 20, "RigWrench must render 3D chassis geometry");

    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::SuitRadio));
    assert!(avatar.press_world_key(KeyCode::KeyQ, &mut world));
    assert!(avatar.press_world_key(KeyCode::KeyQ, &mut world), "Double-tap Q must cast SuitRadio onto ground");
    assert_eq!(SurfaceFind::from_code(SurfaceFind::CoreDrill.code()), SurfaceFind::CoreDrill);
    assert_eq!(SurfaceFind::from_code(SurfaceFind::SuitRadio.code()), SurfaceFind::SuitRadio);
}
