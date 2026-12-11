use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::boarding_parts::{HatchAperture, HatchAssembly};
use super::timber_grain::BlockMedium;

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.22, 0.25, 0.30);
const SCREEN_NAVY: Vec3 = Vec3::new(0.04, 0.08, 0.13);
const MCRN_ORANGE: Vec3 = Vec3::new(0.86, 0.30, 0.11);
const EXPANSE_CYAN: Vec3 = Vec3::new(0.18, 0.84, 0.98);
const HATCH_EMERALD: Vec3 = Vec3::new(0.20, 0.94, 0.58);
const CYCLE_AMBER: Vec3 = Vec3::new(0.96, 0.62, 0.16);

/// Expanse airlock pressure & lock state driving panel telemetry illumination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AirlockState {
    Sealed,
    Cycling,
    Open,
}

impl AirlockState {
    fn from_progress(progress: f32) -> Self {
        if progress <= 0.01 {
            Self::Sealed
        } else if progress >= 0.99 {
            Self::Open
        } else {
            Self::Cycling
        }
    }

    const fn status_tone(self) -> Vec3 {
        match self {
            Self::Sealed => EXPANSE_CYAN,
            Self::Cycling => CYCLE_AMBER,
            Self::Open => HATCH_EMERALD,
        }
    }

    const fn actuator_tone(self) -> Vec3 {
        match self {
            Self::Sealed => MCRN_ORANGE,
            Self::Cycling => CYCLE_AMBER,
            Self::Open => HATCH_EMERALD,
        }
    }

    const fn telemetry_tone(self) -> Vec3 {
        match self {
            Self::Cycling => CYCLE_AMBER,
            Self::Sealed | Self::Open => EXPANSE_CYAN,
        }
    }

    const fn glow_intensity(self) -> f32 {
        match self {
            Self::Cycling => 0.95,
            Self::Sealed | Self::Open => 0.88,
        }
    }
}

/// Focused contract for an Expanse fixture mounted onto a widened `0.25 m` airlock jamb face.
pub(super) trait JambFixture {
    fn emit_fixture(
        &self,
        mount: JambMount,
        floor: f32,
        interior: bool,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    );
}

/// Planar bulkhead jamb surface coordinate frame for interior or exterior panel mounting (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct JambMount {
    along_u: bool,
    lat_center: f32,
    face_depth: f32,
    outward: f32,
}

impl JambMount {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(along_u: bool, lat_center: f32, face_depth: f32, outward: f32) -> Self {
        Self { along_u, lat_center, face_depth, outward }
    }

    const fn depth_span(self, d0: f32, d1: f32) -> (f32, f32) {
        let a = self.face_depth + self.outward * d0;
        let b = self.face_depth + self.outward * d1;
        if a <= b { (a, b) } else { (b, a) }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_slab(
        self,
        lat0: f32,
        lat1: f32,
        depth0: f32,
        depth1: f32,
        y0: f32,
        y1: f32,
        top_col: Vec3,
        wall_col: Vec3,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let (a0, a1) = (self.lat_center + lat0, self.lat_center + lat1);
        let (d0, d1) = self.depth_span(depth0, depth1);
        let (u0, u1, v0, v1) = if self.along_u { (a0, a1, d0, d1) } else { (d0, d1, a0, a1) };
        BlockMedium::emit_box(u0, u1, v0, v1, y0, y1, frame, top_col, wall_col, true, target);
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_glow(
        self,
        lat0: f32,
        lat1: f32,
        depth: f32,
        y0: f32,
        y1: f32,
        color: Vec3,
        glow: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let (a0, a1) = (self.lat_center + lat0, self.lat_center + lat1);
        let d = self.face_depth + self.outward * depth;
        let (normal, p0, p1, p2, p3) = if self.along_u {
            (
                frame.bitangent() * self.outward,
                frame.point_at(a0, d, y0),
                frame.point_at(a1, d, y0),
                frame.point_at(a1, d, y1),
                frame.point_at(a0, d, y1),
            )
        } else {
            (
                frame.tangent() * self.outward,
                frame.point_at(d, a0, y0),
                frame.point_at(d, a1, y0),
                frame.point_at(d, a1, y1),
                frame.point_at(d, a0, y1),
            )
        };
        if (p1 - p0).cross(p3 - p0).dot(normal) >= 0.0 {
            target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, color, glow));
        } else {
            target.push_quad(Quad::glowing(p0, p3, p2, p1, normal, color, glow));
        }
    }
}

/// Expanse-inspired MCRN airlock control panel mounted flush in the latch-side jamb (`1` field).
struct AirlockPanel {
    state: AirlockState,
}

