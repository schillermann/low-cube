mod poly;

use glam::{Vec2, Vec3};
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::shape::VoxelShape;
use self::poly::ClippedPoly;

const HEX_RADIUS: f32 = 0.106;
const HEX_GAP: f32 = 0.011;
const SILICA_SEAM: Vec3 = Vec3::new(0.44, 0.46, 0.50);

/// Focused contract emitting a single faceted heatshield surface quad into a `MeshTarget`.
trait ShieldSurface {
    #[allow(clippy::too_many_arguments)]
    fn emit_quad(
        &self,
        v0: Vec3,
        v1: Vec3,
        v2: Vec3,
        v3: Vec3,
        normal: Vec3,
        salt: i32,
        target: &mut dyn MeshTarget,
    );
}

/// Leaf `ShieldSurface` laying down the recessed pale-grey silica thermal expansion seam bed (`0` fields).
#[derive(Clone, Copy)]
struct SilicaSeamSurface;

impl SilicaSeamSurface {
    const fn new() -> Self {
        Self
    }
}

impl ShieldSurface for SilicaSeamSurface {
    fn emit_quad(
        &self,
        v0: Vec3,
        v1: Vec3,
        v2: Vec3,
        v3: Vec3,
        normal: Vec3,
        _salt: i32,
        target: &mut dyn MeshTarget,
    ) {
        target.push_quad(Quad::new(v0, v1, v2, v3, normal, SILICA_SEAM));
    }
}

/// Deterministic matte-charcoal ceramic tile tone for a single `(col, row, salt)` hex cell (`3` fields).
#[derive(Clone, Copy)]
struct TilePigment {
    col: i32,
    row: i32,
    salt: i32,
}

impl TilePigment {
    const fn new(col: i32, row: i32, salt: i32) -> Self {
        Self { col, row, salt }
    }

    const fn tone(self) -> Vec3 {
        let hash = (self.col.wrapping_mul(73) ^ self.row.wrapping_mul(31) ^ self.salt.wrapping_mul(17)).rem_euclid(3);
        match hash {
            0 => Vec3::new(0.13, 0.14, 0.16),
            1 => Vec3::new(0.19, 0.20, 0.22),
            _ => Vec3::new(0.16, 0.155, 0.16),
        }
    }
}

/// Pure-OOP `ShieldSurface` decorator overlaying clipped interlocking hexagonal ceramic TPS tiles (`2` fields).
#[derive(Clone, Copy)]
struct HexTileOverlay<S> {
    origin: S,
    cross_grain: bool,
}

impl<S> HexTileOverlay<S> {
    const fn new(origin: S, cross_grain: bool) -> Self {
        Self { origin, cross_grain }
    }
}

impl<S: ShieldSurface> ShieldSurface for HexTileOverlay<S> {
    fn emit_quad(
        &self,
        v0: Vec3,
        v1: Vec3,
        v2: Vec3,
        v3: Vec3,
        normal: Vec3,
        salt: i32,
        target: &mut dyn MeshTarget,
    ) {
        self.origin.emit_quad(v0, v1, v2, v3, normal, salt, target);
        let right_vec = v1 - v0;
        let right_len = right_vec.length();
        if right_len < 0.04 {
            return;
        }
        let right = right_vec / right_len;
        let up = normal.cross(right).normalize_or_zero();
        if up.length_squared() < 0.5 {
            return;
        }
        let origin = (v0 + v1 + v2 + v3) * 0.25;
        let proj = |p: Vec3| Vec2::new((p - origin).dot(right), (p - origin).dot(up));
        let mut q = [proj(v0), proj(v1), proj(v2), proj(v3)];
        let area = (q[1] - q[0]).perp_dot(q[2] - q[0]) + (q[2] - q[0]).perp_dot(q[3] - q[0]);
        if area < 0.0 {
            q.reverse();
        }
        let (min_x, max_x) = q.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p.x), b.max(p.x)));
        let (min_y, max_y) = q.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p.y), b.max(p.y)));
        let dx = 3.0_f32.sqrt() * HEX_RADIUS;
        let dy = 1.5 * HEX_RADIUS;
        let shift = if self.cross_grain { dx * 0.5 } else { 0.0 };
        let r_min = ((min_y - HEX_RADIUS) / dy).floor() as i32;
        let r_max = ((max_y + HEX_RADIUS) / dy).ceil() as i32;
        let c_min = ((min_x - HEX_RADIUS - dx) / dx).floor() as i32;
        let c_max = ((max_x + HEX_RADIUS + dx) / dx).ceil() as i32;
        let tile_r = HEX_RADIUS - HEX_GAP;
        for row in r_min..=r_max {
            let row_off = if row.rem_euclid(2) != 0 { dx * 0.5 } else { 0.0 };
            let cy = (row as f32) * dy;
            for col in c_min..=c_max {
                let cx = (col as f32) * dx + row_off + shift;
                let mut poly = ClippedPoly::regular_hex(Vec2::new(cx, cy), tile_r);
                for e in 0..4 {
                    let (a, b) = (q[e], q[(e + 1) % 4]);
                    if (b - a).length_squared() > 1e-6 {
                        poly = poly.clip_half_plane(a, b);
                    }
                }
                if poly.populated() {
                    let tone = TilePigment::new(col, row, salt).tone();
                    poly.emit_on_plane(origin, right, up, normal, tone, target);
                }
            }
        }
    }
}

