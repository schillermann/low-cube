use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BlockMedium, BlockMold, CelestialSystem, LunarWorld};
use crate::attire::EvaAttire;
use crate::avatar::{Avatar as _, AvatarMotor as _, AvatarOptics as _, HandGesture, PlanetaryAvatar};
use crate::black_box::PresenceProbe;
use crate::controls::{ActionBindings, KeyMotion, KeyboardControls};
use crate::flight::SurfaceFlight;
use crate::zero_g_flight::ZeroGFlight;

fn avatar_pos(avatar: &dyn crate::avatar::Avatar) -> Vec3 {
    let mut probe = PresenceProbe::at_origin();
    avatar.report_presence(&mut probe);
    probe.position()
}

#[test]
fn test_nose_first_moon_impact_keeps_rocket_and_pilot_outside_moon_and_settles_upright() {
    let moon = CelestialSystem::moon_center(32);
    let cam_pos = |a: &PlanetaryAvatar| a.view_projection_matrix(1.0).inverse().project_point3(Vec3::ZERO);
    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
    let (av, crane_dir) = (Vec3::new(0.25, g0, 1.75), Vec3::new(0.0, -0.8, -0.6).normalize());
    for med in [BlockMedium::CantileverRig, BlockMedium::RocketNozzle] {
        assert!(world.place_molded_surface_block(
            Vec3::new(0.25, g0 + 1.5, 1.25),
            crane_dir,
            av,
            BlockMold::cube().in_medium(med),
        ));
    }
    assert!(world.adjust_rig(Vec3::new(0.25, g0 + 1.5, 1.25), crane_dir, -1, false));
    for (eye, dir, mold) in [
        (Vec3::new(1.25, g0 + 2.40, 0.25), Vec3::NEG_Y, BlockMold::cube().in_medium(BlockMedium::FlightConsole)),
        (Vec3::new(1.25, g0 + 1.75, 0.75), Vec3::NEG_Z, BlockMold::cube().in_medium(BlockMedium::PlanedPlanks)),
        (Vec3::new(1.25, g0 + 1.75, 1.25), Vec3::NEG_Z, BlockMold::cube().next_form().in_medium(BlockMedium::RocketNozzle)),
        (Vec3::new(1.25, g0 + 1.75, 1.75), Vec3::NEG_Z, BlockMold::cube().in_medium(BlockMedium::RocketCamera)),
    ] {
        assert!(world.place_molded_surface_block(eye, dir, av, mold));
    }
    let spawn = world.constrain_to_surface(Vec3::new(1.75, 22.0, 0.75), 1.0);
    let mut pilot = PlanetaryAvatar::with_attire_and_bindings(
        spawn,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
        EvaAttire::astronaut(),
        ActionBindings::seeded(),
    );
    pilot.rotate_degrees(-90.0, 10.0);
    assert!(HandGesture::Sit.perform(&mut pilot, world.as_mut()));
    assert!(pilot.use_right_hand(world.as_mut()));
    assert!(pilot.dispatch_trigger(crate::controls::InputTrigger::Key(KeyCode::KeyX)));
    let (mut burn, idle) = (KeyMotion::idle(), KeyMotion::idle());
    for _ in 0..120 {
        pilot.step_motion(1.0 / 60.0, &idle, world.as_ref());
    }
    burn.register_key(KeyCode::KeyW, true);
    let mut touched = false;
    for tick in 0..1300 {
        let rel = avatar_pos(&pilot) - moon;
        if rel.abs().max_element() <= LunarWorld::HALF_SIZE + 4.0 {
            if !touched {
                let _ = pilot.dispatch_trigger(crate::controls::InputTrigger::Key(KeyCode::KeyX));
                touched = true;
            }
        }
        if touched || tick >= 1090 {
            if tick == 1090 {
                let _ = pilot.dispatch_trigger(crate::controls::InputTrigger::Key(KeyCode::KeyX));
            }
            pilot.step_motion(1.0 / 120.0, &idle, world.as_ref());
        } else {
            let inv = pilot.view_projection_matrix(1.0).inverse();
            let eye = inv.project_point3(Vec3::ZERO);
            let fwd = (inv.project_point3(Vec3::new(0.0, 0.0, 0.5)) - eye).normalize();
            let to_moon = (moon - eye).normalize();
            let pitch_err = to_moon.z - fwd.z;
            let stick = crate::controls::MouseStick::new(0.0, (-pitch_err * 6.0).clamp(-1.0, 1.0));
            let guided = crate::controls::MouseFlightControls::new(&burn, stick);
            pilot.step_motion(1.0 / 120.0, &guided, world.as_ref());
        }
        let (rel_av, rel_cam) = (avatar_pos(&pilot) - moon, cam_pos(&pilot) - moon);
        assert!(
            rel_av.abs().max_element() >= LunarWorld::HALF_SIZE - 0.5
                && rel_cam.abs().max_element() >= LunarWorld::HALF_SIZE - 0.5,
            "Rocket and camera must never enter Moon interior: av={rel_av:?} cam={rel_cam:?}"
        );
    }
    let rel_end = avatar_pos(&pilot) - moon;
    assert!(
        rel_end.abs().max_element() <= LunarWorld::HALF_SIZE + 3.0,
        "Rocket must settle cleanly on the Moon surface, got rel={rel_end:?}"
    );
}

