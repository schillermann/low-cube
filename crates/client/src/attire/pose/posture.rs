use glam::Vec3;
use super::super::limb::LimbFrame;
use super::super::rhythm::MartialStyle;
use super::BodyPose;

/// Polymorphic contract resolving `(shoulder, elbow, wrist_frame, forearm_len)` for a single EVA arm.
pub trait ArmPosture {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32);
}

/// Leaf `ArmPosture` resolving third-person/resting external arm kinematics (`4` fields).
#[derive(Clone, Copy)]
pub struct ExternalArm<'a> {
    pose: &'a BodyPose,
    side: f32,
    holding: bool,
    martial: MartialStyle,
}

impl<'a> ExternalArm<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pose: &'a BodyPose, side: f32, holding: bool, martial: MartialStyle) -> Self {
        Self { pose, side, holding, martial }
    }
}

impl ArmPosture for ExternalArm<'_> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        self.pose.arm(self.side, self.martial).external(self.holding)
    }
}

/// Pure-OOP `ArmPosture` decorator raising an empty hand with vertical edge upward while running (`4` fields).
#[derive(Clone, Copy)]
pub struct RunningEmptyArm<'a, A: ArmPosture> {
    inner: A,
    pose: &'a BodyPose,
    side: f32,
    holding: bool,
}

impl<'a, A: ArmPosture> RunningEmptyArm<'a, A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A, pose: &'a BodyPose, side: f32, holding: bool) -> Self {
        Self { inner, pose, side, holding }
    }
}

impl<A: ArmPosture> ArmPosture for RunningEmptyArm<'_, A> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        if !self.holding
            && self.pose.running_factor() > 0.02
            && self.pose.driving_factor() < 0.5
            && self.pose.seated_factor() < 0.5
        {
            self.pose.arm(self.side, MartialStyle::Unarmed).first_person_run()
        } else {
            self.inner.joints()
        }
    }
}

/// Pure-OOP `ArmPosture` decorator presenting a gripped handheld tool in first-person view (`4` fields).
#[derive(Clone, Copy)]
pub struct FirstPersonToolArm<'a, A: ArmPosture> {
    inner: A,
    pose: &'a BodyPose,
    side: f32,
    martial: MartialStyle,
}

impl<'a, A: ArmPosture> FirstPersonToolArm<'a, A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A, pose: &'a BodyPose, side: f32, martial: MartialStyle) -> Self {
        Self { inner, pose, side, martial }
    }
}

impl<A: ArmPosture> ArmPosture for FirstPersonToolArm<'_, A> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        if !matches!(self.martial, MartialStyle::Unarmed) && self.pose.driving_factor() < 0.5 {
            self.pose.arm(self.side, self.martial).first_person()
        } else {
            self.inner.joints()
        }
    }
}

/// Pure-OOP `ArmPosture` decorator framing a held tool beside the open satchel grid without overlap (`4` fields).
#[derive(Clone, Copy)]
pub struct SatchelFramedArm<'a, A: ArmPosture> {
    inner: A,
    pose: &'a BodyPose,
    side: f32,
    active: bool,
}

impl<'a, A: ArmPosture> SatchelFramedArm<'a, A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: A, pose: &'a BodyPose, side: f32, active: bool) -> Self {
        Self { inner, pose, side, active }
    }
}

impl<A: ArmPosture> ArmPosture for SatchelFramedArm<'_, A> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        if !self.active {
            return self.inner.joints();
        }
        let vf = self.pose.view_frame();
        let raw = vf.shifted(self.side * 0.420, -0.260, 0.560).yawed(-self.side * 0.05);
        let shoulder_w = vf.point(self.side * 0.500, -0.560, 0.420);
        let elbow_w = raw.point(self.side * 0.032, -0.155, -0.140);
        let wrist_w = raw.point(0.0, 0.0, 0.0);
        let hand_dir = (wrist_w - raw.point(self.side * 0.010, 0.030, -0.220)).normalize();
        let hand_up = (raw.point(1.0, -self.side * 0.06, 0.0) - wrist_w).cross(hand_dir).normalize();
        let frame = LimbFrame::new(wrist_w, hand_dir.cross(hand_up).normalize(), hand_up, hand_dir);
        (shoulder_w, elbow_w, frame, (wrist_w - elbow_w).length())
    }
}
