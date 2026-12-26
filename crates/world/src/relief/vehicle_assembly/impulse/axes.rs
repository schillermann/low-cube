use glam::Vec3;
use super::super::super::craft_entity::CraftPose;

/// Polymorphic spacecraft flight-guidance computer state (`Engaged` SAS + gyro vs. `Manual` raw vacuum inertia).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttitudeGuidance {
    Engaged,
    Manual,
}

impl AttitudeGuidance {
    pub const fn engaged(self) -> bool {
        matches!(self, Self::Engaged)
    }

    pub const fn toggled(self) -> Self {
        match self {
            Self::Engaged => Self::Manual,
            Self::Manual => Self::Engaged,
        }
    }
}

/// Orthonormal ship-local `(right, up, forward)` basis resolved from a `CraftPose` (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct CockpitAxes {
    right: Vec3,
    up: Vec3,
    fwd: Vec3,
}

impl CockpitAxes {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(right: Vec3, up: Vec3, fwd: Vec3) -> Self {
        Self { right, up, fwd }
    }

    pub fn from_pose(pose: CraftPose) -> Self {
        let up = pose.normal().normalize_or_zero();
        let raw_fwd = pose.heading();
        let fwd = (raw_fwd - up * raw_fwd.dot(up)).normalize_or_zero();
        let right = fwd.cross(up).normalize_or_zero();
        Self::new(right, up, fwd)
    }

    pub(super) const fn up_axis(self) -> Vec3 {
        self.up
    }

    pub fn to_world(self, local: Vec3) -> Vec3 {
        self.right * local.x + self.up * local.y + self.fwd * local.z
    }

    pub fn to_local(self, world: Vec3) -> Vec3 {
        Vec3::new(world.dot(self.right), world.dot(self.up), world.dot(self.fwd))
    }
}
