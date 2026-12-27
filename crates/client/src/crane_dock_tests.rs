use glam::{Quat, Vec3};
use shipyard::UnnAscentPodBlueprint;
use winit::keyboard::KeyCode;
use world::{
    BiomedCubeWorld, BlockMedium, BlockMold, CardinalTurn, CraftPose, DeskControlCue, MeshTarget,
    MoldArchetype, PlanetaryWorld, Quad, VehicleAssembly, VesselSink, WorldEarthworks,
};
use crate::avatar::{Avatar, AvatarMotor, CockpitBoardingTrial, HandGesture};
use crate::controls::KeyMotion;
use crate::surface::DisplayFrame;

struct HudZoneProbe {
    bottom_left_quads: usize,
    visor_cue_quads: usize,
}

impl HudZoneProbe {
    const fn empty() -> Self {
        Self { bottom_left_quads: 0, visor_cue_quads: 0 }
    }
}

impl MeshTarget for HudZoneProbe {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, _, v2, _, _, _| {
            let c = (v0 + v2) * 0.5;
            if c.x < -0.20 && c.y < -0.90 {
                self.bottom_left_quads += 1;
            }
            if c.x > 0.04 && c.y > 0.04 {
                self.visor_cue_quads += 1;
            }
        });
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
        fn receive_vessel(&mut self, _: &world::CraftBlueprint, _: CraftPose) {
            self.0 += 1;
        }
    }
    let mut tally = Tally(0);
    world.present_vessels(&mut tally);
    tally.0
}

fn deploy_crane_at(world: &mut dyn PlanetaryWorld, x: f32, z: f32) -> Vec3 {
    let spot = world.constrain_to_surface(Vec3::new(x, 32.0, z), 0.0);
    let rig_mold = BlockMold::with_medium(MoldArchetype::FullCube, CardinalTurn::Forward, BlockMedium::CantileverRig);
    assert!(world.place_molded_surface_block(spot + Vec3::Y * 1.62, Vec3::NEG_Y, spot + Vec3::X * 2.5, rig_mold));
    spot
}

#[test]
fn clamped_rocket_blocks_engine_ignition_until_manual_undock() {
    let mut world = BiomedCubeWorld::barren(64);
    let mast_spot = deploy_crane_at(&mut world, 0.25, 0.25);
    let pod = UnnAscentPodBlueprint::new().craft();
    assert!(world.build_rig_blueprint(mast_spot + Vec3::Y * 1.62, Vec3::NEG_Y, &pod));
    let expected = rig_craft_parts(&world);
    assert!(expected > 200);

    let trial = CockpitBoardingTrial::for_cube_blocks(64);
    let mut pilot = trial.board_console(&mut world);
    pilot.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world);

    // Boarding a crane-clamped rocket must NOT detach it and must REFUSE engine ignition!
    assert_eq!(rig_craft_parts(&world), expected, "Boarding clamped rocket must keep craft attached to crane");
    assert!(
        !pilot.press_world_key(KeyCode::KeyX, &mut world),
        "Engine ignition [X] must be blocked while rocket is still clamped to crane"
    );

    // Bottom-left Rocket-Cam shortcut must show [K] UNDOCK CRANE while clamped!
    let mut clamped_hud = HudZoneProbe::empty();
    pilot.emit_reticle_for_frame(DisplayFrame::hd(), &mut clamped_hud);
    assert!(clamped_hud.bottom_left_quads > 20, "Bottom-left HUD must render [K] UNDOCK CRANE shortcut");

    // Exiting cockpit without undocking keeps rocket intact on the crane!
    assert!(HandGesture::RightTap.perform(&mut pilot, &mut world));
    assert_eq!(rig_craft_parts(&world), expected, "Exiting clamped cockpit must leave rocket on crane");

    // Re-enter cockpit, manually undock via [K], and NOW [X] must ignite the engine!
    assert!(HandGesture::RightTap.perform(&mut pilot, &mut world));
    assert!(pilot.press_world_key(KeyCode::KeyK, &mut world), "[K] must manually undock rocket from crane");
    assert_eq!(rig_craft_parts(&world), 0, "Crane must be empty after manual [K] undock");
    assert!(
        pilot.press_world_key(KeyCode::KeyX, &mut world),
        "Engine ignition [X] must succeed once rocket is manually undocked"
    );
}

