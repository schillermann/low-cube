use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::timber_grain::BlockMedium;
use super::super::wedge::WedgeHeading;
use super::{
    CHARCOAL, FRAME_RECESS, GUNMETAL, HATCH_EMERALD, HATCH_SPAN_HEIGHT, LADDER_AMBER, MCRN_ORANGE,
    RAIL_STEEL,
};

const DOCK_PLATE_HALF: f32 = 0.235;
const DOCK_FACE_INSET: f32 = 0.003;
const CERAMIC_WHITE: Vec3 = Vec3::new(0.80, 0.83, 0.87);
const UNN_COBALT: Vec3 = Vec3::new(0.16, 0.36, 0.62);
const UNN_CYAN_SLIT: Vec3 = Vec3::new(0.24, 0.72, 0.90);
const BELTER_GOLD: Vec3 = Vec3::new(0.84, 0.62, 0.14);
const COMMERCIAL_SLATE: Vec3 = Vec3::new(0.46, 0.52, 0.58);
const DEEP_RECESS: Vec3 = Vec3::new(0.06, 0.07, 0.09);

/// Expanse faction architectural style for a `CockpitHatch` / airlock door and its upper 1-block docking lintel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HatchFaction {
    Mcrn,
    Unn,
    Belter,
    Commercial,
}

impl HatchFaction {
    pub const fn from_medium(medium: BlockMedium) -> Self {
        match medium {
            BlockMedium::UnnHatch => Self::Unn,
            BlockMedium::BelterHatch => Self::Belter,
            BlockMedium::CommercialHatch => Self::Commercial,
            _ => Self::Mcrn,
        }
    }

    pub const fn accent_tone(self) -> Vec3 {
        match self {
            Self::Mcrn => MCRN_ORANGE,
            Self::Unn => UNN_COBALT,
            Self::Belter => BELTER_GOLD,
            Self::Commercial => COMMERCIAL_SLATE,
        }
    }
}

/// Faction-styled 1-block (`0.50 m × 0.50 m`) docking lintel sculptor over a hatch header (`4` fields).
#[derive(Clone, Copy)]
pub(super) struct FactionLintel {
    u_span: (f32, f32),
    v_span: (f32, f32),
    y_span: (f32, f32),
    heading: WedgeHeading,
}

impl FactionLintel {
    pub(super) const fn new(
        u_span: (f32, f32),
        v_span: (f32, f32),
        y_span: (f32, f32),
        heading: WedgeHeading,
    ) -> Self {
        Self { u_span, v_span, y_span, heading }
    }

    pub(super) fn emit(self, faction: HatchFaction, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        match faction {
            HatchFaction::Mcrn => self.emit_mcrn(frame, target),
            HatchFaction::Unn => self.emit_unn(frame, target),
            HatchFaction::Belter => self.emit_belter(frame, target),
            HatchFaction::Commercial => self.emit_commercial(frame, target),
        }
    }

