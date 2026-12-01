use glam::Vec3;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::elevation::ReliefElevation;
use super::palette::ReliefPalette;

const CRACK_LIFT: f32 = 0.004;

/// Dynamic per-frame fracture overlay for active digging cells (`0` terrain/meadow rebuilds, `3` fields).
pub struct CrackOverlay<'a> {
    frame: &'a SurfaceFrame,
    relief: &'a dyn ReliefElevation,
    palette: &'a ReliefPalette,
}

impl<'a> CrackOverlay<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        frame: &'a SurfaceFrame,
        relief: &'a dyn ReliefElevation,
        palette: &'a ReliefPalette,
    ) -> Self {
        Self { frame, relief, palette }
    }

    /// Emits progressive stage `1..=3` fracture bands onto all active digging blocks.
    pub fn emit(&self, target: &mut dyn MeshTarget) {
        let (floor_col, _) = self.palette.inspect_subterranean(|f, w| (f, w));
        let dark = floor_col * 0.28;
        let rim = floor_col * 0.56;
        self.relief.visit_active_cracks(&mut |u, v, layer_step, stage| {
            self.emit_block_cracks(GridCell::new(u, v), layer_step, stage.clamp(1, 3), dark, rim, target);
        });
    }

    fn emit_block_cracks(
        &self,
        cell: GridCell,
        layer_step: i32,
        stage: u8,
        dark: Vec3,
        rim: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let y0 = (layer_step as f32) * GridCell::SPAN;
        let y1 = y0 + GridCell::SPAN;
        let (cu, cv, cy) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5, (y0 + y1) * 0.5);
        let center = self.frame.point_at(cu, cv, cy);
        let (tang, bitan) = self.frame.tangent_at(center);
        let up = self.frame.up_at(center);
        let half = GridCell::SPAN * 0.5 + CRACK_LIFT;
        let faces = [
            (center + up * half, tang, bitan, up),
            (center - up * half, tang, -bitan, -up),
            (center + tang * half, bitan, up, tang),
            (center - tang * half, -bitan, up, -tang),
            (center + bitan * half, -tang, up, bitan),
            (center - bitan * half, tang, up, -bitan),
        ];
        let s = stage as f32;
        let span = 0.08 + s * 0.055;
        let width = 0.014 + s * 0.012;
        for (fc, ax_u, ax_v, norm) in faces {
            Self::push_strip(fc, ax_u * span, ax_v * width, norm, dark, target);
            Self::push_strip(fc, ax_v * span, ax_u * width, norm, dark, target);
            if stage >= 2 {
                let diag_a = (ax_u + ax_v) * (span * 0.62);
                let diag_b = (ax_u - ax_v) * (width * 0.65);
                Self::push_strip(fc, diag_a, diag_b, norm, rim, target);
            }
            if stage >= 3 {
                let diag_a = (ax_u - ax_v) * (span * 0.68);
                let diag_b = (ax_u + ax_v) * (width * 0.70);
                Self::push_strip(fc, diag_a, diag_b, norm, dark, target);
            }
        }
    }

    fn push_strip(center: Vec3, half_len: Vec3, half_w: Vec3, normal: Vec3, color: Vec3, target: &mut dyn MeshTarget) {
        let p0 = center - half_len - half_w;
        let p1 = center + half_len - half_w;
        let p2 = center + half_len + half_w;
        let p3 = center - half_len + half_w;
        target.push_quad(Quad::new(p0, p1, p2, p3, normal, color));
    }
}
