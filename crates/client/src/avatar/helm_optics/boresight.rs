use glam::Vec3;
use crate::menu::ScreenPoint;
use super::super::sight::AvatarSight;

/// Polymorphic optical telescope magnification stages for spacecraft hull cameras (`1×`, `6×`, `24×`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum OpticZoom {
    Wide,
    Medium,
    Telephoto,
}

impl OpticZoom {
    pub(super) const fn cycled(self) -> Self {
        match self {
            Self::Wide => Self::Medium,
            Self::Medium => Self::Telephoto,
            Self::Telephoto => Self::Wide,
        }
    }

    pub(in super::super) const fn factor(self) -> f32 {
        match self {
            Self::Wide => 1.0,
            Self::Medium => 6.0,
            Self::Telephoto => 24.0,
        }
    }
}

/// Immutable 3D gimbaled camera lens and fixed physical hull boresight target (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct HullBoresight {
    eye: Vec3,
    aimed_fwd: Vec3,
    aimed_up: Vec3,
    aim_world: Vec3,
}

impl HullBoresight {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(eye: Vec3, aimed_fwd: Vec3, aimed_up: Vec3, aim_world: Vec3) -> Self {
        Self { eye, aimed_fwd, aimed_up, aim_world }
    }

    pub(in super::super) fn lens_with_zoom(self, zoom: OpticZoom) -> (Vec3, Vec3, Vec3, f32) {
        (self.eye, self.aimed_fwd, self.aimed_up, zoom.factor())
    }

    pub(super) fn sight_rays(self) -> ((Vec3, Vec3), (Vec3, Vec3)) {
        ((self.eye, (self.aim_world - self.eye).normalize_or_zero()), (self.eye, self.aimed_fwd))
    }

    pub(super) fn reticle_point(self, sight: &AvatarSight, aspect: f32, zoom: OpticZoom) -> ScreenPoint {
        let ndc = sight
            .project_zoomed_lens(aspect, self.lens_with_zoom(zoom))
            .project_point3(self.aim_world);
        ScreenPoint::new(ndc.x.clamp(-0.96, 0.96), ndc.y.clamp(-0.96, 0.96))
    }
}
