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
    let chain = super::spawn_locus::SanctuarySpawn::assembled();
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

#[test]
fn rocket_high_g_burn_narrows_live_cockpit_fov_and_relaxes_after_cutoff() {
    use glam::Quat;
    use winit::keyboard::KeyCode;
    use world::{CraftPose, McrnDartBlueprint, VehicleAssembly, VehicleAxes};
    use crate::attire::{SightMode, StrideRhythm};
    use crate::controls::{InputTrigger, KeyboardControls as _};
    use crate::earthworks::PalmEarthworks;
    use crate::lens::PerspectiveLens;
    use crate::orientation::{MouseLook, SensitivityLook, ShaftLook};
    use crate::posture::AvatarPosture;
    use super::bearing::AvatarBearing;
    use super::body::AvatarBody;
    use super::gear::AvatarGear;
    use super::sight::AvatarSight;
    use super::AvatarOptics as _;

    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let pad = world.constrain_to_surface(Vec3::new(0.25, 24.0, 0.25), 0.0);
    let dart = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(pad, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    let mut body = AvatarBody::new(pad, Box::new(SurfaceFlight::terrestrial(1.0)), AvatarPosture::crouching());
    let look = SensitivityLook::calibrated(Box::new(ShaftLook::unobstructed(Box::new(MouseLook::idle()))));
    let mut sight = AvatarSight::new(Quat::IDENTITY, Quat::IDENTITY, look, PerspectiveLens::human_eye());
    body.board_restored(VehicleAssembly::from_blueprint(dart, pose), 0, &mut sight, &world);
    let attire = EvaAttire::astronaut();
    let gear = AvatarGear::new(attire, PalmEarthworks::empty().reconcile_attire(attire), ActionBindings::seeded());
    let mut pilot = EmbodiedAvatar::new(body, sight, AvatarBearing::new(0.0, StrideRhythm::idle(), SightMode::FirstPersonSight), gear);

    assert!(pilot.dispatch_trigger(InputTrigger::Key(KeyCode::KeyX)));
    for _ in 0..160 {
        pilot.step_motion(0.02, &KeyMotion::idle(), &world);
    }
    let calm_scale = pilot.view_projection_matrix(16.0 / 9.0).y_axis.length();

    assert!(pilot.dispatch_trigger(InputTrigger::Key(KeyCode::KeyO)));
    let mut burn = KeyMotion::idle();
    burn.register_key(KeyCode::KeyW, true);
    for _ in 0..200 {
        pilot.step_motion(0.02, &burn, &world);
    }
    let strained_scale = pilot.view_projection_matrix(16.0 / 9.0).y_axis.length();
    assert!(
        strained_scale > calm_scale * 1.15,
        "High-G overdrive burn must narrow live cockpit FOV (calm={calm_scale:.3}, strained={strained_scale:.3})"
    );

    assert!(pilot.dispatch_trigger(InputTrigger::Key(KeyCode::KeyX)));
    for _ in 0..200 {
        pilot.step_motion(0.02, &KeyMotion::idle(), &world);
    }
    let recovered_scale = pilot.view_projection_matrix(16.0 / 9.0).y_axis.length();
    assert!(
        recovered_scale < strained_scale - 0.10,
        "Cutting engine must relax cockpit FOV back toward nominal (strained={strained_scale:.3}, recovered={recovered_scale:.3})"
    );

    let bindings = ActionBindings::seeded();
    let satchel = bindings.trigger_for(crate::controls::ControlAction::Satchel);
    assert!(pilot.dispatch_trigger(satchel) && pilot.satchel_open(), "Satchel must open in cockpit view");
    assert!(pilot.dispatch_trigger(crate::controls::InputTrigger::Key(winit::keyboard::KeyCode::Escape)) && !pilot.satchel_open());
    assert!(pilot.dispatch_trigger(bindings.trigger_for(crate::controls::ControlAction::MoldRight)));
    assert!(!pilot.dispatch_trigger(satchel) && !pilot.satchel_open(), "Satchel must stay blocked while connected to rocket camera");
}

#[test]
fn lethal_high_g_death_cuts_engine_before_parking_abandoned_rocket() {
    use glam::Quat;
    use winit::keyboard::KeyCode;
    use world::{CraftPose, McrnDartBlueprint, VehicleAssembly, VehicleAxes};
    use crate::attire::{SightMode, StrideRhythm};
    use crate::controls::{InputTrigger, KeyboardControls as _};
    use crate::earthworks::PalmEarthworks;
    use crate::lens::PerspectiveLens;
    use crate::orientation::{MouseLook, SensitivityLook, ShaftLook};
    use crate::posture::AvatarPosture;
    use super::bearing::AvatarBearing;
    use super::body::AvatarBody;
    use super::gear::AvatarGear;
    use super::sight::AvatarSight;

    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let dart = McrnDartBlueprint::new().craft();
    let craft_id = dart.identity();
    let pose = CraftPose::parked(Vec3::new(0.0, 24.0, 0.0), VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    let mut body = AvatarBody::new(Vec3::new(0.0, 24.0, 0.0), Box::new(SurfaceFlight::terrestrial(1.0)), AvatarPosture::crouching());
    let look = SensitivityLook::calibrated(Box::new(ShaftLook::unobstructed(Box::new(MouseLook::idle()))));
    let mut sight = AvatarSight::new(Quat::IDENTITY, Quat::IDENTITY, look, PerspectiveLens::human_eye());
    body.board_restored(VehicleAssembly::from_blueprint(dart, pose), 0, &mut sight, world.as_ref());
    let attire = EvaAttire::astronaut();
    let gear = AvatarGear::new(attire, PalmEarthworks::empty().reconcile_attire(attire), ActionBindings::seeded());
    let mut core = EmbodiedAvatar::new(body, sight, AvatarBearing::new(0.0, StrideRhythm::idle(), SightMode::FirstPersonSight), gear);
    assert!(core.dispatch_trigger(InputTrigger::Key(KeyCode::KeyX)));
    for _ in 0..160 {
        core.step_motion(0.02, &KeyMotion::idle(), world.as_ref());
    }
    assert!(core.dispatch_trigger(InputTrigger::Key(KeyCode::KeyO)));
    let spawn = Vec3::new(2.25, 9.0, -1.75);
    let mut motor = MortalMotor::with_spawn(core, FixedLocus::new(spawn));

    let mut burn = KeyMotion::idle();
    burn.register_key(KeyCode::KeyW, true);
    let mut collapsed = false;
    for _ in 0..700 {
        motor.step_motion(0.02, &burn, world.as_ref());
        if motor.perished() {
            collapsed = true;
        }
        if motor.reconcile_cosmic_frame(world.as_mut()) {
            break;
        }
    }
    assert!(collapsed && !motor.perished(), "Sustained 16.5 G overdrive must kill and then revive pilot");
    assert!((motor.ear_locus() - spawn).length() < 1e-3, "Pilot must revive at spawn locus");
    let (_, dyn_after, _) = world.resolve_deck_dynamics(craft_id).expect("Abandoned rocket must remain parked in world");
    let thrust_g = dyn_after.local_proper_accel().y.max(0.0);
    assert!(
        thrust_g < 0.05,
        "Dead-man switch must cut rocket thrust to 0 G before parking, got {thrust_g:.2} m/s^2"
    );
}

#[test]
fn passenger_and_standing_deck_crew_suffer_high_g_strain_during_burn() {
    use world::{CraftPose, McrnDartBlueprint, VehicleAssembly, VehicleAxes};
    use crate::drive::VehiclePilot;
    use crate::order::LocomotionOrder;
    use crate::posture::AvatarPosture;
    use super::body::AvatarBody;

    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let dart = McrnDartBlueprint::new().craft();
    let craft_id = dart.identity();
    let origin = Vec3::new(0.0, 500.0, 0.0);
    let pose = CraftPose::parked(origin, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    assert!(world.park_moving_vehicle(VehicleAssembly::from_blueprint(dart, pose), Vec3::ZERO, Vec3::ZERO, Vec3::Y * 98.1));

    let mut passenger = VehiclePilot::Pedestrian;
    passenger.mount_passenger(craft_id, Vec3::new(0.0, 5.0, 0.0), (origin + Vec3::Y * 5.0, Vec3::Z, Vec3::Y));
    assert!(
        (passenger.proper_g_load(world.as_ref()) - 10.0).abs() < 0.2,
        "Passenger must feel real ship acceleration (~10 G), got {:.2}",
        passenger.proper_g_load(world.as_ref())
    );

    let deck_pos = origin + Vec3::Y * 6.0;
    let mut crew = AvatarBody::new(deck_pos, Box::new(SurfaceFlight::terrestrial(1.0)), AvatarPosture::standing());
    for _ in 0..80 {
        let _ = crew.step_ship_deck(&LocomotionOrder::idle(), false, 0.05, world.as_ref());
    }
    assert!(crew.perished(), "Standing crew on a 10 G burning ship must collapse from high-G strain");
}
