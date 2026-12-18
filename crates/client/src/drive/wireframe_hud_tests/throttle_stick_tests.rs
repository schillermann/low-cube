use glam::Vec3;
use winit::keyboard::KeyCode;
use world::{BlockMedium, BlockMold, CelestialSystem};
use crate::attire::EvaAttire;
use crate::avatar::{Avatar as _, AvatarMotor as _, HandGesture, PlanetaryAvatar};
use crate::controls::{
    ActionBindings, InputTrigger, KeyMotion, KeyboardControls, LocomotionTarget,
    MouseFlightControls, MouseStick,
};
use crate::flight::SurfaceFlight;
use crate::menu::{MouseStickOverlay, OpticOverlay, SilentOverlay};
use crate::zero_g_flight::ZeroGFlight;
use super::probe::WireHudProbe;

#[test]
fn test_mouse_stick_decorator_and_overlay_respond_to_deflection_and_deadzone() {
    let centered = MouseStick::centered();
    centered.transfer(|y, p| assert_eq!((y, p), (0.0, 0.0)));
    centered.nudged(25.0, -15.0).transfer(|y, p| assert_eq!((y, p), (0.0, 0.0)));

    let deflected = centered.nudged(260.0, -160.0);
    deflected.transfer(|y, p| assert!(y > 0.40 && p > 0.25));

    struct StickProbe(f32, f32);
    impl LocomotionTarget for StickProbe {
        fn travel(&mut self, _: Vec3) {}
        fn jump(&mut self) {}
        fn sneak(&mut self) {}
        fn sprint(&mut self) {}
        fn steer_stick(&mut self, yaw: f32, pitch: f32) {
            self.0 = yaw;
            self.1 = pitch;
        }
    }
    let mut target = StickProbe(0.0, 0.0);
    let idle = KeyMotion::idle();
    MouseFlightControls::new(&idle, deflected).drive_locomotion(Vec3::Y, Vec3::X, &mut target);
    assert!(target.0 > 0.40 && target.1 > 0.20);

    struct CountTarget(usize);
    impl world::MeshTarget for CountTarget {
        fn push_quad(&mut self, _: world::Quad) {
            self.0 += 1;
        }
    }
    let mut off = CountTarget(0);
    MouseStickOverlay::new(SilentOverlay, centered, 16.0 / 9.0).emit(&mut off);
    assert_eq!(off.0, 0);

    let mut on = CountTarget(0);
    MouseStickOverlay::new(SilentOverlay, deflected, 16.0 / 9.0).emit(&mut on);
    assert!(on.0 >= 18);
}

#[test]
fn test_ws_throttle_lever_holds_thrust_space_stays_silent_and_x_cuts_off() {
    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
    let av = Vec3::new(0.25, g0, 1.75);
    let crane_dir = Vec3::new(0.0, -0.8, -0.6).normalize();
    for med in [BlockMedium::CantileverRig, BlockMedium::RocketNozzle] {
        assert!(world.place_molded_surface_block(
            Vec3::new(0.25, g0 + 1.5, 1.25),
            crane_dir,
            av,
            BlockMold::cube().in_medium(med),
        ));
    }
    assert!(world.place_molded_surface_block(
        Vec3::new(1.25, g0 + 2.90, 0.25),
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
    assert!(world.place_molded_surface_block(
        Vec3::new(1.25, g0 + 1.75, 1.25),
        Vec3::NEG_Z,
        av,
        BlockMold::cube().in_medium(BlockMedium::RocketCamera),
    ));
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

    // Before pressing X, engine is Offline: W and mouse deflection in cam view must keep nozzles silent
    let mut throttle_up = KeyMotion::idle();
    throttle_up.register_key(KeyCode::KeyW, true);
    pilot.rotate_degrees(120.0, 60.0);
    for _ in 0..20 {
        pilot.step_motion(1.0 / 60.0, &throttle_up, world.as_ref());
    }
    let mut offline_probe = WireHudProbe::empty();
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut offline_probe);
    assert!(
        !offline_probe.active_telemetry(1),
        "Engine offline must block W throttle and cam-view mouse nozzles"
    );

    // Press X to start retro-PC boot sequence and wait until Online
    let idle = KeyMotion::idle();
    assert!(pilot.dispatch_trigger(InputTrigger::Key(KeyCode::KeyX)));
    for _ in 0..120 {
        pilot.step_motion(1.0 / 60.0, &idle, world.as_ref());
    }

    let mut space_only = KeyMotion::idle();
    space_only.register_key(KeyCode::Space, true);
    for _ in 0..10 {
        pilot.step_motion(1.0 / 60.0, &space_only, world.as_ref());
    }
    let mut space_probe = WireHudProbe::empty();
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut space_probe);
    assert!(!space_probe.active_telemetry(1), "Space must no longer ignite main thrust");

    for _ in 0..40 {
        pilot.step_motion(1.0 / 60.0, &throttle_up, world.as_ref());
    }
    pilot.step_motion(1.0 / 60.0, &idle, world.as_ref());
    let mut coast_probe = WireHudProbe::empty();
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut coast_probe);
    assert!(coast_probe.active_telemetry(1), "W throttle lever must stay active after release");

    assert!(pilot.dispatch_trigger(InputTrigger::Key(KeyCode::KeyX)));
    pilot.step_motion(1.0 / 60.0, &idle, world.as_ref());
    let mut cut_probe = WireHudProbe::empty();
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut cut_probe);
    assert!(!cut_probe.active_telemetry(1), "X key must immediately shut down engine and cut thrust");

    // Moving the mouse in cam view after engine shutdown must NOT activate any nozzles
    pilot.rotate_degrees(180.0, -90.0);
    for _ in 0..20 {
        pilot.step_motion(1.0 / 60.0, &idle, world.as_ref());
    }
    let mut post_off_probe = WireHudProbe::empty();
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut post_off_probe);
    assert!(
        !post_off_probe.active_telemetry(1),
        "Mouse movement in cam view while engine is OFF must never activate nozzles"
    );

    // Pressing X again starts the boot sequence (nozzles stay silent mid-boot, then come online)
    assert!(pilot.dispatch_trigger(InputTrigger::Key(KeyCode::KeyX)));
    pilot.rotate_degrees(140.0, 50.0);
    for _ in 0..30 {
        pilot.step_motion(1.0 / 60.0, &idle, world.as_ref());
    }
    let mut booting_probe = WireHudProbe::empty();
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut booting_probe);
    assert!(
        !booting_probe.active_telemetry(1),
        "Nozzles must stay inactive during retro-PC boot sequence"
    );
}