#[test]
fn rocket_cam_bottom_left_shortcut_docks_only_within_realistic_radius() {
    let mut world = BiomedCubeWorld::barren(64);
    let mast_spot = deploy_crane_at(&mut world, 0.25, 0.25);
    let pod = UnnAscentPodBlueprint::new().craft();

    // 1. Out of range (14.0m > 8.5m): no shortcut and [K] must refuse docking!
    let far_pad = world.constrain_to_surface(Vec3::new(14.25, 32.0, 0.25), 0.0) - Vec3::Y;
    assert!(world.park_vehicle(VehicleAssembly::from_blueprint(
        pod.clone(),
        CraftPose::parked(far_pad, Quat::IDENTITY, Vec3::NEG_Z),
    )));
    assert!(world.nearby_vacant_crane(far_pad).is_none(), "14m away must exceed realistic crane dock radius");
    let trial = CockpitBoardingTrial::for_cube_blocks(64);
    let mut far_pilot = trial.board_console(&mut world);
    far_pilot.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world);
    let mut far_hud = HudZoneProbe::empty();
    far_pilot.emit_reticle_for_frame(DisplayFrame::hd(), &mut far_hud);
    assert_eq!(far_hud.bottom_left_quads, 0, "Out-of-range rocket must not show bottom-left dock shortcut");
    assert!(!far_pilot.press_world_key(KeyCode::KeyK, &mut world), "[K] must refuse docking outside realistic radius");
    assert_eq!(rig_craft_parts(&world), 0);

    // 2. Within realistic radius (5.5m <= 8.5m): bottom-left shortcut appears and [K] docks cleanly!
    let mut world_near = BiomedCubeWorld::barren(64);
    let _ = deploy_crane_at(&mut world_near, mast_spot.x, mast_spot.z);
    let near_pad = world_near.constrain_to_surface(Vec3::new(mast_spot.x + 5.5, 32.0, mast_spot.z), 0.0) - Vec3::Y;
    assert!(world_near.park_vehicle(VehicleAssembly::from_blueprint(
        pod,
        CraftPose::parked(near_pad, Quat::IDENTITY, Vec3::NEG_Z),
    )));
    assert!(world_near.nearby_vacant_crane(near_pad).is_some_and(|d| (d - 5.5).abs() < 0.25));
    let mut near_pilot = trial.board_console(&mut world_near);
    near_pilot.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world_near);
    let mut near_hud = HudZoneProbe::empty();
    near_pilot.emit_reticle_for_frame(DisplayFrame::hd(), &mut near_hud);
    assert!(near_hud.bottom_left_quads > 20, "In-range rocket must show bottom-left [K] DOCK CRANE shortcut");
    assert!(near_pilot.press_world_key(KeyCode::KeyK, &mut world_near), "[K] must dock rocket onto nearby free crane");
    assert!(rig_craft_parts(&world_near) > 200, "Crane must hold the docked rocket");
    assert!(!near_pilot.press_world_key(KeyCode::KeyX, &mut world_near), "Engine must lock immediately after re-docking");
}

#[test]
fn crane_desk_button_toggles_dock_and_helmet_display_labels_aimed_controls() {
    let mut world = BiomedCubeWorld::barren(64);
    let spot = deploy_crane_at(&mut world, 0.25, 0.25);
    let pod = UnnAscentPodBlueprint::new().craft();
    let near_pad = world.constrain_to_surface(Vec3::new(spot.x + 5.5, 32.0, spot.z), 0.0);
    assert!(world.park_vehicle(VehicleAssembly::from_blueprint(
        pod,
        CraftPose::parked(near_pad, Quat::IDENTITY, Vec3::X),
    )));

    let op_eye = Vec3::new(spot.x, spot.y + 1.12, spot.z - 1.90);
    let hoist_dir = (Vec3::new(spot.x - 0.20, spot.y + 1.12, spot.z - 0.855) - op_eye).normalize();
    let reach_dir = (Vec3::new(spot.x, spot.y + 1.12, spot.z - 0.855) - op_eye).normalize();
    let slew_dir = (Vec3::new(spot.x + 0.20, spot.y + 1.12, spot.z - 0.855) - op_eye).normalize();
    let button_dir = (Vec3::new(spot.x, spot.y + 0.96, spot.z - 0.975) - op_eye).normalize();

    assert_eq!(world.aimed_rig_control(op_eye, hoist_dir), Some(DeskControlCue::HoistStick));
    assert_eq!(world.aimed_rig_control(op_eye, reach_dir), Some(DeskControlCue::ReachStick));
    assert_eq!(world.aimed_rig_control(op_eye, slew_dir), Some(DeskControlCue::SlewStick));
    assert_eq!(world.aimed_rig_control(op_eye, button_dir), Some(DeskControlCue::MagLockDock));

    // Helmet display must render the aimed control label when operator aims at the desk button!
    let mut op = CockpitBoardingTrial::for_cube_blocks(64).spawn_pilot(Vec3::new(spot.x, spot.y + 1.0, spot.z - 1.90));
    op.rotate_degrees(180.0, 26.0);
    for _ in 0..42 {
        op.step_motion(1.0 / 60.0, &KeyMotion::idle(), &world);
    }
    let mut visor = HudZoneProbe::empty();
    op.emit_reticle_for_frame(DisplayFrame::hd(), &mut visor);
    assert!(visor.visor_cue_quads > 15, "Helmet display must render label for aimed desk joystick/button");

    // Clicking the desk Mag-Lock button docks the nearby parked rocket onto the crane!
    assert!(world.toggle_rig_clamp(op_eye, button_dir).altered());
    assert!(rig_craft_parts(&world) > 200, "Mag-Lock button must dock parked rocket within realistic radius");
    assert_eq!(vessel_count(&world), 1, "Docked rocket must appear exactly once (on crane, not duplicated on ground)");
    assert_eq!(world.aimed_rig_control(op_eye, button_dir), Some(DeskControlCue::MagLockUndock));

    // Clicking the desk Mag-Lock button again undocks it cleanly back onto the ground!
    assert!(world.toggle_rig_clamp(op_eye, button_dir).altered());
    assert_eq!(rig_craft_parts(&world), 0, "Mag-Lock button must undock clamped rocket onto launchpad");
    assert_eq!(vessel_count(&world), 1, "Undocked rocket must stand cleanly on ground");
    assert_eq!(world.aimed_rig_control(op_eye, button_dir), Some(DeskControlCue::MagLockDock));
}