/// Pure-OOP spacecraft hexagonal thermal protection system (TPS) cladding sculptor (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct HexShieldCladding {
    cross_grain: bool,
}

impl HexShieldCladding {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(cross_grain: bool) -> Self {
        Self { cross_grain }
    }

    pub const fn matte_tones(self) -> (Vec3, Vec3) {
        (Vec3::new(0.16, 0.17, 0.19), Vec3::new(0.13, 0.14, 0.16))
    }

    fn surface(self) -> HexTileOverlay<SilicaSeamSurface> {
        HexTileOverlay::new(SilicaSeamSurface::new(), self.cross_grain)
    }

    pub fn emit_cube(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1), top) = (cell.u_bounds(), cell.v_bounds(), floor_elev + 0.5);
        let (n, t, b) = (frame.normal(), frame.tangent(), frame.bitangent());
        let [b0, b1, b2, b3] = [
            frame.point_at(u0, v0, floor_elev), frame.point_at(u1, v0, floor_elev),
            frame.point_at(u1, v1, floor_elev), frame.point_at(u0, v1, floor_elev),
        ];
        let [p0, p1, p2, p3] = [
            frame.point_at(u0, v0, top), frame.point_at(u1, v0, top),
            frame.point_at(u1, v1, top), frame.point_at(u0, v1, top),
        ];
        let surface = self.surface();
        let faces = [
            (p0, p1, p2, p3, n, 1), (b0, b3, b2, b1, -n, 2),
            (b0, b1, p1, p0, -b, 3), (p3, p2, b2, b3, b, 4),
            (b3, b0, p0, p3, -t, 5), (b1, b2, p2, p1, t, 6),
        ];
        for (a, c, d, e, norm, salt) in faces {
            surface.emit_quad(a, c, d, e, norm, salt, target);
        }
    }

    pub fn emit_shaped(
        &self,
        inner: &dyn VoxelShape,
        cell: GridCell,
        floor_elev: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        let mut tiled = HexFacetTarget::new(target, self.surface());
        inner.emit_shape(cell, floor_elev, frame, SILICA_SEAM, &mut tiled);
        if inner.flat_base_envelope() {
            let [b0, b1, b2, b3] = cell.corner_points(frame, floor_elev);
            tiled.push_quad(Quad::new(b0, b3, b2, b1, -frame.normal(), SILICA_SEAM));
        }
    }
}

/// Pure-OOP `MeshTarget` decorator cladding every emitted voxel facet via a `ShieldSurface` (`3` fields).
struct HexFacetTarget<'a, S> {
    inner: &'a mut dyn MeshTarget,
    surface: S,
    face_index: i32,
}

impl<'a, S> HexFacetTarget<'a, S> {
    const fn new(inner: &'a mut dyn MeshTarget, surface: S) -> Self {
        Self { inner, surface, face_index: 0 }
    }
}

impl<S: ShieldSurface> MeshTarget for HexFacetTarget<'_, S> {
    fn push_quad(&mut self, quad: Quad) {
        self.face_index += 1;
        let salt = self.face_index;
        quad.transfer(|v0, v1, v2, v3, norm, _| {
            self.surface.emit_quad(v0, v1, v2, v3, norm, salt, self.inner);
        });
    }
}
