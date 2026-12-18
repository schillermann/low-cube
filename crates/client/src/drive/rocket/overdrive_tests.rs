use super::overdrive::{DriveThrottle, OverdriveThrottle, ReactorOverdrive};
use super::throttle::ThrottleLever;

#[test]
fn toggle_requires_fusion_drive_and_live_engine() {
    let (state, ok) = ReactorOverdrive::nominal().toggled(false, true);
    assert!(!ok && !state.engaged());
    let (state, ok) = ReactorOverdrive::nominal().toggled(true, false);
    assert!(!ok && !state.engaged());
    let (armed, ok) = OverdriveThrottle::nominal(ThrottleLever::at(0.70)).toggle_overdrive(true, true);
    assert!(ok && armed.overdrive_active());
    assert!((armed.applied(0.0) - 0.70).abs() < 1e-4);
    assert!((armed.applied(-1.0) + 1.0).abs() < 1e-4);
}

#[test]
fn toggling_overdrive_unlocks_ceiling_without_jumping_and_reclamps_on_disengage() {
    let (armed, ok) = OverdriveThrottle::nominal(ThrottleLever::at(0.70)).toggle_overdrive(true, true);
    assert!(ok && (armed.applied(0.0) - 0.70).abs() < 1e-4);
    let pushed = armed.adjusted(1.0, 2.0);
    assert!((pushed.applied(0.0) - 1.50).abs() < 1e-4);
    let (nominal, off_ok) = pushed.toggle_overdrive(true, true);
    assert!(off_ok && !nominal.overdrive_active() && (nominal.applied(0.0) - 1.00).abs() < 1e-4);
}

#[test]
fn overdrive_at_or_below_nominal_cools_instead_of_overheating() {
    let (mut armed, _) = OverdriveThrottle::nominal(ThrottleLever::at(0.85)).toggle_overdrive(true, true);
    for _ in 0..200 {
        armed = armed.advance_thermal(8.0, true, 0, 0.1);
    }
    assert!(armed.overdrive_active());
    assert!((armed.applied(0.0) - 0.85).abs() < 1e-4);
    armed.readout().transfer(|_, heat, _| assert!(heat < 1e-4));
}

#[test]
fn crash_couch_juice_raises_g_onset_while_plain_seat_stays_at_four_g() {
    let (mut state, _) = ReactorOverdrive::nominal().toggled(true, true);
    for _ in 0..30 {
        state = state.advanced(1.0, 15.0, true, 0, 0.05);
    }
    assert!(state.onset_g(true) > 13.0);
    assert!((state.onset_g(false) - 4.0).abs() < 1e-4);
}

#[test]
fn nominal_high_g_burn_triggers_crash_couch_juice_without_overdrive() {
    let mut state = ReactorOverdrive::nominal();
    for _ in 0..30 {
        state = state.advanced(0.0, 11.0, true, 0, 0.05);
    }
    assert!(state.onset_g(true) > 13.0, "11 G nominal burn in CrashCouch must engage Juice");
    state.readout().transfer(|_, heat, juice| assert!(heat < 1e-4 && juice));
}

#[test]
fn thermal_fins_extend_overdrive_duration_and_overheat_triggers_scram() {
    let (mut bare, _) = OverdriveThrottle::nominal(ThrottleLever::at(1.0)).toggle_overdrive(true, true);
    bare = bare.adjusted(1.0, 1.0);
    let (mut finned, _) = OverdriveThrottle::nominal(ThrottleLever::at(1.0)).toggle_overdrive(true, true);
    finned = finned.adjusted(1.0, 1.0);
    let (mut partial, _) = OverdriveThrottle::nominal(ThrottleLever::at(1.0)).toggle_overdrive(true, true);
    partial = partial.adjusted(1.0, 0.3333);
    for _ in 0..270 {
        bare = bare.advance_thermal(16.5, true, 0, 0.1);
        finned = finned.advance_thermal(16.5, true, 6, 0.1);
        partial = partial.advance_thermal(13.5, true, 0, 0.1);
    }
    assert!(!bare.overdrive_active() && (bare.applied(0.0) - 0.0).abs() < 1e-4);
    assert!(finned.overdrive_active() && (finned.applied(0.0) - 1.50).abs() < 1e-4);
    assert!(partial.overdrive_active() && (partial.applied(0.0) - 1.25).abs() < 0.02);
}

#[test]
fn proper_g_measures_reentry_aerobraking_and_eliminates_speed_cap_ghost_g() {
    use glam::Vec3;
    use winit::keyboard::KeyCode;
    use world::{CelestialSystem, CraftPose, McrnDartBlueprint, VehicleAssembly, VehicleAxes};
    use crate::controls::{KeyMotion, KeyboardControls as _};
    use crate::drive::space_step::MAX_FUSION_SPEED;
    use crate::drive::CraftDrive as _;
    use super::RocketDrive;

    let world = CelestialSystem::barren_authoritative(32, 1.0);
    let ground = world.constrain_to_surface(Vec3::new(0.25, 22.0, 0.25), 0.0);
    let entry_pos = ground + Vec3::Y * 6.0;
    let dart = McrnDartBlueprint::new().craft();
    let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
    let mut reentry_ship = VehicleAssembly::from_blueprint(dart.clone(), CraftPose::parked(entry_pos, axes, Vec3::Z));
    let mut reentry = RocketDrive::boarded_with_momentum(&reentry_ship, Vec3::new(0.0, -90.0, 0.0), Vec3::ZERO, world.as_ref());
    reentry.advance(&mut reentry_ship, 0.02, &KeyMotion::idle(), world.as_ref());
    assert!(reentry.proper_g_load() > 10.0, "Steep reentry aerobraking must register real deceleration G, got {:.2}", reentry.proper_g_load());

    let mut capped_ship = VehicleAssembly::from_blueprint(dart, CraftPose::parked(Vec3::new(0.0, 5_000.0, 0.0), axes, Vec3::Z));
    let mut capped = RocketDrive::boarded_with_momentum(&capped_ship, Vec3::Y * MAX_FUSION_SPEED, Vec3::ZERO, world.as_ref());
    let mut burn = KeyMotion::idle();
    burn.register_key(KeyCode::KeyW, true);
    for _ in 0..80 {
        capped.advance(&mut capped_ship, 0.02, &burn, world.as_ref());
    }
    assert!(capped.proper_g_load() < 0.2, "Burning at MAX_FUSION_SPEED taper must report ~0 G, got {:.2}", capped.proper_g_load());
}
