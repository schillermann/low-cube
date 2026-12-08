use glam::Vec3;
use crate::attire::{BodyPose, StrideRhythm};
use crate::posture::AvatarPosture;
use super::super::body::AvatarBody;
use super::super::gear::AvatarGear;
use super::super::sight::AvatarSight;

/// Narrow polymorphic contract producing a living `BodyPose` composed via decorators.
pub(super) trait PoseSource {
    fn pose(&self) -> BodyPose;
}

/// Leaf `PoseSource` deriving an unshaped planetary `BodyPose` from sight horizon, position, posture, and gait (`4` fields).
#[derive(Clone, Copy)]
pub(super) struct HorizonPose<'a> {
    sight: &'a AvatarSight,
    position: Vec3,
    posture: AvatarPosture,
    rhythm: StrideRhythm,
}

impl<'a> HorizonPose<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        sight: &'a AvatarSight,
        position: Vec3,
        posture: AvatarPosture,
        rhythm: StrideRhythm,
    ) -> Self {
        Self { sight, position, posture, rhythm }
    }
}

impl PoseSource for HorizonPose<'_> {
    fn pose(&self) -> BodyPose {
        self.sight.body_pose(self.position, self.posture, self.rhythm)
    }
}

/// `PoseSource` decorator shaping an avatar pose for seated cockpit, steering, or rocket-helm kinematics (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct VehicleShapedPose<'a, P> {
    origin: P,
    body: &'a AvatarBody,
}

impl<'a, P> VehicleShapedPose<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: P, body: &'a AvatarBody) -> Self {
        Self { origin, body }
    }
}

impl<P: PoseSource> PoseSource for VehicleShapedPose<'_, P> {
    fn pose(&self) -> BodyPose {
        self.body.shape_pose(self.origin.pose())
    }
}

/// `PoseSource` decorator applying the avatar's `CrewPhysique` scaling once at the source of truth (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct AttireScaledPose<'a, P> {
    origin: P,
    gear: &'a AvatarGear,
}

impl<'a, P> AttireScaledPose<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: P, gear: &'a AvatarGear) -> Self {
        Self { origin, gear }
    }
}

impl<P: PoseSource> PoseSource for AttireScaledPose<'_, P> {
    fn pose(&self) -> BodyPose {
        self.gear.stage().scale_pose(self.origin.pose())
    }
}
