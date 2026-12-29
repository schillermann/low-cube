use glam::Vec3;
use world::{BiomedCubeWorld, BlockMedium, MeshTarget, PlanetaryWorld, Quad, TerrainMesh as _};
use crate::attire::{EvaAttire, HeldRelic, DrillBit};
use crate::avatar::{
    Avatar as _, AvatarMotor as _, AvatarOptics as _, AvatarPresence as _, PlanetaryAvatar,
    SatchelPort as _,
};
use crate::controls::{InputTrigger, KeyMotion};
use crate::earthworks::{
    BeamAdvance, CoreDrillBeam, ExcavationBeam, NozzleGatedBeam, ResonantBeam, StratumHardnessBeam,
    ToolGatedBeam,
};

struct SurfaceLedger { quads: Vec<Quad> }
impl SurfaceLedger {
    fn empty() -> Self { Self { quads: Vec::new() } }
    fn count(&self) -> usize { self.quads.len() }
}
impl MeshTarget for SurfaceLedger {
    fn push_quad(&mut self, quad: Quad) { self.quads.push(quad); }
}

fn hold_ticks(avatar: &mut PlanetaryAvatar, world: &mut dyn PlanetaryWorld, ticks: usize) -> bool {
    let mut excavated = false;
    for _ in 0..ticks {
        avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), world);
        if avatar.step_digging(world) {
            excavated = true;
        }
    }
    excavated
}

#[test]
fn test_excavation_beam_decorator_chain_gates_bare_hands_and_scales_stratum_ticks() {
    let beam = ToolGatedBeam::new(StratumHardnessBeam::new(CoreDrillBeam::eva_emitter()));
    assert_eq!(beam.required_ticks(BlockMedium::Sand), 144);
    assert_eq!(beam.required_ticks(BlockMedium::QuarriedStone), 216);
    assert_eq!(beam.required_ticks(BlockMedium::CrustRock), 288);

    assert_eq!(
        beam.advance_tick(HeldRelic::EmptyPalm, BlockMedium::Sand, 0),
        BeamAdvance::Blocked,
        "Bare hands must never advance excavation beam"
    );
    assert_eq!(
        beam.advance_tick(HeldRelic::SuitRadio, BlockMedium::Sand, 0),
        BeamAdvance::Blocked
    );
    assert_eq!(
        beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::Sand, 0),
        BeamAdvance::Warming { ticks: 1, stage: 1, stage_crossed: true }
    );
    assert_eq!(
        beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::Sand, 48),
        BeamAdvance::Warming { ticks: 49, stage: 2, stage_crossed: true }
    );
    assert_eq!(
        beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::Sand, 96),
        BeamAdvance::Warming { ticks: 97, stage: 3, stage_crossed: true }
    );
    assert_eq!(
        beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::Sand, 143),
        BeamAdvance::Cleaved
    );

    let regolith_beam = NozzleGatedBeam::new(beam, DrillBit::RegolithBit);
    assert!(matches!(regolith_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::QuarriedStone, 0), BeamAdvance::Warming { .. }));
    assert!(matches!(regolith_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::CopperOre, 0), BeamAdvance::Warming { .. }));
    assert!(matches!(regolith_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::IronOre, 0), BeamAdvance::Warming { .. }));
    assert_eq!(regolith_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::CrustRock, 0), BeamAdvance::Blocked);
    assert_eq!(regolith_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::GoldOre, 0), BeamAdvance::Blocked);
    assert!(matches!(regolith_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::Sand, 0), BeamAdvance::Warming { .. }));

    let carbide_beam = NozzleGatedBeam::new(beam, DrillBit::CarbideBore);
    assert_eq!(
        carbide_beam.required_ticks(BlockMedium::IronOre),
        regolith_beam.required_ticks(BlockMedium::IronOre) / 2,
        "CarbideBore must drill stone & surface ores 2x faster than RegolithBit"
    );
    assert!(matches!(carbide_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::CrustRock, 0), BeamAdvance::Warming { .. }));
    assert_eq!(carbide_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::GoldOre, 0), BeamAdvance::Blocked);
    assert_eq!(carbide_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::TitaniumHull, 0), BeamAdvance::Blocked);

    let plasma_beam = NozzleGatedBeam::new(beam, DrillBit::PlasmaCutter);
    assert!(matches!(plasma_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::GoldOre, 0), BeamAdvance::Warming { .. }));
    assert!(matches!(plasma_beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::TitaniumHull, 0), BeamAdvance::Warming { .. }));
}

