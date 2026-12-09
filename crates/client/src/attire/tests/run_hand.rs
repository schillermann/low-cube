use glam::{Mat4, Quat, Vec3};
use crate::lens::{PerspectiveLens, ProjectionLens};
use super::super::{
    BeltSatchel, BodyPose, CrewPhysique, EvaAttire, HeldRelic, MartialStyle, SightMode,
    StrideRhythm, TabletPresentation,
};

#[test]
fn test_running_empty_hand_bobs_up_and_down_with_vertical_hand_edge_upward() {
    let origin = Vec3::new(0.0, 9.0, 0.0);
    let high_pose = BodyPose::new(
        origin,
        Quat::IDENTITY,
        Quat::IDENTITY,
        0.8,
        StrideRhythm::new(std::f32::consts::FRAC_PI_2, 1.0),
        CrewPhysique::OrbitalCadet,
    );
    let low_pose = BodyPose::new(
        origin,
        Quat::IDENTITY,
        Quat::IDENTITY,
        0.8,
        StrideRhythm::new(3.0 * std::f32::consts::FRAC_PI_2, 1.0),
        CrewPhysique::OrbitalCadet,
    );
    let (_, _, high_hand, _) =
        SightMode::FirstPersonSight.arm_joints(&high_pose, 1.0, false, MartialStyle::Unarmed, TabletPresentation::stowed());
    let (_, _, low_hand, _) =
        SightMode::FirstPersonSight.arm_joints(&low_pose, 1.0, false, MartialStyle::Unarmed, TabletPresentation::stowed());
    assert!(
        high_hand.point(0.0, 0.0, 0.0).y > low_hand.point(0.0, 0.0, 0.0).y + 0.06,
        "Running empty hand must gently bob up and down across stride phases"
    );
    let proj = PerspectiveLens::human_eye().projection_matrix(16.0 / 9.0);
    let view = Mat4::look_at_rh(high_pose.eye_origin(), high_pose.eye_origin() + Vec3::NEG_Z, Vec3::Y);
    let run_ndc = (proj * view).project_point3(high_hand.point(0.0, 0.0, 0.06));
    assert!(
        run_ndc.x.abs() < 0.90 && run_ndc.y > -0.85 && run_ndc.y < -0.10,
        "Empty hand must be clearly visible inside the first-person viewport while running (ndc={run_ndc:?})"
    );
    let walk_pose = BodyPose::new(
        origin,
        Quat::IDENTITY,
        Quat::IDENTITY,
        0.8,
        StrideRhythm::new(std::f32::consts::FRAC_PI_2, 0.45),
        CrewPhysique::OrbitalCadet,
    );
    let (_, _, walk_hand, _) =
        SightMode::FirstPersonSight.arm_joints(&walk_pose, -1.0, false, MartialStyle::Unarmed, TabletPresentation::stowed());
    let (_, _, walk_ext, _) = walk_pose.arm(-1.0, MartialStyle::Unarmed).external(false);
    assert!(
        (walk_hand.point(0.0, 0.0, 0.0) - walk_ext.point(0.0, 0.0, 0.0)).length() < 1e-4,
        "Walking with an empty hand must keep the arm down instead of raising it"
    );
    let hand_edge_up = (high_hand.point(0.0, 1.0, 0.0) - high_hand.point(0.0, 0.0, 0.0)).normalize();
    assert!(
        hand_edge_up.y > 0.90,
        "Running empty hand edge (Handkante) must point upward, got {hand_edge_up:?}"
    );
    assert!(high_pose.arm(1.0, MartialStyle::Unarmed).finger_curl(false) < 0.45);

    let satchel = BeltSatchel::empty().with_stowed_relic(HeldRelic::ExcavatedEarth, 2).with_open(true);
    let (_, next_attire, closed) = satchel.transfer_hand(1.0, EvaAttire::astronaut());
    assert!(closed && next_attire.held_pair() == (HeldRelic::EmptyPalm, HeldRelic::EmptyPalm));
}
