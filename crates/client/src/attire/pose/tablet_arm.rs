use glam::Vec3;
use super::super::limb::LimbFrame;
use super::posture::ArmPosture;
use super::tablet::TabletPresentation;
use super::BodyPose;

/// Pure-OOP `ArmPosture` decorator lowering the right hand and its held item out of view during Phase 1 (`4` fields).
#[derive(Clone, Copy)]
pub struct RightHandStowArm<'a, A: ArmPosture> {
    inner: A,
    pose: &'a BodyPose,
    side: f32,
    presentation: TabletPresentation,
}

impl<'a, A: ArmPosture> RightHandStowArm<'a, A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A, pose: &'a BodyPose, side: f32, presentation: TabletPresentation) -> Self {
        Self { inner, pose, side, presentation }
    }
}

impl<A: ArmPosture> ArmPosture for RightHandStowArm<'_, A> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        let (shoulder, elbow, hand_frame, forearm_len) = self.inner.joints();
        if self.side <= 0.0 || !self.presentation.active() || self.presentation.right_hand_stowed() {
            return (shoulder, elbow, hand_frame, forearm_len);
        }
        let stow = self.presentation.stow_weight();
        let vf = self.pose.view_frame();
        let origin = vf.point(0.0, 0.0, 0.0);
        let right = vf.point(1.0, 0.0, 0.0) - origin;
        let up = vf.point(0.0, 1.0, 0.0) - origin;
        let fwd = vf.point(0.0, 0.0, 1.0) - origin;
        let shift = right * (0.09 * stow) - up * (0.36 * stow) - fwd * (0.10 * stow);
        let wrist_w = hand_frame.point(0.0, 0.0, 0.0) + shift;
        let elbow_w = elbow + shift * 0.75;
        let pitched = hand_frame.pitched(-0.65 * stow);
        let p0 = pitched.point(0.0, 0.0, 0.0);
        let moved = LimbFrame::new(
            wrist_w,
            (pitched.point(1.0, 0.0, 0.0) - p0).normalize_or_zero(),
            (pitched.point(0.0, 1.0, 0.0) - p0).normalize_or_zero(),
            (pitched.point(0.0, 0.0, 1.0) - p0).normalize_or_zero(),
        );
        (shoulder, elbow_w, moved, (wrist_w - elbow_w).length())
    }
}

/// Pure-OOP `ArmPosture` decorator lifting the empty right hand from below to hold the glass tablet rim in Phase 2 (`4` fields).
#[derive(Clone, Copy)]
pub struct TabletHoldingArm<'a, A: ArmPosture> {
    inner: A,
    pose: &'a BodyPose,
    side: f32,
    presentation: TabletPresentation,
}

impl<'a, A: ArmPosture> TabletHoldingArm<'a, A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A, pose: &'a BodyPose, side: f32, presentation: TabletPresentation) -> Self {
        Self { inner, pose, side, presentation }
    }
}

impl<A: ArmPosture> ArmPosture for TabletHoldingArm<'_, A> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        if self.side <= 0.0 || !self.presentation.right_hand_stowed() {
            return self.inner.joints();
        }
        let raise = self.presentation.raise_weight();
        let drop = 1.0 - raise;
        let vf = self.pose.view_frame();
        let raw = vf
            .shifted(0.245 + 0.055 * drop, -0.165 - 0.34 * drop, 0.41 - 0.09 * drop)
            .yawed(-0.24 * raise)
            .pitched(0.22 * drop);
        let shoulder_w = vf.point(0.42, -0.54, 0.24);
        let elbow_w = raw.point(0.055, -0.175, -0.135);
        let wrist_w = raw.point(0.0, 0.0, 0.0);
        let hand_dir = (wrist_w - raw.point(0.015, -0.055, -0.20)).normalize();
        let hand_up = (raw.point(1.0, -0.10, 0.0) - wrist_w).cross(hand_dir).normalize();
        let frame = LimbFrame::new(wrist_w, hand_dir.cross(hand_up).normalize(), hand_up, hand_dir);
        (shoulder_w, elbow_w, frame, (wrist_w - elbow_w).length())
    }
}

/// Pure-OOP `ArmPosture` decorator posing the right arm in third-person view to stow its tool and hold up the tablet (`4` fields).
#[derive(Clone, Copy)]
pub struct ExternalTabletArm<'a, A: ArmPosture> {
    inner: A,
    pose: &'a BodyPose,
    side: f32,
    presentation: TabletPresentation,
}

impl<'a, A: ArmPosture> ExternalTabletArm<'a, A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A, pose: &'a BodyPose, side: f32, presentation: TabletPresentation) -> Self {
        Self { inner, pose, side, presentation }
    }
}

impl<A: ArmPosture> ArmPosture for ExternalTabletArm<'_, A> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        let (shoulder, elbow, hand_frame, forearm_len) = self.inner.joints();
        if self.side <= 0.0 || !self.presentation.active() {
            return (shoulder, elbow, hand_frame, forearm_len);
        }
        let torso = self.pose.torso_frame();
        let hip_elbow = torso.point(0.26, self.pose.torso_span(0.36), -0.04);
        let hip_wrist = torso.point(0.22, self.pose.torso_span(0.14), 0.02);
        if !self.presentation.right_hand_stowed() {
            let stow = self.presentation.stow_weight();
            let elbow_w = elbow.lerp(hip_elbow, stow);
            let wrist_w = hand_frame.point(0.0, 0.0, 0.0).lerp(hip_wrist, stow);
            let dir = (wrist_w - elbow_w).normalize_or_zero();
            let up = (torso.point(1.0, 0.0, 0.0) - torso.point(0.0, 0.0, 0.0)).cross(dir).normalize_or_zero();
            let frame = LimbFrame::new(wrist_w, dir.cross(up).normalize_or_zero(), up, dir);
            return (shoulder, elbow_w, frame, (wrist_w - elbow_w).length());
        }
        let raise = self.presentation.raise_weight();
        let read_elbow = torso.point(0.24, self.pose.torso_span(0.48), 0.14);
        let read_wrist = torso.point(0.14, self.pose.torso_span(0.76), 0.34);
        let elbow_w = hip_elbow.lerp(read_elbow, raise);
        let wrist_w = hip_wrist.lerp(read_wrist, raise);
        let dir = (wrist_w - elbow_w).normalize_or_zero();
        let up = (torso.point(1.0, 0.0, 0.0) - torso.point(0.0, 0.0, 0.0)).cross(dir).normalize_or_zero();
        let frame = LimbFrame::new(wrist_w, dir.cross(up).normalize_or_zero(), up, dir);
        (shoulder, elbow_w, frame, (wrist_w - elbow_w).length())
    }
}