#[test]
fn test_multi_tool_tick_excavation_aborts_on_release_while_bare_hands_never_dig() {
    let mut world = BiomedCubeWorld::beveled(16, 1.0);
    let spawn = world.constrain_to_surface(Vec3::new(0.0, 9.0, 0.0), 1.0);
    let target_probe = Vec3::new(0.0, 9.0, -0.75);
    let initial_height = world.constrain_to_surface(target_probe, 0.0).y;

    let mut avatar = PlanetaryAvatar::at(spawn);
    avatar.rotate_degrees(0.0, 70.5);
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm));

    assert!(!avatar.use_left_hand(&mut world));
    assert!(!hold_ticks(&mut avatar, &mut world, 80), "Empty left hand must never excavate terrain");
    assert!(!avatar.release_hand(&mut world));
    assert!((world.constrain_to_surface(target_probe, 0.0).y - initial_height).abs() < 1e-4);

    assert!(!avatar.use_right_hand(&mut world));
    assert!(avatar.release_hand(&mut world), "Releasing Multi-Tool early must clear active cracks");
    assert!((world.constrain_to_surface(target_probe, 0.0).y - initial_height).abs() < 1e-4);

    assert!(!avatar.use_right_hand(&mut world));
    assert!(hold_ticks(&mut avatar, &mut world, 143), "144 total ticks must cleave soft surface soil");
    assert!(!avatar.release_hand(&mut world));
    assert!((initial_height - world.constrain_to_surface(target_probe, 0.0).y - 0.5).abs() < 1e-4);
}

#[test]
fn test_mouse_wheel_molds_rotates_and_places_sloped_and_slab_blocks() {
    let mut world = BiomedCubeWorld::beveled(16, 1.0);
    let target_probe = Vec3::new(0.0, 9.0, -0.75);
    let mut avatar = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(0.0, 16.5, 0.0), 1.0));
    avatar.rotate_degrees(0.0, 70.5);
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm));
    assert!(!avatar.use_right_hand(&mut world));
    assert!(hold_ticks(&mut avatar, &mut world, 143));
    let _ = avatar.release_hand(&mut world);
    assert_eq!(avatar.snapshot_manifest().held_codes(), (HeldRelic::CoreDrill.code(), 0));
    assert_eq!(avatar.snapshot_manifest().count_of(HeldRelic::ExcavatedEarth.code()), 1);

    let mut slab_world = BiomedCubeWorld::beveled(16, 1.0);
    let slab_initial = slab_world.constrain_to_surface(target_probe, 0.0).y;
    let mut slab_avatar = PlanetaryAvatar::at(slab_world.constrain_to_surface(Vec3::new(0.0, 16.5, 0.0), 1.0));
    slab_avatar.rotate_degrees(0.0, 70.5);
    slab_avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::QuarriedStone, HeldRelic::EmptyPalm));
    assert!(slab_avatar.dispatch_trigger(InputTrigger::WheelDown));
    assert!(!slab_avatar.use_right_hand(&mut slab_world) && slab_avatar.release_hand(&mut slab_world));
    assert!((slab_world.constrain_to_surface(target_probe, 0.0).y - (slab_initial + 0.25)).abs() < 1e-4);
}

