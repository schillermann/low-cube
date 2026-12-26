use glam::Vec3;
use shipyard::McrnDartBlueprint;
use world::{
    AttitudeGuidance, BlockMedium, BlueprintScreen, CraftPose, LaunchTriptych, MoldArchetype,
    PilotOrder,
};

#[test]
fn mcrn_dart_emits_slim_tapered_silhouette_with_narrower_nose() {
    let dart = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(Vec3::new(0.25, 4.0, 0.25), glam::Quat::IDENTITY, Vec3::NEG_Z);
    let wf = dart.sample_wireframe(&PilotOrder::idle(), pose);
    let mut edges = 0usize;
    let (mut base_width, mut nose_width) = (0.0_f32, 0.0_f32);
    wf.visit_edges(|a, b| {
        edges += 1;
        let span = (b - a).length();
        if a.y < -0.5 && b.y < -0.5 {
            base_width = base_width.max(span);
        }
        if a.y > 0.5 && b.y > 0.5 {
            nose_width = nose_width.max(span);
        }
    });
    assert!((12..=28).contains(&edges), "Slim MCRN Dart silhouette must emit 12..=28 edges, got {edges}");
    assert!(nose_width < base_width, "Tapered MCRN Dart nose ({nose_width}) must be narrower than base ({base_width})");
}

#[test]
fn mcrn_dart_sole_footprint_visits_only_lowest_part_per_column() {
    let bp = McrnDartBlueprint::new().craft();
    let mut sole_count = 0usize;
    bp.visit_sole_parts(|_| sole_count += 1);
    assert!(
        sole_count > 0 && sole_count * 4 < bp.part_count(),
        "Vertical rocket must probe only bottom-column soles ({sole_count}) instead of all {} parts",
        bp.part_count()
    );
}

#[test]
fn mcrn_dart_cockpit_screen_spans_entire_east_bulkhead_above_console() {
    let bp = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(Vec3::ZERO, glam::Quat::IDENTITY, Vec3::X);
    let screen = BlueprintScreen::new(&bp).resolve(pose).expect("MCRN DART must expose a cockpit flatscreen");
    assert!((screen.width() - 1.45).abs() < 0.02, "expected ~1.45m width, got {}", screen.width());
    assert!((screen.height() - 0.92).abs() < 0.03, "expected ~0.92m landscape height, got {}", screen.height());
    assert!(screen.width() > screen.height() * 1.4, "flatscreen must be landscape");
    assert!(
        screen.inward_normal().dot(-Vec3::X) > 0.99,
        "flatscreen normal {:?} must face inward toward CrashCouch",
        screen.inward_normal()
    );
}

#[test]
fn mcrn_dart_triptych_resolves_three_lower_monitors_and_detects_earth_overload() {
    let bp = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(Vec3::ZERO, glam::Quat::IDENTITY, Vec3::Z);
    let triptych = LaunchTriptych::resolve(&bp, pose).expect("MCRN DART must expose 3 lower cockpit monitors");
    triptych.present_panes(|[port, center, stbd]| {
        for pane in [port, center, stbd] {
            assert!((pane.width() - 0.42).abs() < 0.02);
            assert!((pane.height() - 0.364).abs() < 0.02);
        }
        assert!(port.center().distance(center.center()) > 0.45);
        assert!(center.center().distance(stbd.center()) > 0.45);
    });

    let empty = triptych.readiness_at(0.0, 9.81);
    assert!(empty.capable() && !empty.cargo_overloaded() && empty.twr() > 10.5);

    let full = PilotOrder::from_channels(Vec3::Y, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Engaged);
    let full_imp = bp.sample_loaded_impulse(&full, pose, 0.0);
    assert!(
        (full_imp.upward_force_along(Vec3::Y) - 5_600.0).abs() < 1e-2,
        "Vertical RCS must suppress during Epstein burn, got {:.2}",
        full_imp.upward_force_along(Vec3::Y)
    );
    let nominal_g = full_imp.overdrive_fusion_velocity_delta(bp.aerospace_framed(), false, 1.0).length() / 9.81;
    let overdrive_order = PilotOrder::from_channels(Vec3::Y * 1.5, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Engaged);
    let overdrive_g = bp
        .sample_loaded_impulse(&overdrive_order, pose, 0.0)
        .overdrive_fusion_velocity_delta(bp.aerospace_framed(), true, 1.0)
        .length()
        / 9.81;
    assert!(
        nominal_g > 10.5 && overdrive_g > 16.0,
        "MCRN Dart must reach ~11 G nominal ({nominal_g:.1} G) and ~16.5 G at 150% overdrive ({overdrive_g:.1} G)"
    );

    let overloaded = triptych.readiness_at(700.0, 9.81);
    assert!(!overloaded.capable() && overloaded.cargo_overloaded() && overloaded.twr() < 1.0);
    assert!(overloaded.excess_tonnage() > 90.0);
    assert!(triptych.readiness_at(700.0, 0.0).capable());
}

