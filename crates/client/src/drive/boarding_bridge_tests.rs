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
