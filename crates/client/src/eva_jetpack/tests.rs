use glam::{Quat, Vec3};
use super::{EvaCollarAttitude, EvaJetpackDrive};

#[test]
fn collar_attitude_holds_steady_inside_65_deg_rotates_smoothly_beyond_and_stops_immediately() {
    let collar = EvaCollarAttitude::pressurized();
    let base = Quat::IDENTITY;

    // Inside +-65 deg: head looks freely while torso stays completely steady
    let view_55_up = Quat::from_rotation_x(55.0_f32.to_radians());
    let view_60_dn = Quat::from_rotation_x(-60.0_f32.to_radians());
    assert_eq!(collar.rotate_body(base, view_55_up, 0.0, 0.1), base);
    assert_eq!(collar.rotate_body(base, view_60_dn, 0.0, 0.1), base);

    // Beyond +65 deg (e.g. +85 deg): torso rotates smoothly upward at a capped rate <= ~60 deg/s
    let view_85_up = Quat::from_rotation_x(85.0_f32.to_radians());
    let tilted = collar.rotate_body(base, view_85_up, 0.0, 0.25);
    let delta_deg = base.angle_between(tilted).to_degrees();
    assert!(
        delta_deg > 5.0 && delta_deg < 17.0,
        "Collar follow-through over 0.25 s must rotate smoothly and stay capped (delta={delta_deg:.2} deg)"
    );
    let tilted_up = tilted * Vec3::Y;
    assert!(
        tilted_up.z > 0.05,
        "Looking up past +65 deg must tilt body head-back / nozzles-forward (up={tilted_up:?})"
    );

    // Returning head back inside +-65 deg stops body rotation instantaneously (zero overshoot)
    assert_eq!(collar.rotate_body(tilted, view_55_up, 0.0, 0.25), tilted);

    // Sustained hold past +88 deg completes a full overhead loop past 180 deg with zero gimbal lock
    let view_88_up = Quat::from_rotation_x(88.0_f32.to_radians());
    let mut rot = base;
    for _ in 0..160 {
        rot = collar.rotate_body(rot, view_88_up, 0.0, 0.02);
    }
    assert!(
        (rot * Vec3::Y).y < -0.5,
        "Sustained collar pitch must invert cleanly past 90 deg (up={:?})",
        rot * Vec3::Y
    );

    // Alt + D (+1.0) rolls right (+Y tilts toward +X), Alt + A (-1.0) rolls back left
    let rolled_right = collar.rotate_body(base, Quat::IDENTITY, 1.0, 0.3);
    assert!(
        (rolled_right * Vec3::Y).x > 0.30,
        "Alt + D must roll body clockwise/right (up={:?})",
        rolled_right * Vec3::Y
    );
    let rolled_back = collar.rotate_body(rolled_right, Quat::IDENTITY, -1.0, 0.3);
    assert!(
        (rolled_back * Vec3::Y - Vec3::Y).length() < 1e-3,
        "Alt + A must roll body back counter-clockwise"
    );
}

#[test]
fn cold_gas_space_ascends_smoothly_and_ctrl_or_downward_gaze_flies_back() {
    let drive = EvaJetpackDrive::cold_gas();
    let up = Vec3::Y;
    let gaze_flat = Vec3::NEG_Z;

    // 1. Single tick of Space must accelerate smoothly (~0.14 m/s), never explode to max speed
    let (v1, firing1) = drive.step_free_drift(
        0.02, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 1.0, gaze_flat, up,
    );
    assert!(firing1);
    assert!(
        v1.y > 0.05 && v1.y < 0.30,
        "Single tick of Space must accelerate smoothly, got vy={:.3}",
        v1.y
    );

    // 2. Holding LCtrl (vertical = -1.0) reverses upward velocity and descends back toward the rocket
    let mut vel = Vec3::new(0.0, 3.0, 0.0);
    for _ in 0..40 {
        let (next, firing) = drive.step_free_drift(
            0.02, vel, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, -1.0, gaze_flat, up,
        );
        assert!(firing);
        vel = next;
    }
    assert!(
        vel.y < -1.5,
        "Holding descend (LCtrl) must reverse upward drift and fly back down (vy={:.2})",
        vel.y
    );

    // 3. Looking straight down at the rocket and holding W flies straight downward in 3D
    let gaze_down = Vec3::new(0.0, -0.92, -0.39).normalize();
    let stride_w = Vec3::new(0.0, 0.0, -0.12);
    let (v_down, firing_down) = drive.step_free_drift(
        0.02, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, stride_w, 0.0, gaze_down, up,
    );
    assert!(firing_down);
    assert!(
        v_down.y < -0.08,
        "Looking down at rocket and pressing W must thrust downward in 3D (vy={:.3})",
        v_down.y
    );

    // 4. Releasing keys smoothly damps velocity back to a calm hover
    let mut coast = Vec3::new(0.0, 4.0, 0.0);
    for _ in 0..80 {
        let (next, firing) = drive.step_free_drift(
            0.02, coast, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 0.0, gaze_flat, up,
        );
        assert!(!firing);
        coast = next;
    }
    assert!(
        coast.length() < 0.15,
        "Idle MMU stabilizer must brake relative drift to hover (v={:.3})",
        coast.length()
    );
}

#[test]
fn cold_gas_jetpack_preserves_high_speed_moving_ship_reference_velocity() {
    let drive = EvaJetpackDrive::cold_gas();
    let ship_vel = Vec3::new(120.0, 0.0, -45.0);
    let up = Vec3::Y;
    let gaze = Vec3::NEG_Z;

    // Pressing Space beside a 128 m/s moving ship must add smooth upward thrust WITHOUT clamping away ship_vel!
    let (v_after, firing) = drive.step_free_drift(
        0.02, ship_vel, ship_vel, Vec3::ZERO, Vec3::ZERO, 1.0, gaze, up,
    );
    assert!(firing);
    let rel = v_after - ship_vel;
    assert!(
        (v_after.x - ship_vel.x).abs() < 1e-4 && (v_after.z - ship_vel.z).abs() < 1e-4,
        "Jetpack must preserve moving ship orbital velocity (got {v_after:?}, expected near {ship_vel:?})"
    );
    assert!(rel.y > 0.05 && rel.y < 0.30, "Relative upward thrust must stay smooth (rel={rel:?})");

    // Releasing keys must stabilize relative to ship_vel (still matching 128 m/s), NOT world origin!
    let mut v = ship_vel + Vec3::new(0.0, 3.0, 0.0);
    for _ in 0..80 {
        let (next, _) = drive.step_free_drift(
            0.02, v, ship_vel, Vec3::ZERO, Vec3::ZERO, 0.0, gaze, up,
        );
        v = next;
    }
    assert!(
        (v - ship_vel).length() < 0.15,
        "Idle stabilizer must hover beside moving ship (rel_err={:.3})",
        (v - ship_vel).length()
    );
}
