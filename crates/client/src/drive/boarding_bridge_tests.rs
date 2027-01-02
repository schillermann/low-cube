use glam::{Quat, Vec3};
use shipyard::UnnAscentPodBlueprint;
use world::{
    CelestialSystem, CraftPose, HatchAnchor, SolarProportions, UnnOrbitalStationBlueprint,
    VehicleAssembly,
};
use super::{CraneDockStatus, HelmedCraft, VehiclePilot};

#[test]
fn leo_station_is_permanently_present_and_auto_docks_rocket_side_hatch_to_boarding_bridge() {
    let props = SolarProportions::true_scale(64);
    let mut world = CelestialSystem::barren_heliosphere(props, 1.0);
    let station_center = CelestialSystem::leo_station_center(props.earth_blocks());
    let near_gate = station_center + Vec3::new(0.0, 0.0, -10.5);
    assert!(
        world.nearby_boarding_gate(near_gate).is_some(),
        "UNN LEO-01 boarding bridges must be permanently present in Earth's orbit"
    );

    let bp = UnnAscentPodBlueprint::new().craft();
    let pose = CraftPose::parked(near_gate, Quat::IDENTITY, Vec3::Z);
    let assembly = VehicleAssembly::from_blueprint(bp, pose);
    let mut pilot = VehiclePilot::Driving(HelmedCraft::boarded_in(assembly, world.as_ref()));

    let status = pilot.crane_dock_status(world.as_ref());
    let CraneDockStatus::GateInRange(gate, dist) = status else {
        panic!("expected GateInRange near boarding bridge, got {status:?}");
    };
    assert!((1..=10).contains(&gate) && dist < 12.0);

    let docked_seat = pilot.toggle_crane_dock(world.as_mut());
    assert!(docked_seat.is_some(), "toggle_crane_dock must auto-dock onto the boarding bridge");
    assert_eq!(pilot.crane_dock_status(world.as_ref()), CraneDockStatus::GateDocked(gate));

    let VehiclePilot::Driving(ref craft) = pilot else { panic!("pilot must remain seated") };
    let (station_id, docked_gate, outward) = craft.gate_docked().expect("craft must record GateDocked");
    assert_eq!(station_id, UnnOrbitalStationBlueprint::identity());
    assert_eq!(docked_gate, gate);
    let (local_door, local_out) = HatchAnchor::of(craft.assembly().blueprint());
    let world_door = craft.assembly().pose().world_point_at(local_door);
    let world_out = (craft.assembly().pose().hull_rotation() * local_out).normalize();
    assert!(
        world_out.dot(-outward) > 0.99,
        "rocket side hatch must face directly into the boarding bridge"
    );
    assert!(
        (world_door.y - station_center.y).abs() < 0.05,
        "rocket cockpit floor at hatch ({}) must align flush with boarding bridge floor ({})",
        world_door.y,
        station_center.y
    );

    let undocked_seat = pilot.toggle_crane_dock(world.as_mut());
    assert!(undocked_seat.is_some(), "pressing dock again must undock cleanly");
    assert!(matches!(
        pilot.crane_dock_status(world.as_ref()),
        CraneDockStatus::GateInRange(_, _)
    ));
}

