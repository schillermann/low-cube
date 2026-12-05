use glam::Vec3;
use crate::block::{BlockMedium, GridCell};

/// Targeted 3D voxel block face resolved by a planetary sight ray (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AimedFace {
    center: Vec3,
    normal: Vec3,
    axes: (Vec3, Vec3),
    medium: BlockMedium,
}

impl AimedFace {
    /// Half-width of a single `0.5 m` voxel block face.
    pub const HALF_SPAN: f32 = GridCell::SPAN * 0.5;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(center: Vec3, normal: Vec3, axes: (Vec3, Vec3), medium: BlockMedium) -> Self {
        Self { center, normal, axes, medium }
    }

    pub fn translated(self, delta: Vec3) -> Self {
        Self::new(self.center + delta, self.normal, self.axes, self.medium)
    }

    pub const fn medium(self) -> BlockMedium {
        self.medium
    }

    /// Normal lift clearing protruding 3D relief (`MeadowCrown` `0.048 m`, `CrustVault` `0.030 m`, `PlanedPlanks` `0.010 m`).
    pub const fn surface_clearance(self) -> f32 {
        match self.medium {
            BlockMedium::TurfEarth => 0.056,
            BlockMedium::CrustRock => 0.036,
            med if med.mineral_ore() => 0.036,
            _ => 0.018,
        }
    }

    pub fn transfer<R>(self, f: impl FnOnce(Vec3, Vec3, (Vec3, Vec3), BlockMedium) -> R) -> R {
        f(self.center, self.normal, self.axes, self.medium)
    }

    /// Evaluates a world-space point on this face at normalized coordinates `(su, sv)` in `[-1, 1]` lifted along `normal`.
    pub fn surface_point(self, su: f32, sv: f32, lift: f32) -> Vec3 {
        let (ax, ay) = self.axes;
        self.center + ax * (su * Self::HALF_SPAN) + ay * (sv * Self::HALF_SPAN) + self.normal * lift
    }

    /// Computes the four outward-wound world-space corners of this face with optional `inset` and `lift`.
    pub fn corners(self, inset: f32, lift: f32) -> [Vec3; 4] {
        let reach = (Self::HALF_SPAN - inset).max(0.01);
        let (ax, ay) = self.axes;
        let base = self.center + self.normal * lift;
        let c0 = base - ax * reach - ay * reach;
        let c1 = base + ax * reach - ay * reach;
        let c2 = base + ax * reach + ay * reach;
        let c3 = base - ax * reach + ay * reach;
        if (c1 - c0).cross(c3 - c0).dot(self.normal) >= 0.0 {
            [c0, c1, c2, c3]
        } else {
            [c0, c3, c2, c1]
        }
    }
}
