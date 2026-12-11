use std::f32::consts::TAU;
use glam::{Vec2, Vec3};
use crate::{MeshTarget, Quad};

const TILE_LIFT: f32 = 0.0035;

/// Stack-allocated convex 2D polygon clipped against a face boundary (`2` fields, zero heap allocations).
#[derive(Clone, Copy)]
pub(super) struct ClippedPoly {
    pts: [Vec2; 12],
    len: usize,
}

impl ClippedPoly {
    const fn empty() -> Self {
        Self { pts: [Vec2::ZERO; 12], len: 0 }
    }

    pub(super) fn regular_hex(center: Vec2, radius: f32) -> Self {
        let mut poly = Self::empty();
        for i in 0..6 {
            let angle = (i as f32) * (TAU / 6.0) + TAU / 12.0;
            poly.pts[i] = center + Vec2::new(angle.cos(), angle.sin()) * radius;
        }
        poly.len = 6;
        poly
    }

    pub(super) fn clip_half_plane(self, edge_a: Vec2, edge_b: Vec2) -> Self {
        if self.len < 3 {
            return Self::empty();
        }
        let dir = edge_b - edge_a;
        let mut out = Self::empty();
        let mut prev = self.pts[self.len - 1];
        let mut prev_in = dir.perp_dot(prev - edge_a) >= -1e-5;
        for i in 0..self.len {
            let curr = self.pts[i];
            let curr_in = dir.perp_dot(curr - edge_a) >= -1e-5;
            if prev_in != curr_in {
                let d0 = dir.perp_dot(prev - edge_a);
                let d1 = dir.perp_dot(curr - edge_a);
                let denom = d0 - d1;
                if denom.abs() > 1e-6 && out.len < 12 {
                    let t = (d0 / denom).clamp(0.0, 1.0);
                    out.pts[out.len] = prev.lerp(curr, t);
                    out.len += 1;
                }
            }
            if curr_in && out.len < 12 {
                out.pts[out.len] = curr;
                out.len += 1;
            }
            prev = curr;
            prev_in = curr_in;
        }
        out
    }

    pub(super) const fn populated(self) -> bool {
        self.len >= 3
    }

    pub(super) fn emit_on_plane(
        self,
        origin: Vec3,
        right: Vec3,
        up: Vec3,
        normal: Vec3,
        color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        if !self.populated() {
            return;
        }
        let lift = origin + normal * TILE_LIFT;
        let to_world = |p: Vec2| lift + right * p.x + up * p.y;
        let p0 = to_world(self.pts[0]);
        let mut i = 1;
        while i + 1 < self.len {
            let p1 = to_world(self.pts[i]);
            let p2 = to_world(self.pts[i + 1]);
            let p3 = if i + 2 < self.len { to_world(self.pts[i + 2]) } else { p2 };
            target.push_quad(Quad::new(p0, p1, p2, p3, normal, color));
            i += 2;
        }
    }
}
