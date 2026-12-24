use glam::{EulerRot, Quat, Vec3};
use world::{
    McrnDartBlueprint, OrbitalFleetWorld, PlanetaryWorld, VehicleAssembly, VehicleAxes, VesselDeck,
    WorldEarthworks,
};
use crate::avatar::{Avatar, AvatarMotor, AvatarOptics, PlanetaryAvatar, SatchelPort};
use crate::controls::{InputTrigger, KeyboardControls, LocomotionTarget};
use crate::flight::SurfaceFlight;
use crate::zero_g_flight::ZeroGFlight;

struct IdleKeys;

impl KeyboardControls for IdleKeys {
    fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, _target: &mut dyn LocomotionTarget) {}
}

fn eye_of(avatar: &PlanetaryAvatar) -> Vec3 {
    avatar.sight_cone().gaze(|eye, _| eye)
}

#[test]
fn test_armed_mag_boots_pull_hovering_crew_down_with_zero_sideways_drift_on_tilted_ship() {
    let origin = Vec3::new(0.0, 260.0, 0.0);
    let mut world = OrbitalFleetWorld::wrapping(world::BiomedCubeWorld::barren_beveled(16, 1.0));
    let bp = McrnDartBlueprint::new().craft();
    let (id, lift) = (bp.identity(), bp.wheel_ground_lift());
    let rot = Quat::from_euler(EulerRot::XYZ, 1.25, 0.4, -0.3);
    let pose = world::CraftPose::parked(origin, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z).rotated(rot);
    assert!(world.park_moving_vehicle(
        VehicleAssembly::from_blueprint(bp, pose),
        Vec3::new(0.3, -0.2, 0.4),
        Vec3::ZERO,
        Vec3::ZERO,
    ));
    let start_world = pose.world_point_at(Vec3::new(0.45, 6.65 + lift, 0.0));
    let mut crew = PlanetaryAvatar::with_flight(
        start_world,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::terrestrial(1.0))),
    );
    let mut manifest = crew.snapshot_manifest();
    manifest.credit_code(world::MAG_BOOTS_CODE, 1);
    assert!(manifest.equip_suit_code(world::MAG_BOOTS_CODE));
    crew.commit_manifest(manifest);
    assert!(crew.dispatch_trigger(InputTrigger::Key(winit::keyboard::KeyCode::KeyB)));

    for _ in 0..45 {
        let _ = world.step_surface(0.02);
        crew.step_motion(0.02, &IdleKeys, &world);
    }
    let (p1, _, _) = world.resolve_deck_dynamics(id).expect("deck dynamics after capture");
    let loc1 = p1.local_point_of(eye_of(&crew));
    assert!(
        loc1.y < 6.90 + lift,
        "Armed mag-boots must crisply pull hovering crew onto the 0 g cockpit floor, got y={}",
        loc1.y
    );

    for _ in 0..40 {
        let _ = world.step_surface(0.02);
        crew.step_motion(0.02, &IdleKeys, &world);
    }
    let (p2, _, _) = world.resolve_deck_dynamics(id).expect("deck dynamics after hold");
    let loc2 = p2.local_point_of(eye_of(&crew));
    assert!(
        (loc2 - loc1).length() < 1e-3,
        "Locked mag-boots on a tilted moving ship must hold steady with zero sideways drift: {loc1:?} -> {loc2:?}"
    );
}
