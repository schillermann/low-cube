use acoustics::{AcousticWave, DigWaveTrace, KnuckleWince};
use glam::Vec3;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, PlanetaryWorld, WorldEarthworks as _,
};
use crate::attire::{EvaAttire, HeldRelic};
use crate::avatar::{Avatar as _, AvatarMotor as _, PlanetaryAvatar};
use crate::controls::KeyMotion;

#[test]
fn test_bare_hands_and_radio_never_scar_or_emit_dig_waves_on_stone_or_sand() {
    let vocal = KnuckleWince::vocal();
    assert!(vocal.amplitude_at(0.10).abs() > 0.0);
    assert_eq!(vocal.amplitude_at(0.48), 0.0);

    let mut world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let stand = world.constrain_to_surface(Vec3::new(0.25, 16.0, 0.25), 1.0);
    let ground_y = world.constrain_to_surface(Vec3::new(0.25, 16.0, -0.75), 0.0).y;
    let aim_eye = Vec3::new(0.25, stand.y + 0.8, 0.25);
    let aim_dir = (Vec3::new(0.25, ground_y + 0.1, -0.75) - aim_eye).normalize();

    let mut miner = PlanetaryAvatar::at(stand);
    miner.rotate_degrees(0.0, 66.0);
    miner.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::SuitRadio, HeldRelic::EmptyPalm));

    for medium in [BlockMedium::QuarriedStone, BlockMedium::Sand] {
        assert!(world.place_molded_surface_block(
            aim_eye,
            aim_dir,
            stand,
            BlockMold::cube().in_medium(medium),
        ));
        let trace = DigWaveTrace::new(0).record_variants(|| {
            assert!(!miner.use_right_hand(&mut world));
            assert!(!miner.use_left_hand(&mut world));
            for _ in 0..80 {
                miner.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
                assert!(!miner.step_digging(&mut world));
            }
            assert!(!miner.release_hand(&mut world));
        });
        assert!(trace.is_empty(), "Non-Multi-Tool hands must stay silent and never dig {medium:?}");
        assert!(world.harvest_surface(aim_eye, aim_dir).is_some());
    }
}
