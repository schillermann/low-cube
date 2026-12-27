mod stealth_apex;

use std::f32::consts::PI;
use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::mold::MoldArchetype;
use super::super::wedge::WedgeHeading;
use self::stealth_apex::{
    SensorPod, StealthApexPod, TallyLampPod, ALLOY_BODY, ALLOY_TRIM, BEZEL_SLATE,
};

/// Mounting orientation of an aerodynamic `RocketCamera` pod toggled via mouse wheel scroll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorPodAxis {
    NoseCone,
    BellyPod,
    SideFairing(WedgeHeading),
}

impl SensorPodAxis {
    /// Resolves nose-cone zenith (`0`), belly nadir (`1`), or lateral fairing (`2`) from archetype and heading.
    pub const fn from_mold(archetype: MoldArchetype, heading: WedgeHeading) -> Self {
        match archetype.code() % 3 {
            0 => Self::NoseCone,
            1 => Self::BellyPod,
            _ => Self::SideFairing(heading),
        }
    }

    /// Sorting rank placing nose-cone cameras first (`2`), belly landing pods second (`1`), and side pods third (`0`).
    pub const fn channel_rank(self) -> u8 {
        match self {
            Self::NoseCone => 2,
            Self::BellyPod => 1,
            Self::SideFairing(_) => 0,
        }
    }

    /// Optical `(eye_offset_from_cell_base, forward, up)` ray in the craft's local `SurfaceFrame`.
    pub fn lens_ray(self, cell: GridCell, base_elev: f32, col_top: f32, col_bottom: f32, ship_fwd: Vec3, frame: &SurfaceFrame) -> (Vec3, Vec3, Vec3) {
        let (uc, vc) = cell.center();
        let ship_up = frame.normal().normalize_or_zero();
        let base = frame.point_at(uc, vc, base_elev);
        match self {
            Self::NoseCone => {
                let lift = 0.615_f32.max(col_top - base_elev + 0.115);
                (base + ship_up * lift, ship_up, -ship_fwd)
            }
            Self::BellyPod => {
                let lens_h = if col_bottom < base_elev - 0.05 {
                    (col_bottom - 0.25).max(0.20)
                } else {
                    base_elev + 0.20
                };
                (frame.point_at(uc, vc, lens_h), -ship_up, ship_fwd)
            }
            Self::SideFairing(heading) => {
                let out_dir = -heading.forward_vector(frame).normalize_or_zero();
                (base + ship_up * 0.25 + out_dir * 0.15, out_dir, ship_up)
            }
        }
    }
}

/// Orthonormal mounting basis for rocket camera pods (`4` fields).
#[derive(Clone, Copy)]
pub(super) struct PodMount {
    origin: Vec3,
    axis: Vec3,
    front: Vec3,
    side: Vec3,
}

impl PodMount {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: Vec3, axis: Vec3, front: Vec3, side: Vec3) -> Self {
        Self { origin, axis, front, side }
    }

    fn aligned(origin: Vec3, axis: Vec3, ref_up: Vec3) -> Self {
        let unit_axis = axis.normalize_or_zero();
        let front = unit_axis.cross(ref_up).normalize_or_zero();
        let side = unit_axis.cross(front).normalize_or_zero();
        Self::new(origin, unit_axis, front, side)
    }

    pub(super) fn point(self, f: f32, s: f32, z: f32) -> Vec3 {
        self.origin + self.front * f + self.side * s + self.axis * z
    }

    pub(super) fn emit_axial_quad(self, corners: [Vec3; 4], outward: bool, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let norm = if outward { self.axis } else { -self.axis };
        target.push_quad(Quad::glowing(corners[0], corners[1], corners[2], corners[3], norm, col, glow));
    }

    fn emit_radial_frustum(
        self,
        z_span: (f32, f32),
        radii: (f32, f32),
        col: Vec3,
        glow: f32,
        caps: (bool, bool),
        target: &mut dyn MeshTarget,
    ) {
        let (segs, step) = (8usize, (2.0 * PI) / 8.0);
        let half_step = 0.5 * step;
        let (mid0, mid1) = (self.point(0.0, 0.0, z_span.0), self.point(0.0, 0.0, z_span.1));
        for i in 0..segs {
            let a0_ang = (i as f32) * step - half_step;
            let a1_ang = a0_ang + step;
            let ((s0, c0), (s1, c1)) = (a0_ang.sin_cos(), a1_ang.sin_cos());
            let [a0, a1] = [self.point(c0 * radii.0, s0 * radii.0, z_span.0), self.point(c1 * radii.0, s1 * radii.0, z_span.0)];
            let [b0, b1] = [self.point(c0 * radii.1, s0 * radii.1, z_span.1), self.point(c1 * radii.1, s1 * radii.1, z_span.1)];
            let norm = (a1 - a0).cross(b0 - a0).normalize_or_zero();
            target.push_quad(Quad::glowing(a0, a1, b1, b0, norm, col, glow));
            if caps.0 {
                self.emit_axial_quad([mid0, a1, a0, a0], false, col, glow, target);
            }
            if caps.1 {
                self.emit_axial_quad([mid1, b0, b1, b1], true, col, glow, target);
            }
        }
    }
}

