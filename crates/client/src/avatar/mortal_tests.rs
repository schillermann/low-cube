use glam::Vec3;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, BodyId, CelestialSystem, CosmicFrame,
    PlanetaryWorld, SolarProportions, WorldEarthworks as _,
};
use crate::attire::EvaAttire;
use crate::controls::{ActionBindings, KeyMotion};
use crate::flight::SurfaceFlight;
use super::condition::AvatarCondition;
use super::embodied::EmbodiedAvatar;
use super::mortal_motor::MortalMotor;
use super::spawn_locus::{
    AssignedSpawn, SanctuaryPlinth, SpawnLocus, SurfaceCrown, SurfaceGrounded,
};
use super::{Avatar as _, AvatarMotor as _, AvatarPresence as _, PlanetaryAvatar};

#[derive(Clone, Copy)]
struct FixedLocus {
    point: Vec3,
}

impl FixedLocus {
    const fn new(point: Vec3) -> Self {
        Self { point }
    }
}

impl SpawnLocus for FixedLocus {
    fn locate(&self, _world: &dyn PlanetaryWorld) -> Vec3 {
        self.point
    }
}

#[test]
fn sanctuary_spawn_decorator_chain_prefers_spawn_stone_over_origin_stone() {
    let mut world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let chain = SurfaceGrounded::sanctuary();
    let origin = chain.locate(&world);
    assert!(
        (origin - Vec3::new(-0.25, 9.0, -0.25)).length() < 1e-3,
        "OriginStone must anchor spawn when no SpawnStone is placed, got {origin:?}"
    );

    let placed = world.place_molded_surface_block(
        Vec3::new(3.25, 11.0, 0.25),
        Vec3::NEG_Y,
        Vec3::new(1.25, 9.0, 0.25),
        BlockMold::cube().in_medium(BlockMedium::SpawnStone),
    );
    assert!(placed);
    let beacon = chain.locate(&world);
    assert!(
        (beacon - Vec3::new(3.25, 9.5, 0.25)).length() < 1e-3,
        "Placed SpawnStone must supersede OriginStone in sanctuary spawn chain, got {beacon:?}"
    );
}

#[test]
fn surface_grounded_decorator_lifts_buried_candidate_and_preserves_elevated_beacon() {
    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let buried = SurfaceGrounded::new(FixedLocus::new(Vec3::new(1.25, 6.0, 1.25))).locate(&world);
    assert!(
        (buried - Vec3::new(1.25, 9.0, 1.25)).length() < 1e-3,
        "Buried spawn candidate must lift onto the surface, got {buried:?}"
    );
    let elevated = SurfaceGrounded::new(FixedLocus::new(Vec3::new(1.25, 10.5, 1.25))).locate(&world);
    assert!(
        (elevated - Vec3::new(1.25, 10.5, 1.25)).length() < 1e-3,
        "Elevated spawn beacon above terrain must be preserved, got {elevated:?}"
    );
}

#[test]
fn assigned_and_plinth_decorators_fall_through_to_surface_crown() {
    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let crown = SurfaceCrown::new().locate(&world);
    let plinth = SanctuaryPlinth::new(SurfaceCrown::new()).locate(&world);
    let assigned = AssignedSpawn::new(SanctuaryPlinth::new(SurfaceCrown::new())).locate(&world);
    assert!((crown - Vec3::new(-0.25, 9.0, -0.25)).length() < 1e-3);
    assert!((plinth - Vec3::new(-0.25, 9.0, -0.25)).length() < 1e-3);
    assert!((assigned - Vec3::new(-0.25, 9.0, -0.25)).length() < 1e-3);
}

#[test]
fn mortal_motor_revives_perished_avatar_at_injected_spawn_locus() {
    let mut world = BiomedCubeWorld::barren_beveled(16, 1.0);
    for _ in 0..24 {
        let fy = world.constrain_to_surface(Vec3::new(0.25, 15.0, 0.25), 0.0).y;
        if !world.excavate_surface(Vec3::new(0.25, fy + 1.0, 0.25), Vec3::NEG_Y) {
            break;
        }
    }
    let core_y = world.constrain_to_surface(Vec3::new(0.25, 15.0, 0.25), 0.0).y;
    let custom_spawn = Vec3::new(2.25, 9.0, -1.75);
    let core = EmbodiedAvatar::with_attire_and_bindings(
        Vec3::new(0.25, core_y + 1.0, 0.25),
        Box::new(SurfaceFlight::terrestrial(1.0)),
        EvaAttire::astronaut(),
        ActionBindings::seeded(),
    );
    let mut motor = MortalMotor::with_spawn(core, FixedLocus::new(custom_spawn));
    for _ in 0..170 {
        motor.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world);
    }
    assert!(!motor.perished(), "Avatar must revive after blackout completes");
    assert!(
        (motor.ear_locus() - custom_spawn).length() < 1e-3,
        "MortalMotor must revive at injected SpawnLocus, got {:?}",
        motor.ear_locus()
    );
}

#[test]
fn offworld_single_tick_blackout_stays_perished_until_earth_reanchor() {
    let props = SolarProportions::true_scale(128);
    let mut world = CelestialSystem::barren_heliosphere(props, 1.0);
    let mut origins = Vec::new();
    world.collect_medium_sites(BlockMedium::OriginStone, &mut origins);
    let expected = origins[0].0 + origins[0].1;

    world.anchor_to_frame(CosmicFrame::Body(BodyId::LUNA), Vec3::new(0.25, 8.0, 0.25));
    let sun_center = world.body_center(BodyId::SOL).expect("Sun center");
    let mut doomed = PlanetaryAvatar::at(sun_center);
    doomed.step_motion(3.0, &KeyMotion::idle(), world.as_ref());

    let mut probe = crate::black_box::PresenceProbe::at_origin();
    doomed.report_presence(&mut probe);
    assert!(
        (probe.position() - sun_center).length() < 1.0,
        "Offworld death must not prematurely respawn in the wrong cosmic frame"
    );
    assert!(doomed.reconcile_cosmic_frame(world.as_mut()));
    assert!(world.cosmic_frame().earth_centered());
    doomed.report_presence(&mut probe);
    assert!(
        (probe.position() - expected).length() < 0.05,
        "Single-tick offworld blackout must still revive on Earth spawn, got {:?} vs {expected:?}",
        probe.position()
    );
}
