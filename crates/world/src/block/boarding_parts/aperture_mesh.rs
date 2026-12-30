use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::timber_grain::BlockMedium;
use super::super::wedge::WedgeHeading;
use super::dock_lintels::{FactionLintel, HatchFaction};
use super::{
    CHARCOAL, FRAME_JAMB, FRAME_RECESS, FRAME_WALL, GUNMETAL, HATCH_EMERALD, HATCH_SPAN_HEIGHT,
    RAIL_STEEL,
};

const COLLAR_LIP: f32 = 0.04;
const COLLAR_CHEEK: f32 = 0.006;
const LEAF_INSET: f32 = 0.01;
const LEAF_THICKNESS: f32 = 0.085;

/// Recessed airlock bulkhead 3D sculpture emitting frame, collar, sliding/sinking leaf, and seal LED (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ApertureSculpture {
    u_span: (f32, f32),
    v_span: (f32, f32),
    y_span: (f32, f32),
    heading: WedgeHeading,
}

impl ApertureSculpture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        u_span: (f32, f32),
        v_span: (f32, f32),
        y_span: (f32, f32),
        heading: WedgeHeading,
    ) -> Self {
        Self { u_span, v_span, y_span, heading }
    }

    fn emit_side_bars(
        &self,
        ((u0, u1), (v0, v1), (y0, y1)): ((f32, f32), (f32, f32), (f32, f32)),
        width: f32,
        (c0, c1, cap): (Vec3, Vec3, bool),
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        if matches!(self.heading, WedgeHeading::North | WedgeHeading::South) {
            BlockMedium::emit_box(u0, u0 + width, v0, v1, y0, y1, frame, c0, c1, cap, target);
            BlockMedium::emit_box(u1 - width, u1, v0, v1, y0, y1, frame, c0, c1, cap, target);
        } else {
            BlockMedium::emit_box(u0, u1, v0, v0 + width, y0, y1, frame, c0, c1, cap, target);
            BlockMedium::emit_box(u0, u1, v1 - width, v1, y0, y1, frame, c0, c1, cap, target);
        }
    }

    const fn door_top(&self) -> f32 {
        self.y_span.0 + HATCH_SPAN_HEIGHT
    }

    pub(super) fn emit_frame(&self, accent: Vec3, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        let door_top = self.door_top();
        BlockMedium::emit_box(fu0, fu1, fv0, fv1, bot, bot + FRAME_WALL, frame, CHARCOAL, accent, true, target);
        BlockMedium::emit_box(fu0, fu1, fv0, fv1, door_top, top, frame, CHARCOAL, accent, true, target);
        let y_mid = (bot + FRAME_WALL, door_top);
        self.emit_side_bars((self.u_span, self.v_span, y_mid), FRAME_JAMB, (CHARCOAL, GUNMETAL, true), frame, target);
    }

    pub(super) fn emit_recess_collar(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (bot, top)) = (self.u_span, self.v_span, self.y_span);
        let (ru0, ru1, rv0, rv1) = match self.heading {
            WedgeHeading::East => (fu1, fu1 + FRAME_RECESS, fv0, fv1),
            WedgeHeading::West => (fu0 - FRAME_RECESS, fu0, fv0, fv1),
            WedgeHeading::North => (fu0, fu1, fv1, fv1 + FRAME_RECESS),
            WedgeHeading::South => (fu0, fu1, fv0 - FRAME_RECESS, fv0),
        };
        BlockMedium::emit_box(ru0, ru1, rv0, rv1, bot, bot + COLLAR_LIP, frame, GUNMETAL, CHARCOAL, true, target);
        BlockMedium::emit_box(ru0, ru1, rv0, rv1, top - COLLAR_LIP, top, frame, GUNMETAL, CHARCOAL, true, target);
        let y_mid = (bot + COLLAR_LIP, top - COLLAR_LIP);
        self.emit_side_bars(((ru0, ru1), (rv0, rv1), y_mid), COLLAR_CHEEK, (GUNMETAL, CHARCOAL, true), frame, target);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_recessed_panel(
        &self,
        inward: f32,
        slide: f32,
        drop: f32,
        stripe: Vec3,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let ((fu0, fu1), (fv0, fv1), (bot, _)) = (self.u_span, self.v_span, self.y_span);
        let (y_floor, y_top) = (bot + FRAME_WALL, self.door_top());
        let visible_top = y_top - drop;
        if visible_top <= y_floor + 0.004 {
            return;
        }
        let outer = LEAF_INSET + inward;
        let inner = outer + LEAF_THICKNESS;
        let (du0, du1, dv0, dv1) = match self.heading {
            WedgeHeading::East => (fu1 - inner, fu1 - outer, fv0 + FRAME_JAMB + slide, fv1 - FRAME_JAMB + slide),
            WedgeHeading::West => (fu0 + outer, fu0 + inner, fv0 + FRAME_JAMB - slide, fv1 - FRAME_JAMB - slide),
            WedgeHeading::North => (fu0 + FRAME_JAMB + slide, fu1 - FRAME_JAMB + slide, fv1 - inner, fv1 - outer),
            WedgeHeading::South => (fu0 + FRAME_JAMB - slide, fu1 - FRAME_JAMB - slide, fv0 + outer, fv0 + inner),
        };
        BlockMedium::emit_box(du0, du1, dv0, dv1, y_floor, visible_top, frame, GUNMETAL, CHARCOAL, true, target);
        let mid_y = (y_floor + y_top) * 0.5 - drop;
        let (sy0, sy1) = ((mid_y - 0.04).max(y_floor), (mid_y + 0.04).min(visible_top));
        if sy1 > sy0 + 0.002 {
            BlockMedium::emit_box(du0, du1, dv0, dv1, sy0, sy1, frame, stripe, stripe, false, target);
        }
    }

    pub(super) fn emit_seal_led(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1)) = (self.u_span, self.v_span);
        let y1 = self.door_top();
        let (near, far) = (FRAME_JAMB + 0.06, FRAME_JAMB + 0.16);
        let led_inset = LEAF_INSET - 0.002;
        let (lu0, lu1, lv0, lv1, led_n) = match self.heading {
            WedgeHeading::East => (fu1 - led_inset, fu1 - led_inset, fv1 - far, fv1 - near, frame.tangent()),
            WedgeHeading::West => (fu0 + led_inset, fu0 + led_inset, fv0 + near, fv0 + far, -frame.tangent()),
            WedgeHeading::North => (fu0 + near, fu0 + far, fv1 - led_inset, fv1 - led_inset, frame.bitangent()),
            WedgeHeading::South => (fu1 - far, fu1 - near, fv0 + led_inset, fv0 + led_inset, -frame.bitangent()),
        };
        let (p0, p1, p2, p3) = (
            frame.point_at(lu0, lv0, y1 - 0.14),
            frame.point_at(lu1, lv1, y1 - 0.14),
            frame.point_at(lu1, lv1, y1 - 0.06),
            frame.point_at(lu0, lv0, y1 - 0.06),
        );
        target.push_quad(Quad::glowing(p0, p1, p2, p3, led_n, HATCH_EMERALD, 0.90));
    }

    pub(super) fn emit_floor_pocket_slot(&self, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((fu0, fu1), (fv0, fv1), (bot, _)) = (self.u_span, self.v_span, self.y_span);
        let (outer, inner) = (LEAF_INSET + 0.12, LEAF_INSET + 0.14 + LEAF_THICKNESS + 0.02);
        let (su0, su1, sv0, sv1) = match self.heading {
            WedgeHeading::East => (fu1 - inner, fu1 - outer, fv0 + FRAME_JAMB - 0.02, fv1 - FRAME_JAMB + 0.02),
            WedgeHeading::West => (fu0 + outer, fu0 + inner, fv0 + FRAME_JAMB - 0.02, fv1 - FRAME_JAMB + 0.02),
            WedgeHeading::North => (fu0 + FRAME_JAMB - 0.02, fu1 - FRAME_JAMB + 0.02, fv1 - inner, fv1 - outer),
            WedgeHeading::South => (fu0 + FRAME_JAMB - 0.02, fu1 - FRAME_JAMB + 0.02, fv0 + outer, fv0 + inner),
        };
        BlockMedium::emit_box(su0, su1, sv0, sv1, bot, bot + FRAME_WALL, frame, CHARCOAL, GUNMETAL, true, target);
        let y_mid = (bot + FRAME_WALL, self.door_top());
        self.emit_side_bars(((su0, su1), (sv0, sv1), y_mid), 0.018, (RAIL_STEEL, GUNMETAL, false), frame, target);
    }

    pub(super) fn emit_docking_collar(&self, faction: HatchFaction, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        FactionLintel::new(self.u_span, self.v_span, self.y_span, self.heading).emit(faction, frame, target);
    }
}