    fn header_bounds(self) -> (f32, f32, f32, f32) {
        let lat_mid = if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            (self.u_span.0 + self.u_span.1) * 0.5
        } else {
            (self.v_span.0 + self.v_span.1) * 0.5
        };
        let y0 = self.y_span.0 + HATCH_SPAN_HEIGHT + 0.03;
        let y1 = self.y_span.1 - 0.03;
        (lat_mid, y0, y1, (y0 + y1) * 0.5)
    }

    fn emit_recess_box(
        self,
        lat: (f32, f32),
        y: (f32, f32),
        depth_from_hull: (f32, f32),
        wall: Vec3,
        top: Vec3,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let ((fu0, fu1), (fv0, fv1)) = (self.u_span, self.v_span);
        let (outer, inner) = depth_from_hull;
        let (u0, u1, v0, v1) = match self.heading {
            WedgeHeading::East => (fu1 + FRAME_RECESS - inner, fu1 + FRAME_RECESS - outer, lat.0, lat.1),
            WedgeHeading::West => (fu0 - FRAME_RECESS + outer, fu0 - FRAME_RECESS + inner, lat.0, lat.1),
            WedgeHeading::North => (lat.0, lat.1, fv1 + FRAME_RECESS - inner, fv1 + FRAME_RECESS - outer),
            WedgeHeading::South => (lat.0, lat.1, fv0 - FRAME_RECESS + outer, fv0 - FRAME_RECESS + inner),
        };
        BlockMedium::emit_box(u0, u1, v0, v1, y.0, y.1, frame, wall, top, true, target);
    }

    fn emit_face_quad(
        self,
        lat: (f32, f32),
        y: (f32, f32),
        color: Vec3,
        glow: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let ((fu0, fu1), (fv0, fv1)) = (self.u_span, self.v_span);
        let (u0, u1, v0, v1, n) = match self.heading {
            WedgeHeading::East => (fu1 + FRAME_RECESS - DOCK_FACE_INSET, fu1 + FRAME_RECESS - DOCK_FACE_INSET, lat.0, lat.1, frame.tangent()),
            WedgeHeading::West => (fu0 - FRAME_RECESS + DOCK_FACE_INSET, fu0 - FRAME_RECESS + DOCK_FACE_INSET, lat.1, lat.0, -frame.tangent()),
            WedgeHeading::North => (lat.1, lat.0, fv1 + FRAME_RECESS - DOCK_FACE_INSET, fv1 + FRAME_RECESS - DOCK_FACE_INSET, frame.bitangent()),
            WedgeHeading::South => (lat.0, lat.1, fv0 - FRAME_RECESS + DOCK_FACE_INSET, fv0 - FRAME_RECESS + DOCK_FACE_INSET, -frame.bitangent()),
        };
        let p0 = frame.point_at(u0, v0, y.0);
        let p1 = frame.point_at(u1, v1, y.0);
        let p2 = frame.point_at(u1, v1, y.1);
        let p3 = frame.point_at(u0, v0, y.1);
        target.push_quad(Quad::glowing(p0, p1, p2, p3, n, color, glow));
    }

    /// Variant A: MCRN Mag-Clamp Collar (4 forged corner locking lugs, deep arrestor socket, orange chevrons, micro LEDs).
    fn emit_mcrn(self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (lm, y0, y1, ym) = self.header_bounds();
        let (l0, l1) = (lm - DOCK_PLATE_HALF, lm + DOCK_PLATE_HALF);
        self.emit_recess_box((l0, l1), (y0, y1), (0.018, 0.080), GUNMETAL, CHARCOAL, frame, target);
        self.emit_recess_box((lm - 0.16, lm + 0.16), (y0 + 0.06, y1 - 0.06), (0.030, 0.080), DEEP_RECESS, CHARCOAL, frame, target);
        for &(lx0, lx1) in &[(l0, l0 + 0.085), (l1 - 0.085, l1)] {
            for &(ly0, ly1) in &[(y0, y0 + 0.085), (y1 - 0.085, y1)] {
                self.emit_recess_box((lx0, lx1), (ly0, ly1), (0.005, 0.040), RAIL_STEEL, GUNMETAL, frame, target);
            }
        }
        self.emit_recess_box((lm - 0.075, lm + 0.075), (ym - 0.075, ym + 0.075), (0.012, 0.055), GUNMETAL, RAIL_STEEL, frame, target);
        self.emit_face_quad((lm - 0.065, lm + 0.065), (ym - 0.012, ym + 0.012), MCRN_ORANGE, 0.35, frame, target);
        self.emit_face_quad((lm - 0.012, lm + 0.012), (ym - 0.065, ym + 0.065), MCRN_ORANGE, 0.35, frame, target);
        self.emit_face_quad((l0 - 0.045, l0 - 0.015), (ym - 0.055, ym + 0.055), MCRN_ORANGE, 0.25, frame, target);
        self.emit_face_quad((l1 + 0.015, l1 + 0.045), (ym - 0.055, ym + 0.055), MCRN_ORANGE, 0.25, frame, target);
        self.emit_face_quad((lm - 0.045, lm + 0.045), (y1 - 0.022, y1 - 0.006), LADDER_AMBER, 0.90, frame, target);
        self.emit_face_quad((lm - 0.045, lm + 0.045), (y0 + 0.006, y0 + 0.022), HATCH_EMERALD, 0.85, frame, target);
    }

    /// Variant C: UNN Dual-Jaw Umbilical Port (ceramic-white/cobalt flanks, twin vertical steel clamp rails, umbilical pocket).
    fn emit_unn(self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (lm, y0, y1, ym) = self.header_bounds();
        let (l0, l1) = (lm - DOCK_PLATE_HALF, lm + DOCK_PLATE_HALF);
        for &(sx0, sx1) in &[(lm - 0.72, l0 - 0.02), (l1 + 0.02, lm + 0.72)] {
            self.emit_recess_box((sx0, sx1), (y0, y1), (0.016, 0.080), CERAMIC_WHITE, COMMERCIAL_SLATE, frame, target);
            self.emit_face_quad((sx0 + 0.02, sx1 - 0.02), (y0 + 0.03, y0 + 0.085), UNN_COBALT, 0.15, frame, target);
        }
        self.emit_recess_box((l0, l1), (y0, y1), (0.028, 0.080), DEEP_RECESS, GUNMETAL, frame, target);
        self.emit_recess_box((l0 + 0.02, l0 + 0.095), (y0 + 0.02, y1 - 0.02), (0.005, 0.045), RAIL_STEEL, GUNMETAL, frame, target);
        self.emit_recess_box((l1 - 0.095, l1 - 0.02), (y0 + 0.02, y1 - 0.02), (0.005, 0.045), RAIL_STEEL, GUNMETAL, frame, target);
        self.emit_recess_box((lm - 0.09, lm + 0.09), (ym + 0.045, ym + 0.075), (0.016, 0.045), RAIL_STEEL, GUNMETAL, frame, target);
        self.emit_recess_box((lm - 0.09, lm + 0.09), (ym - 0.075, ym - 0.045), (0.016, 0.045), RAIL_STEEL, GUNMETAL, frame, target);
        self.emit_face_quad((lm - 0.055, lm + 0.055), (y1 - 0.042, y1 - 0.024), UNN_CYAN_SLIT, 0.88, frame, target);
        self.emit_face_quad((lm - 0.055, lm + 0.055), (y0 + 0.024, y0 + 0.042), HATCH_EMERALD, 0.85, frame, target);
    }

    /// Variant B: Tycho Hard-Point Bayonet (industrial ribbed flanks, hazard strips, protruding steel bayonet collar & guide pins).
    fn emit_belter(self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (lm, y0, y1, ym) = self.header_bounds();
        let (l0, l1) = (lm - DOCK_PLATE_HALF, lm + DOCK_PLATE_HALF);
        self.emit_recess_box((l0, l1), (y0, y1), (0.020, 0.080), GUNMETAL, CHARCOAL, frame, target);
        self.emit_recess_box((lm - 0.145, lm + 0.145), (y0 + 0.04, y1 - 0.04), (0.004, 0.036), RAIL_STEEL, GUNMETAL, frame, target);
        self.emit_recess_box((lm - 0.095, lm + 0.095), (y0 + 0.09, y1 - 0.09), (0.026, 0.080), DEEP_RECESS, CHARCOAL, frame, target);
        for &px in &[lm - 0.055, lm + 0.055] {
            self.emit_recess_box((px - 0.016, px + 0.016), (ym - 0.016, ym + 0.016), (0.003, 0.045), RAIL_STEEL, CERAMIC_WHITE, frame, target);
        }
        for &(hx0, hx1) in &[(l0 - 0.045, l0 - 0.012), (l1 + 0.012, l1 + 0.045)] {
            for step in 0..4 {
                let sy0 = y0 + (step as f32) * 0.095;
                let col = if step % 2 == 0 { BELTER_GOLD } else { CHARCOAL };
                self.emit_face_quad((hx0, hx1), (sy0, (sy0 + 0.085).min(y1)), col, if step % 2 == 0 { 0.45 } else { 0.0 }, frame, target);
            }
        }
        self.emit_face_quad((lm - 0.04, lm + 0.04), (y1 - 0.024, y1 - 0.008), LADDER_AMBER, 0.88, frame, target);
    }

    /// Variant D: Heavy Arrestor Plate & Forged Catch Hooks (minimalist matte-charcoal lintel, twin steel catch hooks, amber bar).
    fn emit_commercial(self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (lm, y0, y1, ym) = self.header_bounds();
        let (l0, l1) = (lm - DOCK_PLATE_HALF, lm + DOCK_PLATE_HALF);
        for &(sx0, sx1) in &[(lm - 0.70, l0 - 0.03), (l1 + 0.03, lm + 0.70)] {
            self.emit_recess_box((sx0, sx1), (y0 + 0.04, y1 - 0.04), (0.024, 0.080), GUNMETAL, CHARCOAL, frame, target);
        }
        self.emit_recess_box((l0, l1), (y0, y1), (0.026, 0.080), DEEP_RECESS, CHARCOAL, frame, target);
        self.emit_recess_box((lm - 0.105, lm + 0.105), (y0 + 0.06, y1 - 0.06), (0.012, 0.050), COMMERCIAL_SLATE, RAIL_STEEL, frame, target);
        self.emit_recess_box((l0 + 0.02, l0 + 0.085), (ym - 0.095, ym + 0.095), (0.004, 0.042), RAIL_STEEL, GUNMETAL, frame, target);
        self.emit_recess_box((l1 - 0.085, l1 - 0.02), (ym - 0.095, ym + 0.095), (0.004, 0.042), RAIL_STEEL, GUNMETAL, frame, target);
        self.emit_face_quad((l0 - 0.06, l0 - 0.015), (ym - 0.008, ym + 0.008), CERAMIC_WHITE, 0.35, frame, target);
        self.emit_face_quad((l1 + 0.015, l1 + 0.06), (ym - 0.008, ym + 0.008), CERAMIC_WHITE, 0.35, frame, target);
        self.emit_face_quad((lm - 0.065, lm + 0.065), (y1 - 0.036, y1 - 0.016), LADDER_AMBER, 0.90, frame, target);
    }
}
