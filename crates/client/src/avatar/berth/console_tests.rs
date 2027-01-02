use glam::{Mat4, Quat, Vec3};
use shipyard::McrnDartBlueprint;
use world::{BiomedCubeWorld, CraftPose, MeshTarget, Quad, VehicleAssembly};
use crate::controls::ActionBindings;
use crate::drive::VehiclePilot;
use crate::lens::PerspectiveLens;
use crate::orientation::{MouseLook, SensitivityLook};
use crate::posture::AvatarPosture;
use crate::surface::DisplayFrame;
use super::super::sight::AvatarSight;
use super::console::CockpitConsole;

struct LayerProbe {
    trailing_vignette: usize,
}

impl MeshTarget for LayerProbe {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| g < 0.0) {
            self.trailing_vignette += 1;
        } else {
            self.trailing_vignette = 0;
        }
    }
}

#[test]
fn rocket_hud_emits_high_g_tunnel_vision_and_perish_blackout_above_all_hud_layers() {
    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let dart = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(Vec3::new(0.0, 20.0, 0.0), glam::Quat::IDENTITY, Vec3::Z);
    let assembly = VehicleAssembly::from_blueprint(dart, pose);
    let mut pilot = VehiclePilot::Pedestrian;
    pilot.mount_with_momentum(assembly, Vec3::Y * 50.0, Vec3::ZERO, &world);
    let console = CockpitConsole::cockpit();
    let look = SensitivityLook::calibrated(Box::new(MouseLook::idle()));
    let sight = AvatarSight::new(Quat::IDENTITY, Quat::IDENTITY, look, PerspectiveLens::human_eye());
    let bindings = ActionBindings::seeded();

    let mut strained = AvatarPosture::crouching();
    for _ in 0..40 {
        strained = strained.sustain_high_g(16.5, 13.5, 0.05);
    }
    let suit = crate::menu::SuitTelemetry::new(
        crate::menu::SuitBootsState::Off,
        true,
        crate::attire::DrillBit::RegolithBit,
    );
    let mut high_g_probe = LayerProbe { trailing_vignette: 0 };
    console.emit_hud(&pilot, strained, suit, &sight, &bindings, Mat4::IDENTITY, DisplayFrame::hd(), &mut high_g_probe);
    assert!(high_g_probe.trailing_vignette >= 224, "High-G tunnel vision must render above all rocket HUD layers");

    let (perished, _) = AvatarPosture::crouching().perish().advance_perish(1.2);
    let mut perish_probe = LayerProbe { trailing_vignette: 0 };
    console.emit_hud(&pilot, perished, suit, &sight, &bindings, Mat4::IDENTITY, DisplayFrame::hd(), &mut perish_probe);
    assert!(perish_probe.trailing_vignette >= 320, "Cardiac blackout must render above all rocket HUD layers");
}