#[test]
fn test_rocket_camera_cycles_three_aerospace_modes_and_rejects_compact_field_camera_on_rocket() {
    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
    let (av, crane_dir) = (Vec3::new(0.25, g0, 1.75), Vec3::new(0.0, -0.8, -0.6).normalize());
    for med in [BlockMedium::CantileverRig, BlockMedium::RocketNozzle] {
        assert!(world.place_molded_surface_block(Vec3::new(0.25, g0 + 1.5, 1.25), crane_dir, av, BlockMold::cube().in_medium(med)));
    }
    assert!(world.adjust_rig(Vec3::new(0.25, g0 + 1.5, 1.25), crane_dir, -1, false));
    for (eye, dir, mold) in [
        (Vec3::new(1.25, g0 + 2.40, 0.25), Vec3::NEG_Y, BlockMold::cube().turn_clockwise().in_medium(BlockMedium::FlightConsole)),
        (Vec3::new(1.25, g0 + 1.75, 0.75), Vec3::NEG_Z, BlockMold::cube().in_medium(BlockMedium::PlanedPlanks)),
        (Vec3::new(1.25, g0 + 1.75, 1.25), Vec3::NEG_Z, BlockMold::cube().in_medium(BlockMedium::FieldCamera)),
    ] {
        assert!(world.place_molded_surface_block(eye, dir, av, mold));
    }
    let spawn = world.constrain_to_surface(Vec3::new(1.75, 22.0, 0.75), 1.0);
    let mut pilot = PlanetaryAvatar::with_attire_and_bindings(
        spawn,
        Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
        EvaAttire::astronaut(),
        ActionBindings::seeded(),
    );
    pilot.rotate_degrees(-90.0, 10.0);
    assert!(HandGesture::Sit.perform(&mut pilot, world.as_mut()));
    assert!(pilot.use_right_hand(world.as_mut()));
    let inv = pilot.view_projection_matrix(1.0).inverse();
    let eye = inv.project_point3(Vec3::ZERO);
    let dir = (inv.project_point3(Vec3::new(0.0, 0.0, 0.5)) - eye).normalize();
    assert!(dir.y.abs() < 0.4, "Compact FieldCamera must not act as rocket nose camera, got {dir:?}");

    let mold0 = BlockMold::cube().in_medium(BlockMedium::RocketCamera);
    let mold1 = mold0.next_form();
    let mold2 = mold1.next_form();
    let mold3 = mold2.next_form();
    let mold4 = mold3.next_form();
    let mold5 = mold4.next_form();
    assert_eq!(mold5.next_form(), mold0);
    assert!(!mold0.wall_mounted_pod() && !mold1.wall_mounted_pod() && mold2.wall_mounted_pod());
    assert!(!mold3.wall_mounted_pod() && !mold4.wall_mounted_pod() && mold5.wall_mounted_pod());
    assert_eq!(mold3.mounted_on_underside(), mold4);
}

#[test]
fn test_rocket_without_rocket_camera_blocks_cam_views_and_single_nose_cam_omits_belly_view() {
    for with_nose_cam in [false, true] {
        let mut world = CelestialSystem::barren_authoritative(32, 1.0);
        let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
        let (av, crane_dir) = (Vec3::new(0.25, g0, 1.75), Vec3::new(0.0, -0.8, -0.6).normalize());
        for med in [BlockMedium::CantileverRig, BlockMedium::RocketNozzle] {
            assert!(world.place_molded_surface_block(Vec3::new(0.25, g0 + 1.5, 1.25), crane_dir, av, BlockMold::cube().in_medium(med)));
        }
        assert!(world.adjust_rig(Vec3::new(0.25, g0 + 1.5, 1.25), crane_dir, -1, false));
        assert!(world.place_molded_surface_block(
            Vec3::new(1.25, g0 + 2.40, 0.25),
            Vec3::NEG_Y,
            av,
            BlockMold::cube().turn_clockwise().in_medium(BlockMedium::FlightConsole),
        ));
        assert!(world.place_molded_surface_block(
            Vec3::new(1.25, g0 + 1.75, 0.75),
            Vec3::NEG_Z,
            av,
            BlockMold::cube().in_medium(BlockMedium::TitaniumHull),
        ));
        if with_nose_cam {
            assert!(world.place_molded_surface_block(
                Vec3::new(1.25, g0 + 1.75, 1.25),
                Vec3::NEG_Z,
                av,
                BlockMold::cube().in_medium(BlockMedium::RocketCamera),
            ));
        }
        let spawn = world.constrain_to_surface(Vec3::new(1.75, 22.0, 0.75), 1.0);
        let mut pilot = PlanetaryAvatar::with_attire_and_bindings(
            spawn,
            Box::new(ZeroGFlight::wrapping(SurfaceFlight::calibrated(0.522, 9.81, 1.0))),
            EvaAttire::astronaut(),
            ActionBindings::seeded(),
        );
        pilot.rotate_degrees(-90.0, 10.0);
        assert!(HandGesture::Sit.perform(&mut pilot, world.as_mut()));
        assert!(pilot.use_right_hand(world.as_mut()));

        let mut previews = Vec::new();
        let active = pilot.collect_camera_previews(1.62, &mut previews);
        if with_nose_cam {
            assert_eq!(active, 1, "Rocket with 1 NoseCone RocketCamera must engage CAM 1");
            assert_eq!(previews.len(), 1, "Single NoseCone RocketCamera must not synthesize a phantom Belly cam");
        } else {
            assert_eq!(active, 0, "Rocket without RocketCamera must remain in cockpit view");
            assert!(previews.is_empty(), "Rocket without RocketCamera must expose 0 camera views");
            let _ = pilot.dispatch_trigger(crate::controls::InputTrigger::WheelDown);
            let _ = pilot.dispatch_trigger(crate::controls::InputTrigger::WheelUp);
            previews.clear();
            assert_eq!(pilot.collect_camera_previews(1.62, &mut previews), 0, "Scrolling without RocketCamera must stay in cockpit view");
            assert!(previews.is_empty() && pilot.cockpit_screen().is_none());
        }
    }
}