#[test]
fn mcrn_dart_blueprint_uses_titanium_hull_single_epstein_bell_and_four_corner_legs() {
    let dart = McrnDartBlueprint::new().craft();
    assert!(dart.part_count() <= 512, "MCRN Dart must stay within MAX_BLUEPRINT_PARTS (512)");
    let titanium = dart.parts().iter().filter(|p| p.block_medium() == BlockMedium::TitaniumHull).count();
    assert!(titanium > 40, "MCRN Dart outer hull must use TitaniumHull");
    let main_bells = dart.parts().iter().filter(|p| p.block_medium() == BlockMedium::FusionTorch).count();
    assert_eq!(main_bells, 1, "MCRN Dart must mount a single hull-width Epstein main drive bell");
    let visors = dart.parts().iter().filter(|p| p.block_medium() == BlockMedium::ArmoredViewport).count();
    assert_eq!(visors, 0, "MCRN Dart front stealth hull must omit glowing exterior visor");

    let legs: Vec<_> = dart
        .parts()
        .iter()
        .filter(|p| BlockMedium::from_code(p.canonical_key().3[2]) == BlockMedium::LandingLeg)
        .collect();
    assert_eq!(legs.len(), 4);
    for leg in legs {
        let (ox, oy, _, stamp) = leg.canonical_key();
        assert_eq!(ox.abs(), 2);
        assert_eq!(oy.abs(), 2);
        assert_eq!(MoldArchetype::from_code(stamp[0]), MoldArchetype::VerticalChamfer);
    }
}

#[test]
fn mcrn_dart_uses_symmetric_45_deg_corner_rcs_rings_clear_of_ladder() {
    let dart = McrnDartBlueprint::new().craft();
    let pose = CraftPose::parked(Vec3::ZERO, glam::Quat::IDENTITY, Vec3::Z);
    let rcs_parts: Vec<_> = dart.parts().iter().filter(|p| p.attitude_pod()).collect();
    assert_eq!(rcs_parts.len(), 8, "MCRN Dart must mount 4 lower + 4 upper 45° corner RCS pods");
    for part in &rcs_parts {
        let (ox, oy, _, stamp) = part.canonical_key();
        assert!(ox.abs() == oy.abs() && (ox.abs() == 2 || ox.abs() == 3));
        assert_eq!(MoldArchetype::from_code(stamp[0]), MoldArchetype::VerticalChamfer);
    }
    let manual_pitch = |sign: f32| {
        let order = PilotOrder::from_channels(
            Vec3::ZERO,
            Vec3::new(sign, 0.0, 0.0),
            Vec3::ZERO,
            AttitudeGuidance::Manual,
        );
        dart.sample_impulse(&order, pose)
            .integrate_attitude(Vec3::ZERO, AttitudeGuidance::Manual, 0.1)
            .0
    };
    let (omega_fwd, omega_aft) = (manual_pitch(1.0), manual_pitch(-1.0));
    assert!(omega_fwd.x.abs() > 0.15);
    assert!((omega_fwd.x + omega_aft.x).abs() < 1e-3);
    assert!(omega_fwd.y.abs() < 1e-5 && omega_fwd.z.abs() < 1e-5);
}