#[test]
fn test_satchel_stows_and_retrieves_blocks_and_tools_invisibly_when_closed() {
    let mut world = BiomedCubeWorld::beveled(16, 1.0);
    let mut avatar = PlanetaryAvatar::at(world.constrain_to_surface(Vec3::new(0.0, 16.5, 0.0), 1.0));
    avatar.rotate_degrees(0.0, 70.5);
    let (mut empty_hands_mesh, mut open_world_mesh, mut empty_satchel_mesh, mut closed_mesh, mut open_mesh) = (
        SurfaceLedger::empty(),
        SurfaceLedger::empty(),
        SurfaceLedger::empty(),
        SurfaceLedger::empty(),
        SurfaceLedger::empty(),
    );
    avatar.emit_appearance(&mut empty_hands_mesh);
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Tab));
    avatar.emit_appearance(&mut open_world_mesh);
    assert_eq!(open_world_mesh.count(), empty_hands_mesh.count(), "Open satchel must not emit 3D world quads that clip into blocks");
    avatar.emit_inspection(&mut empty_satchel_mesh);
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Escape));

    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::SuitRadio));
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::KeyQ) && avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::KeyE));
    avatar.emit_appearance(&mut closed_mesh);
    assert_eq!(closed_mesh.count(), empty_hands_mesh.count());
    let mut closed_inspection = SurfaceLedger::empty();
    avatar.emit_inspection(&mut closed_inspection);
    assert_eq!(closed_inspection.count(), 0);
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Tab));
    avatar.emit_inspection(&mut open_mesh);
    assert!(empty_satchel_mesh.count() > 100 && open_mesh.count() > empty_satchel_mesh.count());
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::KeyD) && !avatar.use_left_hand(&mut world));
    assert_eq!(avatar.snapshot_manifest().held_codes(), (0, 0), "Clicking in open satchel must never equip into hands");
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::Tab) && avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::KeyA));
    assert!(avatar.dispatch_wardrobe_key(winit::keyboard::KeyCode::KeyE));
    let mut equipped_tool = SurfaceLedger::empty();
    avatar.emit_appearance(&mut equipped_tool);
    assert!(equipped_tool.count() > empty_hands_mesh.count());
}

#[test]
fn test_multi_tool_in_left_hand_with_empty_right_hand_excavates_sloped_block_cleanly() {
    let mut world = BiomedCubeWorld::beveled(32, 1.0);
    let mut initial_batch = engine::QuadBatch::empty();
    world.emit_surface(&mut initial_batch);

    let (mut slope_u, mut slope_z, mut slope_mid_y) = (0.0f32, -4.25f32, 0.0f32);
    'search: for cu in -12..12 {
        for cv in -12..-5 {
            let (u, v) = ((cu as f32) * 0.5 + 0.25, (cv as f32) * 0.5 + 0.25);
            let sample_y = world.constrain_to_surface(Vec3::new(u, 18.0, v), 0.0).y - 16.0;
            if (0.10..0.40).contains(&sample_y.rem_euclid(0.5)) {
                (slope_u, slope_z, slope_mid_y) = (u, v, sample_y);
                break 'search;
            }
        }
    }
    assert!(slope_mid_y > 0.0);
    let stand_pos = world.constrain_to_surface(Vec3::new(slope_u, 18.0, slope_z + 0.75), 1.0);
    let mut avatar = PlanetaryAvatar::at(stand_pos);
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::EmptyPalm, HeldRelic::CoreDrill));
    avatar.rotate_degrees(0.0, 65.3);
    assert!(!avatar.use_left_hand(&mut world));
    assert!(hold_ticks(&mut avatar, &mut world, 143));
    assert!(world.constrain_to_surface(Vec3::new(slope_u, 18.0, slope_z), 0.0).y - 16.0 < slope_mid_y);
    assert_eq!(world.face_count(), 6);
    let (mut full_planet_ledger, mut modified_face_ledger) = (SurfaceLedger::empty(), SurfaceLedger::empty());
    world.emit_surface(&mut full_planet_ledger);
    assert_eq!(world.emit_modified_face(&mut modified_face_ledger), 0);
    assert!(modified_face_ledger.count() > 0 && modified_face_ledger.count() * 4 < full_planet_ledger.count());
}