#[test]
fn rebinding_engine_and_gear_updates_cockpit_triggers_avionics_badges_and_tablet() {
    use winit::keyboard::KeyCode;
    use crate::controls::{BindingProfile, ControlAction, FileBindings, InputTrigger};
    use crate::drive::EngineIgnition;
    use crate::menu::{AvionicsShortcuts, SlateContext};

    let custom = ActionBindings::seeded()
        .with_key_binding(ControlAction::EnginePower, KeyCode::KeyZ)
        .with_key_binding(ControlAction::LandingGear, KeyCode::KeyK);

    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let pose = CraftPose::parked(Vec3::new(0.0, 20.0, 0.0), glam::Quat::IDENTITY, Vec3::Z);
    let assembly = VehicleAssembly::from_blueprint(McrnDartBlueprint::new().craft(), pose);
    let mut pilot = VehiclePilot::Pedestrian;
    pilot.mount_with_momentum(assembly, Vec3::ZERO, Vec3::ZERO, &world);
    let mut console = CockpitConsole::cockpit();

    assert_eq!(pilot.engine_ignition(), EngineIgnition::Offline);
    assert!(!console.handle_trigger(&mut pilot, InputTrigger::Key(KeyCode::KeyX), &custom));
    assert_eq!(pilot.engine_ignition(), EngineIgnition::Offline);
    assert!(console.handle_trigger(&mut pilot, InputTrigger::Key(KeyCode::KeyZ), &custom));
    assert!(matches!(pilot.engine_ignition(), EngineIgnition::Booting(_)));
    assert!(console.handle_trigger(&mut pilot, InputTrigger::Key(KeyCode::KeyK), &custom));

    let badges = AvionicsShortcuts::from_bindings(&custom).transfer(|fc, eng, gear, optic| (fc, eng, gear, optic));
    assert_eq!(badges, ("T", "Z", "K", "MMB"));

    let rows = SlateContext::Spacecraft.shortcut_rows(&custom);
    assert!(rows.iter().any(|(l, k)| *l == "ENGINE ON/OFF" && k == "Z"));
    assert!(rows.iter().any(|(l, k)| *l == "LANDING GEAR" && k == "K"));

    let path = std::env::temp_dir().join("test_rebind_engine_power.toml");
    let _ = std::fs::remove_file(&path);
    let profile = FileBindings::new(path.to_string_lossy().to_string());
    profile.save(&custom);
    let loaded = profile.load_or_seeded();
    assert_eq!(loaded.trigger_for(ControlAction::EnginePower), InputTrigger::Key(KeyCode::KeyZ));
    assert_eq!(loaded.trigger_for(ControlAction::LandingGear), InputTrigger::Key(KeyCode::KeyK));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn entering_world_triggers_visor_status_panel_boot_animation() {
    use crate::avatar::{Avatar as _, AvatarMotor as _, PlanetaryAvatar};
    use crate::controls::KeyMotion;

    struct CountTarget(usize);
    impl MeshTarget for CountTarget {
        fn push_quad(&mut self, _: Quad) { self.0 += 1; }
    }

    let mut world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let mut avatar = PlanetaryAvatar::at(Vec3::new(0.0, 12.0, 0.0));
    avatar.land_on_world(&mut world);

    let mut early = CountTarget(0);
    avatar.emit_reticle_for_frame(DisplayFrame::hd(), &mut early);

    let idle = KeyMotion::idle();
    for _ in 0..90 {
        avatar.step_motion(1.0 / 60.0, &idle, &world);
    }
    let mut settled = CountTarget(0);
    avatar.emit_reticle_for_frame(DisplayFrame::hd(), &mut settled);
    assert!(
        settled.0 > early.0 + 40,
        "Landing in a world must animate EVA status panel from corner brackets ({}) into settled readout ({})",
        early.0,
        settled.0
    );
}

fn dart_pilot(world: &dyn world::PlanetaryWorld, velocity: Vec3) -> (VehiclePilot, u8, u8) {
    use world::OpticMount;

    let pose = CraftPose::parked(Vec3::new(0.0, 20.0, 0.0), Quat::IDENTITY, Vec3::Z);
    let assembly = VehicleAssembly::from_blueprint(McrnDartBlueprint::new().craft(), pose);
    let mut pilot = VehiclePilot::Pedestrian;
    pilot.mount_with_momentum(assembly, velocity, Vec3::ZERO, world);
    let views = pilot.collected_views();
    let nose = views
        .iter()
        .position(|v| v.transfer(|_, _, _, m| m) == OpticMount::RocketNose)
        .expect("MCRN Dart must carry a nose camera") as u8
        + 1;
    let belly = views
        .iter()
        .position(|v| v.transfer(|_, _, _, m| m) == OpticMount::RocketBelly)
        .expect("MCRN Dart must carry a belly landing camera") as u8
        + 1;
    (pilot, nose, belly)
}

#[test]
fn retro_flip_switches_from_nose_to_belly_camera_in_flight() {
    use winit::keyboard::KeyCode;
    use crate::controls::InputTrigger;

    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let (mut pilot, nose, belly) = dart_pilot(&world, Vec3::Y * 50.0);
    let mut console = CockpitConsole::cockpit();
    console.select_channel(nose);

    assert!(console.handle_trigger(&mut pilot, InputTrigger::Key(KeyCode::KeyR), &ActionBindings::seeded()));
    assert_eq!(console.push_hull_camera_rays(&pilot, &mut Vec::new()), belly);
}

#[test]
fn cancelling_retro_flip_preserves_current_camera() {
    use winit::keyboard::KeyCode;
    use crate::controls::InputTrigger;

    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let (mut pilot, nose, _) = dart_pilot(&world, Vec3::Y * 50.0);
    let bindings = ActionBindings::seeded();
    let mut console = CockpitConsole::cockpit();

    assert!(console.handle_trigger(&mut pilot, InputTrigger::Key(KeyCode::KeyR), &bindings));
    console.select_channel(nose);
    assert!(console.handle_trigger(&mut pilot, InputTrigger::Key(KeyCode::KeyR), &bindings));
    assert_eq!(console.push_hull_camera_rays(&pilot, &mut Vec::new()), nose);
}

#[test]
fn cockpit_wheel_click_retro_flip_switches_to_belly_camera() {
    use crate::controls::InputTrigger;

    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let (mut pilot, _, belly) = dart_pilot(&world, Vec3::Y * 50.0);
    let mut console = CockpitConsole::cockpit();

    assert!(console.handle_trigger(&mut pilot, InputTrigger::WheelClick, &ActionBindings::seeded()));
    assert_eq!(console.push_hull_camera_rays(&pilot, &mut Vec::new()), belly);
}

#[test]
fn retro_flip_keeps_camera_when_stationary_or_engine_offline() {
    use winit::keyboard::KeyCode;
    use crate::controls::InputTrigger;

    let world = BiomedCubeWorld::barren_beveled(16, 1.0);
    let bindings = ActionBindings::seeded();
    let (mut parked, nose, _) = dart_pilot(&world, Vec3::ZERO);
    let mut console = CockpitConsole::cockpit();
    console.select_channel(nose);
    assert!(!console.handle_trigger(&mut parked, InputTrigger::Key(KeyCode::KeyR), &bindings));
    assert_eq!(console.push_hull_camera_rays(&parked, &mut Vec::new()), nose);

    let (mut coasting, nose, _) = dart_pilot(&world, Vec3::Y * 50.0);
    coasting.cutoff_engine();
    console.select_channel(nose);
    assert!(!console.handle_trigger(&mut coasting, InputTrigger::Key(KeyCode::KeyR), &bindings));
    assert_eq!(console.push_hull_camera_rays(&coasting, &mut Vec::new()), nose);
}

#[test]
fn free_vacuum_thrust_without_jetpack_triggers_top_right_visor_notice() {
    use crate::avatar::{AvatarMotor as _, PlanetaryAvatar, SatchelPort};
    use crate::controls::{KeyboardControls, LocomotionTarget};
    use crate::flight::SurfaceFlight;
    use crate::zero_g_flight::ZeroGFlight;

    struct ForwardKeys;
    impl KeyboardControls for ForwardKeys {
        fn drive_locomotion(&self, fwd: Vec3, _right: Vec3, target: &mut dyn LocomotionTarget) {
            target.travel(fwd);
        }
    }

    struct TopRightProbe(usize);
    impl MeshTarget for TopRightProbe {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, _, v2, _, _, _| {
                let c = (v0 + v2) * 0.5;
                if c.x > 0.30 && c.y > 0.70 {
                    self.0 += 1;
                }
            });
        }
    }

    let props = world::SolarProportions::true_scale(64);
    let world = world::CelestialSystem::barren_heliosphere(props, 1.0);
    let open_space = world::CelestialSystem::leo_station_center(64) + Vec3::new(0.0, 4.0, -28.0);
    let mut eva = PlanetaryAvatar::with_flight(
        open_space,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
    );
    let mut m = eva.snapshot_manifest();
    m.credit_code(world::EVA_JETPACK_CODE, 1);
    eva.commit_manifest(m);

    let mut before = TopRightProbe(0);
    eva.emit_reticle_for_frame(DisplayFrame::hd(), &mut before);
    assert_eq!(before.0, 0, "Top-right visor alert area must start clear");

    for _ in 0..25 {
        eva.step_motion(0.02, &ForwardKeys, world.as_ref());
    }
    let mut active = TopRightProbe(0);
    eva.emit_reticle_for_frame(DisplayFrame::hd(), &mut active);
    assert!(
        active.0 > 40,
        "Attempting to move in open space without equipped jetpack must fly in top-right visor alert (quads={})",
        active.0
    );

    let mut equipped = eva.snapshot_manifest();
    assert!(equipped.equip_suit_code(world::EVA_JETPACK_CODE));
    eva.commit_manifest(equipped);
    eva.step_motion(0.02, &ForwardKeys, world.as_ref());
    let mut cleared = TopRightProbe(0);
    eva.emit_reticle_for_frame(DisplayFrame::hd(), &mut cleared);
    assert_eq!(cleared.0, 0, "Equipping EVA jetpack must immediately clear the top-right alert");
}
