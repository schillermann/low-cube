use glam::Vec3;
use crate::lighting::SpotlightBeam;
use super::{
    AdaptedVisor, BeamPhotometry, CavityPhotometry, GlowPhotometry, SolarPhotometry, VisorExposure,
};

#[test]
fn test_daytime_sunlit_ground_suppresses_flashlight_reflection() {
    let sun = Vec3::new(0.2, 0.9, 0.3).normalize();
    let beam = SpotlightBeam::illuminated(Vec3::new(0.0, 1.6, 0.0), Vec3::NEG_Y, 16.0, 2.35);
    let photometry = BeamPhotometry::new(
        GlowPhotometry::new(CavityPhotometry::new(SolarPhotometry::new(sun, Vec3::Y), 1.0), 0.0),
        beam,
    );
    let exposure = VisorExposure::from_photometry(&photometry);
    let [_, solar, ambient, _] = exposure.uniform_vec();
    let sunlit_ground = 0.5 * (ambient + solar * 0.85);
    let with_lamp = 0.5 * (ambient + solar * 0.85 + 2.2);
    let delta = exposure.filmic_response(with_lamp) - exposure.filmic_response(sunlit_ground);
    assert!(delta < 0.04, "Daytime flashlight delta on sunlit ground must be negligible, got {delta:.4}");
}

#[test]
fn test_daytime_dark_cave_preserves_bright_flashlight_beam() {
    let sun = Vec3::new(0.2, 0.9, 0.3).normalize();
    let beam = SpotlightBeam::illuminated(Vec3::new(0.0, 1.6, 0.0), Vec3::NEG_Z, 16.0, 2.35);
    let photometry = BeamPhotometry::new(
        GlowPhotometry::new(CavityPhotometry::new(SolarPhotometry::new(sun, Vec3::Y), 0.0), 0.0),
        beam,
    );
    let exposure = VisorExposure::from_photometry(&photometry);
    let wall_lit = exposure.filmic_response(0.5 * 2.2);
    assert!(wall_lit > 0.72, "Flashlight inside daytime cave must brightly illuminate walls, got {wall_lit:.3}");
}

#[test]
fn test_night_stays_dark_without_lamp_and_bright_with_lamp() {
    let sun = Vec3::new(0.0, -0.6, 0.8).normalize();
    let photometry = SolarPhotometry::new(sun, Vec3::Y);
    let exposure = VisorExposure::from_photometry(&photometry);
    let [_, _, ambient, _] = exposure.uniform_vec();
    let unlit = exposure.filmic_response(0.5 * ambient);
    let lit = exposure.filmic_response(0.5 * (ambient + 2.2));
    assert!(unlit < 0.18, "Night ground without lamp must stay dark, got {unlit:.3}");
    assert!(lit > 0.75, "Night ground with lamp must shine clearly, got {lit:.3}");
}

#[test]
fn test_glow_photometry_stops_down_exposure_near_bright_emitter() {
    let night = SolarPhotometry::new(Vec3::NEG_Y, Vec3::Y);
    let dark_gain = VisorExposure::from_photometry(&night).uniform_vec()[0];
    let near_furnace = GlowPhotometry::new(night, 1.0);
    let furnace_gain = VisorExposure::from_photometry(&near_furnace).uniform_vec()[0];
    assert!(
        furnace_gain < dark_gain * 0.6,
        "Bright nearby emitter must reduce visor exposure ({furnace_gain:.3} vs {dark_gain:.3})"
    );
}

#[test]
fn test_adapted_visor_brightens_faster_than_dark_adaptation() {
    let noon = SolarPhotometry::new(Vec3::Y, Vec3::Y);
    let night = SolarPhotometry::new(Vec3::NEG_Y, Vec3::Y);
    let mut entering_sun = AdaptedVisor::awake();
    entering_sun.adapt_step(&night, 0.016);
    let g0_sun = entering_sun.adapt_step(&noon, 0.2).uniform_vec()[0];

    let mut entering_cave = AdaptedVisor::awake();
    entering_cave.adapt_step(&noon, 0.016);
    let g0_cave = entering_cave.adapt_step(&night, 0.2).uniform_vec()[0];

    let noon_target = VisorExposure::from_photometry(&noon).uniform_vec()[0];
    let night_target = VisorExposure::from_photometry(&night).uniform_vec()[0];
    let sun_progress = (night_target - g0_sun) / (night_target - noon_target);
    let cave_progress = (g0_cave - noon_target) / (night_target - noon_target);
    assert!(
        sun_progress > cave_progress,
        "Visor must adapt faster to sudden sunlight ({sun_progress:.3}) than to darkness ({cave_progress:.3})"
    );
}