#[test]
fn crane_desk_callout_sticks_to_joystick_releases_past_radius_and_switches_on_next_control() {
    use crate::menu::DeskAimReadout;

    let mut world = BiomedCubeWorld::barren(64);
    let spot = deploy_crane_at(&mut world, 0.25, 0.25);
    let op_eye = Vec3::new(spot.x, spot.y + 1.12, spot.z - 1.90);
    let hoist_dir = (Vec3::new(spot.x - 0.20, spot.y + 1.12, spot.z - 0.855) - op_eye).normalize();
    let reach_dir = (Vec3::new(spot.x, spot.y + 1.12, spot.z - 0.855) - op_eye).normalize();
    let button_dir = (Vec3::new(spot.x, spot.y + 0.96, spot.z - 0.975) - op_eye).normalize();

    // 1. Aiming at HoistStick latches onto its 3D world anchor and settles animation phase to 1.0.
    let mut latched = DeskAimReadout::Absent.reconcile(op_eye, hoist_dir, &world);
    for _ in 0..8 {
        latched = latched.advanced(0.10);
    }
    let DeskAimReadout::Latched { cue, anchor: hoist_anchor, phase } = latched else {
        panic!("Expected HoistStick to latch onto its 3D anchor");
    };
    assert_eq!(cue, DeskControlCue::HoistStick);
    assert!((phase - 1.0).abs() < 1e-4, "Settled lock-on animation must reach full phase");

    // 2. Looking ~10° away from HoistStick into empty air keeps the callout glued to HoistStick!
    let slightly_away = (Quat::from_rotation_y(-10.0_f32.to_radians()) * hoist_dir).normalize();
    assert_eq!(world.aimed_rig_control(op_eye, slightly_away), None, "Crosshair must be off the joystick");
    let sticky = latched.reconcile(op_eye, slightly_away, &world);
    assert_eq!(sticky, DeskAimReadout::Latched { cue: DeskControlCue::HoistStick, anchor: hoist_anchor, phase: 1.0 });

    // 3. Moving crosshair onto ReachStick immediately switches and restarts the expanding box animation!
    let switched = sticky.reconcile(op_eye, reach_dir, &world);
    let DeskAimReadout::Latched { cue: reach_cue, anchor: reach_anchor, phase: switch_phase } = switched else {
        panic!("Expected callout to switch immediately to ReachStick");
    };
    assert_eq!(reach_cue, DeskControlCue::ReachStick);
    assert!(switch_phase < 0.10, "Switching to another joystick must restart the expanding box animation");
    assert!(reach_anchor.distance(hoist_anchor) > 0.15, "ReachStick anchor must sit on the center stick");

    // 4. Moving crosshair onto the Mag-Lock button immediately switches again!
    let mut on_button = switched.reconcile(op_eye, button_dir, &world);
    for _ in 0..8 {
        on_button = on_button.advanced(0.10);
    }
    assert!(matches!(on_button, DeskAimReadout::Latched { cue: DeskControlCue::MagLockNoTarget, .. }));

    // 5. Turning far away past the release radius (~28°) smoothly shrinks the box back down and hides cleanly!
    let far_away = (Quat::from_rotation_y(28.0_f32.to_radians()) * button_dir).normalize();
    let retracting = on_button.reconcile(op_eye, far_away, &world);
    assert!(matches!(retracting, DeskAimReadout::Retracting { .. }), "Leaving release radius must retract smoothly");
    assert_eq!(retracting.advanced(0.10).advanced(0.10).advanced(0.10), DeskAimReadout::Absent);
}