/// Bare-alloy half-block (`0.25 m`) V1 dome rocket camera pod (`0` fields).
struct DomePod;

impl SensorPod for DomePod {
    fn emit(&self, mount: PodMount, target: &mut dyn MeshTarget) {
        let sapphire_rim = Vec3::new(0.16, 0.76, 0.98);
        let sapphire_crown = Vec3::new(0.38, 0.94, 1.00);

        mount.emit_radial_frustum((0.000, 0.022), (0.212, 0.206), ALLOY_TRIM, 0.0, (true, true), target);
        mount.emit_radial_frustum((0.022, 0.076), (0.196, 0.190), BEZEL_SLATE, 0.0, (false, false), target);
        mount.emit_radial_frustum((0.076, 0.094), (0.198, 0.190), ALLOY_TRIM, 0.0, (true, true), target);
        mount.emit_radial_frustum((0.094, 0.182), (0.184, 0.118), ALLOY_BODY, 0.0, (false, false), target);
        mount.emit_radial_frustum((0.182, 0.206), (0.122, 0.104), ALLOY_TRIM, 0.0, (true, true), target);
        mount.emit_radial_frustum((0.206, 0.234), (0.094, 0.064), sapphire_rim, 0.88, (false, false), target);
        mount.emit_radial_frustum((0.234, 0.250), (0.064, 0.026), sapphire_crown, 0.96, (false, true), target);
    }
}

/// Sculpted half-block (`0.25 m`) rocket camera pod composing `TallyLampPod` over V1 `DomePod` or V2 `StealthApexPod` (`2` fields).
pub struct RocketCameraMesh {
    axis: SensorPodAxis,
    stealth: bool,
}

impl RocketCameraMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(axis: SensorPodAxis, stealth: bool) -> Self {
        Self { axis, stealth }
    }

    /// Secondary constructor resolving mount axis and V1/V2 profile from a `MoldArchetype` and `WedgeHeading`.
    pub const fn for_archetype(archetype: MoldArchetype, heading: WedgeHeading) -> Self {
        Self::new(SensorPodAxis::from_mold(archetype, heading), archetype.code() % 6 >= 3)
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (uc, vc) = cell.center();
        let (up, tan) = (frame.normal(), frame.tangent());
        let mount = match self.axis {
            SensorPodAxis::NoseCone => PodMount::aligned(frame.point_at(uc, vc, floor_elev), up, tan),
            SensorPodAxis::BellyPod => PodMount::aligned(frame.point_at(uc, vc, floor_elev + 0.50), -up, tan),
            SensorPodAxis::SideFairing(heading) => {
                let out_dir = -heading.forward_vector(frame).normalize_or_zero();
                PodMount::aligned(frame.point_at(uc, vc, floor_elev + 0.25) - out_dir * 0.25, out_dir, up)
            }
        };
        if self.stealth {
            TallyLampPod::new(StealthApexPod::new(), (0.085, 0.108), (0.194, 0.175)).emit(mount, target);
        } else {
            let depth = 0.193 * (PI / 8.0).cos() + 0.003;
            TallyLampPod::new(DomePod, (0.038, 0.058), (depth, depth)).emit(mount, target);
        }
    }
}

#[cfg(test)]
mod tests;