#[test]
fn eva_astronaut_and_approaching_craft_hover_weightlessly_beside_leo_station() {
    use shipyard::McrnDartBlueprint;
    use crate::avatar::{AvatarMotor, AvatarOptics, PlanetaryAvatar, SatchelPort};
    use crate::controls::{KeyboardControls, LocomotionTarget};
    use crate::flight::SurfaceFlight;
    use crate::zero_g_flight::ZeroGFlight;

    struct IdleKeys;
    impl KeyboardControls for IdleKeys {
        fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, _target: &mut dyn LocomotionTarget) {}
    }

    let props = SolarProportions::true_scale(64);
    let mut world = CelestialSystem::barren_heliosphere(props, 1.0);
    let station_center = CelestialSystem::leo_station_center(props.earth_blocks());
    let eva_spawn = station_center + Vec3::new(0.0, 4.0, -28.0);

    let mut eva = PlanetaryAvatar::with_flight(
        eva_spawn,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let mut manifest = eva.snapshot_manifest();
    manifest.credit_code(world::EVA_JETPACK_CODE, 1);
    assert!(manifest.equip_suit_code(world::EVA_JETPACK_CODE));
    eva.commit_manifest(manifest);

    let craft_bp = McrnDartBlueprint::new().craft();
    let craft_id = craft_bp.identity();
    let craft_origin = station_center + Vec3::new(0.0, 0.0, -24.0);
    let craft_pose = CraftPose::parked(craft_origin, Quat::IDENTITY, Vec3::Z);
    assert!(world.park_moving_vehicle(
        VehicleAssembly::from_blueprint(craft_bp, craft_pose),
        Vec3::ZERO,
        Vec3::ZERO,
        Vec3::ZERO,
    ));

    let start_eye = eva.sight_cone().gaze(|eye, _| eye);
    for _ in 0..500 {
        let _ = world.step_surface(0.02);
        eva.step_motion(0.02, &IdleKeys, world.as_ref());
    }
    let end_eye = eva.sight_cone().gaze(|eye, _| eye);
    assert!(
        (end_eye - start_eye).length() < 1e-3,
        "EVA astronaut beside UNN LEO-01 must hover for 10s without falling toward Earth (start={start_eye:?}, end={end_eye:?})"
    );
    let (end_pose, _, end_vel) = world.resolve_deck_dynamics(craft_id).expect("approaching dart live");
    assert!(
        (end_pose.origin() - craft_origin).length() < 1e-3 && end_vel.length() < 1e-3,
        "Approaching spacecraft near UNN LEO-01 must remain weightless in station free-fall zone (origin={:?}, vel={end_vel:?})",
        end_pose.origin()
    );
}

#[test]
fn mag_boots_auto_step_up_one_block_from_boarding_bridge_onto_station_concourse() {
    use winit::keyboard::KeyCode;
    use crate::avatar::{Avatar as _, AvatarMotor, AvatarOptics, PlanetaryAvatar, SatchelPort};
    use crate::controls::{InputTrigger, KeyboardControls, LocomotionTarget};
    use crate::flight::SurfaceFlight;
    use crate::zero_g_flight::ZeroGFlight;

    struct WalkNorthKeys;
    impl KeyboardControls for WalkNorthKeys {
        fn drive_locomotion(&self, _fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
            target.travel(Vec3::NEG_Z);
        }
    }

    let props = SolarProportions::true_scale(64);
    let world = CelestialSystem::barren_heliosphere(props, 1.0);
    let station = CelestialSystem::leo_station_center(props.earth_blocks());
    // Standing on Boarding Bridge 08 roof (top y = station.y + 2.5, z = 2.5), walking toward Concourse roof (top y = station.y + 3.0, z <= 1.5).
    let bridge_start = station + Vec3::new(0.0, 3.5, 2.5);
    let mut eva = PlanetaryAvatar::with_flight(
        bridge_start,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let mut manifest = eva.snapshot_manifest();
    manifest.credit_code(world::MAG_BOOTS_CODE, 1);
    assert!(manifest.equip_suit_code(world::MAG_BOOTS_CODE));
    eva.commit_manifest(manifest);
    assert!(eva.dispatch_trigger(InputTrigger::Key(KeyCode::KeyB)));

    for _ in 0..80 {
        eva.step_motion(0.02, &WalkNorthKeys, world.as_ref());
    }
    let end_eye = eva.sight_cone().gaze(|eye, _| eye);
    assert!(
        end_eye.z < station.z + 1.4,
        "Walking with Mag-Boots must climb the 1-block Boarding Bridge step onto the concourse (end_eye={end_eye:?}, station={station:?})"
    );
    assert!(
        end_eye.y < station.y + 5.2,
        "Mag-Boots step-up must stay latched on the concourse roof instead of floating away (end_eye={end_eye:?}, station={station:?})"
    );
}