impl AirlockPanel {
    const fn new(state: AirlockState) -> Self {
        Self { state }
    }
}

impl JambFixture for AirlockPanel {
    fn emit_fixture(
        &self,
        mount: JambMount,
        floor: f32,
        _interior: bool,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let b = floor;
        let (status_col, actuator_col, bar_col, glow) = (
            self.state.status_tone(),
            self.state.actuator_tone(),
            self.state.telemetry_tone(),
            self.state.glow_intensity(),
        );
        // Armored bezel housing and MCRN tactical orange top/bottom collar rails
        mount.emit_slab(-0.085, 0.085, 0.000, 0.014, b + 1.02, b + 1.54, CHARCOAL, GUNMETAL, frame, target);
        mount.emit_slab(-0.082, 0.082, 0.014, 0.020, b + 1.515, b + 1.535, MCRN_ORANGE, MCRN_ORANGE, frame, target);
        mount.emit_slab(-0.082, 0.082, 0.014, 0.020, b + 1.025, b + 1.045, MCRN_ORANGE, MCRN_ORANGE, frame, target);

        // Upper dark-glass LCD telemetry screen with Expanse pressure & lock bars
        mount.emit_slab(-0.068, 0.068, 0.014, 0.017, b + 1.24, b + 1.495, SCREEN_NAVY, CHARCOAL, frame, target);
        mount.emit_glow(-0.056, 0.056, 0.019, b + 1.455, b + 1.482, status_col, glow, frame, target);
        mount.emit_glow(-0.056, 0.042, 0.019, b + 1.395, b + 1.415, bar_col, 0.78, frame, target);
        mount.emit_glow(-0.056, 0.022, 0.019, b + 1.345, b + 1.365, status_col, 0.82, frame, target);
        mount.emit_glow(0.044, 0.056, 0.019, b + 1.345, b + 1.365, actuator_col, 0.90, frame, target);
        mount.emit_glow(-0.056, 0.050, 0.019, b + 1.295, b + 1.315, bar_col, 0.52, frame, target);

        // Lower tactile airlock cycle actuator pad with glowing touch-bar & corner pips
        mount.emit_slab(-0.068, 0.068, 0.014, 0.022, b + 1.06, b + 1.21, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_glow(-0.052, 0.052, 0.024, b + 1.105, b + 1.165, actuator_col, 0.92, frame, target);
        mount.emit_glow(-0.056, -0.042, 0.024, b + 1.072, b + 1.086, status_col, 0.75, frame, target);
        mount.emit_glow(0.042, 0.056, 0.024, b + 1.072, b + 1.086, status_col, 0.75, frame, target);
    }
}

/// Slim Expanse pressure-state indicator strip mounted on the pocket-side jamb (`1` field).
struct JambStatusStrip {
    state: AirlockState,
}

impl JambStatusStrip {
    const fn new(state: AirlockState) -> Self {
        Self { state }
    }
}

impl JambFixture for JambStatusStrip {
    fn emit_fixture(
        &self,
        mount: JambMount,
        floor: f32,
        interior: bool,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let b = floor;
        let d = if interior { 0.008 } else { 0.012 };
        mount.emit_slab(-0.036, 0.036, 0.000, d, b + 1.08, b + 1.48, CHARCOAL, GUNMETAL, frame, target);
        mount.emit_slab(-0.034, 0.034, d, d + 0.004, b + 1.44, b + 1.47, MCRN_ORANGE, MCRN_ORANGE, frame, target);
        mount.emit_slab(-0.034, 0.034, d, d + 0.004, b + 1.09, b + 1.12, MCRN_ORANGE, MCRN_ORANGE, frame, target);
        mount.emit_glow(-0.012, 0.012, d + 0.003, b + 1.15, b + 1.41, self.state.status_tone(), self.state.glow_intensity(), frame, target);
    }
}

/// `HatchAssembly` decorator mounting Expanse airlock control panels on both interior & exterior jamb faces (`2` fields).
pub(super) struct JambPanels<H> {
    inner: H,
    progress: f32,
}

impl<H: HatchAssembly> JambPanels<H> {
    pub(super) const fn new(inner: H, progress: f32) -> Self {
        Self { inner, progress }
    }
}

impl<H: HatchAssembly> HatchAssembly for JambPanels<H> {
    fn emit_hatch(&self, aperture: &HatchAperture, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_hatch(aperture, frame, target);
        let state = AirlockState::from_progress(self.progress);
        aperture.mount_jamb_fixtures(
            &AirlockPanel::new(state),
            &JambStatusStrip::new(state),
            frame,
            target,
        );
    }
}
