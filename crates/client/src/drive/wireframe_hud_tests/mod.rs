mod probe;
mod throttle_stick_tests;

use glam::Vec3;
use world::{
    AttitudeGuidance, BlockMedium, BlockMold, CelestialSystem, CellRole, JetTone, PilotOrder,
};
use crate::attire::EvaAttire;
use crate::avatar::{Avatar as _, AvatarMotor as _, HandGesture, PlanetaryAvatar};
use crate::controls::{ActionBindings, ControlAction};
use crate::flight::SurfaceFlight;
use crate::menu::{OpticOverlay, SilentOverlay, ThrustTelemetry, WireframeShipOverlay};
use crate::zero_g_flight::ZeroGFlight;
use self::probe::{CraftFixture, LiftAndRollControls, QuadRcsCraft, WireHudProbe};

#[test]
fn test_idle_hull_wireframe_collapses_into_single_unlit_fuselage_prism() {
    let idle = QuadRcsCraft::new().assembly().sample_wireframe(&PilotOrder::idle());
    let (mut outer_edges, mut idle_pods, mut idle_jets) = (0usize, 0usize, 0usize);
    idle.visit_edges(|_, _| outer_edges += 1);
    idle.visit_cells(|role, _, _| {
        if role == CellRole::AttitudePod {
            idle_pods += 1;
        }
    });
    idle.visit_jets(|_, _, _, _| idle_jets += 1);
    assert_eq!((outer_edges, idle_pods, idle_jets), (12, 4, 0));
    idle.transfer_steer(|_, steer, lit| assert!(!lit && steer == Vec3::ZERO));
}

#[test]
fn test_main_bell_and_vernier_burns_oppose_projected_steer_vector() {
    let craft = QuadRcsCraft::new().assembly();
    let lift = craft.sample_wireframe(&PilotOrder::from_channels(
        Vec3::Y,
        Vec3::ZERO,
        Vec3::ZERO,
        AttitudeGuidance::Engaged,
    ));
    let mut bell_y = 0.0_f32;
    lift.visit_jets(|tone, _, dir, thr| {
        if tone == JetTone::BellAmber && thr > 0.95 {
            bell_y = dir.y;
        }
    });
    assert!(bell_y < -0.95);
    lift.transfer_steer(|_, steer, lit| assert!(lit && steer.y > 0.50));

    let strafe = craft.sample_wireframe(&PilotOrder::from_channels(
        Vec3::X,
        Vec3::ZERO,
        Vec3::ZERO,
        AttitudeGuidance::Engaged,
    ));
    let mut rcs_x = 0.0_f32;
    strafe.visit_jets(|tone, _, dir, _| {
        if tone == JetTone::VernierCyan {
            rcs_x += dir.x;
        }
    });
    assert!(rcs_x < -1.5);
    strafe.transfer_steer(|_, steer, _| assert!(steer.x > 0.50));
}

#[test]
fn test_manual_attitude_burns_highlight_only_vernier_pods() {
    let craft = QuadRcsCraft::new().assembly();
    for rot in [Vec3::NEG_Y, Vec3::Z] {
        let spin = craft.sample_wireframe(&PilotOrder::from_channels(
            Vec3::ZERO,
            rot,
            Vec3::ZERO,
            AttitudeGuidance::Manual,
        ));
        let (mut active_pods, mut active_bells) = (0usize, 0usize);
        spin.visit_cells(|role, _, _| match role {
            CellRole::ActivePod => active_pods += 1,
            CellRole::ActiveMainBell => active_bells += 1,
            _ => {}
        });
        assert!(active_pods >= 2 && active_bells == 0);
        spin.transfer_steer(|_, steer, lit| assert!(lit && steer.x > 0.12));
    }
}