#[test]
fn test_crosshair_aim_excavates_within_three_blocks_and_rejects_beyond_three_blocks() {
    let mut world = BiomedCubeWorld::beveled(16, 1.0);
    let (spawn, far_probe) = (Vec3::new(0.0, 9.0, 0.0), Vec3::new(0.0, 9.0, -3.25));
    let mut avatar = PlanetaryAvatar::at(world.constrain_to_surface(spawn, 1.0));
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm));
    let (mut idle_avatar, mut air_swing) = (SurfaceLedger::empty(), SurfaceLedger::empty());
    avatar.emit_appearance(&mut idle_avatar);

    avatar.rotate_view(0.0, 200.0);
    let initial_far = world.constrain_to_surface(far_probe, 0.0).y;
    assert!(!avatar.use_right_hand(&mut world));
    avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
    avatar.emit_appearance(&mut air_swing);
    assert_eq!(air_swing.count(), idle_avatar.count());
    assert!((world.constrain_to_surface(far_probe, 0.0).y - initial_far).abs() < 1e-4);

    avatar.rotate_view(0.0, 75.0);
    let (closer_probe, aimed_probe) = (Vec3::new(0.0, 9.0, -1.25), Vec3::new(0.0, 9.0, -1.75));
    let (initial_closer, initial_aimed) = (world.constrain_to_surface(closer_probe, 0.0).y, world.constrain_to_surface(aimed_probe, 0.0).y);
    let (mut untouched_face, mut loosened_face, mut swing_mesh) =
        (SurfaceLedger::empty(), SurfaceLedger::empty(), SurfaceLedger::empty());
    let f0 = world.emit_modified_face(&mut untouched_face);
    assert!(!avatar.use_right_hand(&mut world));
    let f1 = world.emit_modified_face(&mut loosened_face);
    assert!(
        loosened_face.count() > untouched_face.count(),
        "loosened_face (face {f1}, {} quads) must exceed untouched_face (face {f0}, {} quads)",
        loosened_face.count(),
        untouched_face.count()
    );
    avatar.step_motion(1.0 / 120.0, &KeyMotion::idle(), &world);
    avatar.emit_appearance(&mut swing_mesh);
    assert_eq!(swing_mesh.count(), air_swing.count(), "Multi-Tool excavation must not trigger legacy strike debris");
    assert!(hold_ticks(&mut avatar, &mut world, 143));
    assert!((world.constrain_to_surface(closer_probe, 0.0).y - initial_closer).abs() < 1e-4);
    assert!((initial_aimed - world.constrain_to_surface(aimed_probe, 0.0).y - 0.5).abs() < 1e-4);
}

#[test]
fn test_resonant_beam_emits_distinct_multi_tool_pulses_on_stage_transitions() {
    use acoustics::{AcousticWave, CadencedWave, DigWaveTrace};

    let beam_waves: Vec<Vec<u8>> = (0..8).map(|s| CadencedWave::suction_beam(s).riff_wave()).collect();
    let gulp_waves: Vec<Vec<u8>> = (0..8).map(|s| CadencedWave::suction_gulp(s).riff_wave()).collect();
    for i in 0..8 {
        assert_ne!(beam_waves[i], gulp_waves[i]);
        for j in (i + 1)..8 {
            assert_ne!(beam_waves[i], beam_waves[j]);
            assert_ne!(gulp_waves[i], gulp_waves[j]);
        }
    }

    let beam = ResonantBeam::new(ToolGatedBeam::new(StratumHardnessBeam::new(CoreDrillBeam::eva_emitter())), 0);
    let silent_mid = DigWaveTrace::new(0).record_variants(|| {
        assert!(matches!(
            beam.advance_tick(HeldRelic::CoreDrill, BlockMedium::Sand, 3),
            BeamAdvance::Warming { stage_crossed: false, .. }
        ));
    });
    assert!(silent_mid.is_empty(), "Intermediate beam ticks must not spam audio");

    let mut world = BiomedCubeWorld::beveled(32, 1.0);
    let spawn = world.constrain_to_surface(Vec3::new(0.0, 18.0, 0.0), 1.0);
    let mut avatar = PlanetaryAvatar::at(spawn);
    avatar.rotate_degrees(0.0, 70.5);
    avatar.apply_attire(EvaAttire::astronaut().with_relics(HeldRelic::CoreDrill, HeldRelic::EmptyPalm));

    let trace = DigWaveTrace::new(4).record_variants(|| {
        let _ = avatar.use_right_hand(&mut world);
        let _ = hold_ticks(&mut avatar, &mut world, 143);
        let _ = avatar.release_hand(&mut world);
    });
    assert!(trace.windows(2).all(|w| w[0] != w[1]), "Each crack-stage pulse must vary acoustically");
}
