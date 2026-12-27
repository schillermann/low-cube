use glam::Vec3;
use crate::{MeshTarget, Quad};
use super::PodMount;

pub(super) const ALLOY_BODY: Vec3 = Vec3::new(0.76, 0.79, 0.84);
pub(super) const ALLOY_TRIM: Vec3 = Vec3::new(0.56, 0.60, 0.66);
pub(super) const BEZEL_SLATE: Vec3 = Vec3::new(0.36, 0.39, 0.44);
const SAPPHIRE_RIM: Vec3 = Vec3::new(0.16, 0.78, 0.98);
const SAPPHIRE_CROWN: Vec3 = Vec3::new(0.40, 0.95, 1.00);
const RUBY_TALLY: Vec3 = Vec3::new(0.98, 0.20, 0.18);

/// Focused 1-method contract for polymorphic rocket camera pod silhouettes.
pub(super) trait SensorPod {
    fn emit(&self, mount: PodMount, target: &mut dyn MeshTarget);
}

/// `SensorPod` decorator affixing the glowing ruby tally status LED onto any camera pod (`3` fields).
pub(super) struct TallyLampPod<P> {
    origin: P,
    z_span: (f32, f32),
    depth_span: (f32, f32),
}

impl<P> TallyLampPod<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: P, z_span: (f32, f32), depth_span: (f32, f32)) -> Self {
        Self { origin, z_span, depth_span }
    }
}

impl<P: SensorPod> SensorPod for TallyLampPod<P> {
    fn emit(&self, mount: PodMount, target: &mut dyn MeshTarget) {
        self.origin.emit(mount, target);
        let w = 0.016;
        let a0 = mount.point(self.depth_span.0, -w, self.z_span.0);
        let a1 = mount.point(self.depth_span.0, w, self.z_span.0);
        let b1 = mount.point(self.depth_span.1, w, self.z_span.1);
        let b0 = mount.point(self.depth_span.1, -w, self.z_span.1);
        let norm = (a1 - a0).cross(b0 - a0).normalize_or_zero();
        target.push_quad(Quad::glowing(a0, a1, b1, b0, norm, RUBY_TALLY, 0.96));
    }
}

/// Stealth-faceted half-block (`0.25 m`) V2 rocket camera pod matching the MCRN Dart nose and keel fin (`0` fields).
pub(super) struct StealthApexPod;

impl StealthApexPod {
    pub(super) const fn new() -> Self {
        Self
    }

    fn emit_square_frustum(
        mount: PodMount,
        z_span: (f32, f32),
        hw: (f32, f32),
        col: Vec3,
        glow: f32,
        caps: (bool, bool),
        target: &mut dyn MeshTarget,
    ) {
        let corners = [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let lo = corners.map(|(fx, sx)| mount.point(fx * hw.0, sx * hw.0, z_span.0));
        let hi = corners.map(|(fx, sx)| mount.point(fx * hw.1, sx * hw.1, z_span.1));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let norm = (lo[j] - lo[i]).cross(hi[i] - lo[i]).normalize_or_zero();
            target.push_quad(Quad::glowing(lo[i], lo[j], hi[j], hi[i], norm, col, glow));
        }
        if caps.0 {
            mount.emit_axial_quad([lo[0], lo[3], lo[2], lo[1]], false, col, glow, target);
        }
        if caps.1 {
            mount.emit_axial_quad([hi[0], hi[1], hi[2], hi[3]], true, col, glow, target);
        }
    }
}

impl SensorPod for StealthApexPod {
    fn emit(&self, mount: PodMount, target: &mut dyn MeshTarget) {
        Self::emit_square_frustum(mount, (0.000, 0.032), (0.250, 0.230), ALLOY_BODY, 0.0, (true, false), target);
        Self::emit_square_frustum(mount, (0.032, 0.056), (0.230, 0.214), ALLOY_TRIM, 0.0, (false, false), target);
        Self::emit_square_frustum(mount, (0.056, 0.160), (0.214, 0.130), ALLOY_BODY, 0.0, (false, false), target);
        Self::emit_square_frustum(mount, (0.160, 0.192), (0.130, 0.104), BEZEL_SLATE, 0.0, (false, true), target);
        Self::emit_square_frustum(mount, (0.192, 0.228), (0.096, 0.062), SAPPHIRE_RIM, 0.88, (false, false), target);
        Self::emit_square_frustum(mount, (0.228, 0.250), (0.062, 0.026), SAPPHIRE_CROWN, 0.96, (false, true), target);
    }
}