#[test]
fn test_wireframe_ship_overlay_replaces_steer_arrow_with_max_thrust_and_speed_telemetry() {
    let craft = QuadRcsCraft::new().assembly();
    let ux = 0.5625;

    let wf_idle = craft.sample_wireframe(&PilotOrder::idle());
    let mut idle_probe = WireHudProbe::empty();
    WireframeShipOverlay::with_telemetry(
        SilentOverlay,
        wf_idle,
        ThrustTelemetry::new(0.0, 0.0, 0.0, 4.0),
        ux,
    )
    .emit(&mut idle_probe);
    assert!(idle_probe.steer_arrow_absent() && !idle_probe.max_thrust_lit());
    assert!(idle_probe.confined_within_card());

    let wf_right = craft.sample_wireframe(&PilotOrder::from_channels(
        Vec3::X,
        Vec3::ZERO,
        Vec3::ZERO,
        AttitudeGuidance::Engaged,
    ));
    let mut right_probe = WireHudProbe::empty();
    WireframeShipOverlay::with_telemetry(
        SilentOverlay,
        wf_right,
        ThrustTelemetry::new(142.0, 0.0, 1.8, 4.0),
        ux,
    )
    .emit(&mut right_probe);
    assert!(right_probe.active_telemetry(2) && right_probe.steer_arrow_absent());
    assert!(!right_probe.max_thrust_lit() && right_probe.confined_within_card());

    let wf_lift = craft.sample_wireframe(&PilotOrder::from_channels(
        Vec3::Y,
        Vec3::ZERO,
        Vec3::ZERO,
        AttitudeGuidance::Engaged,
    ));
    let mut lift_probe = WireHudProbe::empty();
    WireframeShipOverlay::with_telemetry(
        SilentOverlay,
        wf_lift,
        ThrustTelemetry::new(1_420.0, 0.75, 5.2, 4.0),
        ux,
    )
    .emit(&mut lift_probe);
    assert!(lift_probe.active_telemetry(1) && lift_probe.steer_arrow_absent());
    assert!(lift_probe.confined_within_card());
}

#[test]
fn test_rocket_cameras_render_wireframe_hud_and_clear_cockpit() {
    let mut world = CelestialSystem::barren_authoritative(32, 1.0);
    let g0 = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0).y;
    let av = Vec3::new(0.25, g0, 1.75);
    let crane_dir = Vec3::new(0.0, -0.8, -0.6).normalize();
    for med in [BlockMedium::CantileverRig, BlockMedium::RocketNozzle] {
        assert!(world.place_molded_surface_block(Vec3::new(0.25, g0 + 1.5, 1.25), crane_dir, av, BlockMold::cube().in_medium(med)));
    }
    for (pos, dir, mold) in [
        (Vec3::new(1.25, g0 + 2.90, 0.25), Vec3::NEG_Y, BlockMold::cube().turn_clockwise().in_medium(BlockMedium::FlightConsole)),
        (Vec3::new(1.25, g0 + 1.75, 0.75), Vec3::NEG_Z, BlockMold::cube().in_medium(BlockMedium::PlanedPlanks)),
        (Vec3::new(1.25, g0 + 1.75, 1.25), Vec3::NEG_Z, BlockMold::cube().next_form().in_medium(BlockMedium::RocketNozzle)),
        (Vec3::new(1.25, g0 + 2.90, 0.25), Vec3::NEG_Y, BlockMold::cube().in_medium(BlockMedium::RocketCamera)),
        (Vec3::new(1.25, g0 + 0.90, 0.75), Vec3::Y, BlockMold::cube().next_form().in_medium(BlockMedium::RocketCamera)),
        (Vec3::new(1.25, g0 + 2.90, 1.25), Vec3::NEG_Y, BlockMold::cube().next_form().next_form().in_medium(BlockMedium::RocketCamera)),
    ] {
        assert!(world.place_molded_surface_block(pos, dir, av, mold));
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
    assert!(pilot.dispatch_trigger(crate::controls::InputTrigger::Key(winit::keyboard::KeyCode::KeyX)));
    let idle = crate::controls::KeyMotion::idle();
    for _ in 0..120 {
        pilot.step_motion(1.0 / 60.0, &idle, world.as_ref());
    }
    for _ in 0..20 {
        pilot.step_motion(1.0 / 60.0, &LiftAndRollControls::new(), world.as_ref());
    }

    let next_cam = ActionBindings::seeded().trigger_for(ControlAction::MoldRight);
    for _ in 0..3 {
        let mut probe = WireHudProbe::empty();
        pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut probe);
        assert!(probe.active_telemetry(1));
        assert!(pilot.dispatch_trigger(next_cam));
    }

    let mut cockpit = WireHudProbe::empty();
    pilot.emit_reticle_for_aspect(16.0 / 9.0, &mut cockpit);
    assert!(cockpit.blank_in_cockpit());
}

