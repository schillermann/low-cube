mod exterior;
mod interior;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::boarding_parts::{HatchAperture, HatchAssembly};
use super::timber_grain::BlockMedium;
use self::exterior::ExteriorAirlockPanel;
use self::interior::InteriorAirlockPanel;

pub(super) const CHARCOAL: Vec3 = Vec3::new(0.10, 0.11, 0.13);
pub(super) const SLATE_FACE: Vec3 = Vec3::new(0.16, 0.19, 0.23);
pub(super) const GUNMETAL: Vec3 = Vec3::new(0.24, 0.27, 0.32);
pub(super) const TITANIUM_FRAME: Vec3 = Vec3::new(0.46, 0.50, 0.55);
pub(super) const RAIL_STEEL: Vec3 = Vec3::new(0.58, 0.62, 0.67);
pub(super) const COPPER_TRIM: Vec3 = Vec3::new(0.68, 0.42, 0.22);
pub(super) const CRT_GLASS: Vec3 = Vec3::new(0.05, 0.12, 0.12);
pub(super) const SCREEN_NAVY: Vec3 = Vec3::new(0.04, 0.08, 0.12);
pub(super) const MINT_PHOSPHOR: Vec3 = Vec3::new(0.32, 0.96, 0.78);
pub(super) const EXPANSE_CYAN: Vec3 = Vec3::new(0.20, 0.86, 0.98);
pub(super) const HATCH_EMERALD: Vec3 = Vec3::new(0.22, 0.94, 0.54);
pub(super) const CYCLE_AMBER: Vec3 = Vec3::new(0.96, 0.64, 0.18);
pub(super) const BACKLIT_WHITE: Vec3 = Vec3::new(0.84, 0.90, 0.94);
pub(super) const OVERRIDE_RED: Vec3 = Vec3::new(0.76, 0.18, 0.14);
pub(super) const HAZARD_YELLOW: Vec3 = Vec3::new(0.84, 0.68, 0.16);
pub(super) const MCRN_ORANGE: Vec3 = Vec3::new(0.86, 0.30, 0.11);

/// Airlock pressure & lock state driving interior and exterior panel telemetry illumination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AirlockState {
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

    pub(super) const fn status_tone(self) -> Vec3 {
        match self {
            Self::Sealed => EXPANSE_CYAN,
            Self::Cycling => CYCLE_AMBER,
            Self::Open => HATCH_EMERALD,
        }
    }

    pub(super) const fn outer_hatch_tone(self) -> Vec3 {
        match self {
            Self::Sealed => CYCLE_AMBER,
            Self::Cycling => OVERRIDE_RED,
            Self::Open => HATCH_EMERALD,
        }
    }

    pub(super) const fn chamber_bar_fill(self) -> f32 {
        match self {
            Self::Sealed => 0.84,
            Self::Cycling => 0.46,
            Self::Open => 0.18,
        }
    }

    pub(super) const fn glow_intensity(self) -> f32 {
        match self {
            Self::Cycling => 0.96,
            Self::Sealed | Self::Open => 0.90,
        }
    }
}

/// Focused contract for an airlock fixture mounted onto a widened `0.25 m` jamb face.
pub(super) trait JambFixture {
    fn emit_fixture(
        &self,
        mount: JambMount,
        floor: f32,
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
    pub(super) fn emit_slab(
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
    pub(super) fn emit_glow(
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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_hazard_strip(
        self,
        lat0: f32,
        lat1: f32,
        depth: f32,
        y0: f32,
        y1: f32,
        stripes: usize,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let count = stripes.max(1);
        let step = (lat1 - lat0) / count as f32;
        for idx in 0..count {
            let s0 = lat0 + idx as f32 * step;
            let s1 = s0 + step;
            let col = if idx % 2 == 0 { HAZARD_YELLOW } else { CHARCOAL };
            self.emit_slab(s0, s1, depth, depth + 0.003, y0, y1, col, col, frame, target);
        }
    }
}

/// Slim pressure-state indicator strip mounted on the pocket-side jamb (`2` fields).
struct JambStatusStrip {
    state: AirlockState,
    depth: f32,
}

impl JambStatusStrip {
    const fn new(state: AirlockState, depth: f32) -> Self {
        Self { state, depth }
    }
}

impl JambFixture for JambStatusStrip {
    fn emit_fixture(
        &self,
        mount: JambMount,
        floor: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let b = floor;
        let d = self.depth;
        mount.emit_slab(-0.036, 0.036, 0.000, d, b + 1.08, b + 1.48, CHARCOAL, GUNMETAL, frame, target);
        mount.emit_slab(-0.034, 0.034, d, d + 0.004, b + 1.44, b + 1.47, MCRN_ORANGE, MCRN_ORANGE, frame, target);
        mount.emit_slab(-0.034, 0.034, d, d + 0.004, b + 1.09, b + 1.12, MCRN_ORANGE, MCRN_ORANGE, frame, target);
        mount.emit_glow(-0.012, 0.012, d + 0.003, b + 1.15, b + 1.41, self.state.status_tone(), self.state.glow_intensity(), frame, target);
    }
}

/// `HatchAssembly` decorator mounting dedicated interior & exterior airlock panels on both jamb faces (`2` fields).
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
            &ExteriorAirlockPanel::new(state),
            &InteriorAirlockPanel::new(state),
            &JambStatusStrip::new(state, 0.012),
            &JambStatusStrip::new(state, 0.008),
            frame,
            target,
        );
    }
}