#[test]
fn test_framed_mcrn_hologram_expands_four_corners_on_boot_then_fades_in_hull() {
    struct BootScan {
        quads: usize,
        min_x: f32,
        max_x: f32,
        backdrop_quads: usize,
        backdrop_max_x: f32,
        hull_facets: usize,
    }
    impl world::MeshTarget for BootScan {
        fn push_quad(&mut self, quad: world::Quad) {
            let glow = quad.radiate(|g| g);
            quad.transfer(|v0, v1, v2, v3, _, col| {
                self.quads += 1;
                self.min_x = self.min_x.min(v0.x.min(v2.x));
                self.max_x = self.max_x.max(v0.x.max(v2.x));
                let w = (v1.x - v0.x).abs().max((v2.x - v0.x).abs());
                let h = (v2.y - v0.y).abs().max((v3.y - v0.y).abs());
                if w > 0.25 && h > 0.45 {
                    self.backdrop_quads += 1;
                    self.backdrop_max_x = self.backdrop_max_x.max(v0.x.max(v2.x));
                }
                if (-0.38..=-0.14).contains(&glow) && col.y > col.z && col.y > col.x {
                    self.hull_facets += 1;
                }
            });
        }
    }

    let wf = QuadRcsCraft::new().assembly().sample_wireframe(&PilotOrder::idle());
    let scan_at = |ignition: crate::drive::EngineIgnition| {
        let mut scan = BootScan {
            quads: 0,
            min_x: f32::INFINITY,
            max_x: f32::NEG_INFINITY,
            backdrop_quads: 0,
            backdrop_max_x: f32::NEG_INFINITY,
            hull_facets: 0,
        };
        WireframeShipOverlay::with_ignition(
            SilentOverlay,
            wf,
            ThrustTelemetry::idle(),
            ignition,
            0.5625,
        )
        .emit(&mut scan);
        scan
    };

    let offline = scan_at(crate::drive::EngineIgnition::Offline);
    assert_eq!(offline.quads, 0);

    let boot_start = scan_at(crate::drive::EngineIgnition::Booting(0.05));
    assert_eq!(boot_start.quads, 8, "Initial boot must emit only the 4 expanding corner brackets");

    let boot_mid = scan_at(crate::drive::EngineIgnition::Booting(0.80));
    assert!(
        (boot_mid.max_x - boot_mid.min_x) > (boot_start.max_x - boot_start.min_x) + 0.12
            && boot_mid.quads > 40,
        "Rocket frame corners must expand outward and fade in schematic details"
    );

    let online = scan_at(crate::drive::EngineIgnition::Online);
    assert_eq!(online.backdrop_quads, 1, "Rocket schematic must render inside its translucent phosphor frame");
    assert!(
        online.backdrop_max_x < -0.55 && online.max_x <= online.backdrop_max_x + 0.01,
        "Bottom-left frame must hold only the rocket schematic without detached side gauges"
    );
    assert!(online.hull_facets >= 2, "MCRN ship hologram must emit translucent hull layers");
}

#[test]
fn test_nozzle_output_renders_in_monochromatic_hud_phosphor_design() {
    struct PlumeScan {
        orange_quads: usize,
        phosphor_plume_quads: usize,
    }
    impl world::MeshTarget for PlumeScan {
        fn push_quad(&mut self, quad: world::Quad) {
            let glow = quad.radiate(|g| g);
            quad.transfer(|v0, _, v2, _, _, col| {
                let cx = (v0.x + v2.x) * 0.5;
                if cx < -0.60 {
                    if col.x > col.y {
                        self.orange_quads += 1;
                    }
                    if col.y >= col.x && col.y >= col.z && (glow > 0.90 || glow < -0.50) {
                        self.phosphor_plume_quads += 1;
                    }
                }
            });
        }
    }

    let craft = QuadRcsCraft::new().assembly();
    let wf = craft.sample_wireframe(&PilotOrder::from_channels(
        Vec3::new(1.0, 1.0, 0.0).normalize(),
        Vec3::ZERO,
        Vec3::ZERO,
        AttitudeGuidance::Engaged,
    ));
    let mut scan = PlumeScan { orange_quads: 0, phosphor_plume_quads: 0 };
    WireframeShipOverlay::with_telemetry(SilentOverlay, wf, ThrustTelemetry::idle(), 0.5625)
        .emit(&mut scan);
    assert_eq!(scan.orange_quads, 0, "Nozzle output must use HUD phosphor green rather than orange");
    assert!(scan.phosphor_plume_quads >= 10, "Active main and RCS plumes must emit HUD vector beams");
}
