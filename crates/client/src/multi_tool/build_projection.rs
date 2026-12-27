use glam::Vec3;
use world::{MeshTarget, PlannedMount, Quad};
use super::projection::{HoloProjection, HOLO_CRIMSON, HOLO_CYAN};

const BUILD_SLICES: usize = 8;

/// `MeshTarget` decorator unifying Construct-mode block holograms with the Excavate-mode marker hue (`2` fields).
struct ExcavateToneTarget<'a> {
    tint: Vec3,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> ExcavateToneTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(tint: Vec3, origin: &'a mut dyn MeshTarget) -> Self {
        Self { tint, origin }
    }
}

impl MeshTarget for ExcavateToneTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        let matched = quad.transfer(|v0, v1, v2, v3, n, col| {
            let luma = (col.x * 0.299 + col.y * 0.587 + col.z * 0.114).clamp(0.55, 1.08);
            Quad::glowing(v0, v1, v2, v3, n, self.tint * luma, glow)
        });
        self.origin.push_quad(matched);
    }
}

/// Pure-OOP `HoloProjection` decorator re-tinting any wrapped hologram into a unified diegetic hue (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct TintedProjection<P> {
    origin: P,
    tint: Vec3,
}

impl<P> TintedProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, tint: Vec3) -> Self {
        Self { origin, tint }
    }

    /// Secondary constructor matching the Excavate-mode cyan marker hue.
    pub const fn excavate_cyan(origin: P) -> Self {
        Self::new(origin, HOLO_CYAN)
    }

    /// Secondary constructor re-tinting any wrapped hologram into crimson warning hue for unbreakable ore.
    pub const fn crimson_warning(origin: P) -> Self {
        Self::new(origin, HOLO_CRIMSON)
    }
}

impl<P: HoloProjection> HoloProjection for TintedProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        let mut matched = ExcavateToneTarget::new(self.tint, target);
        self.origin.project(&mut matched);
    }
}

/// Leaf `HoloProjection` displaying the selected Construct-mode block as a 3D hologram (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct BuildBlockProjection {
    planned: PlannedMount,
}

impl BuildBlockProjection {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(planned: PlannedMount) -> Self {
        Self { planned }
    }
}

impl HoloProjection for BuildBlockProjection {
    fn project(&self, target: &mut dyn MeshTarget) {
        self.planned.emit_hologram(target);
    }
}

/// Stack-allocated convex polygon clipped against horizontal holo-reveal planes (`2` fields).
struct ClippedPolygon {
    verts: [Vec3; 8],
    len: usize,
}

impl ClippedPolygon {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(verts: [Vec3; 8], len: usize) -> Self {
        Self { verts, len }
    }

    fn from_quad(quad: [Vec3; 4]) -> Self {
        let mut verts = [Vec3::ZERO; 8];
        verts[..4].copy_from_slice(&quad);
        Self::new(verts, 4)
    }

    fn clipped(self, dist: impl Fn(Vec3) -> f32) -> Self {
        let mut out = [Vec3::ZERO; 8];
        let mut count = 0;
        if self.len < 3 {
            return Self::new(out, 0);
        }
        for i in 0..self.len {
            let a = self.verts[i];
            let b = self.verts[(i + 1) % self.len];
            let da = dist(a);
            let db = dist(b);
            if da >= 0.0 {
                if count < 8 {
                    out[count] = a;
                    count += 1;
                }
                if db < 0.0 && count < 8 {
                    out[count] = a.lerp(b, da / (da - db));
                    count += 1;
                }
            } else if db >= 0.0 && count < 8 {
                out[count] = a.lerp(b, da / (da - db));
                count += 1;
            }
        }
        Self::new(out, count)
    }

    fn emit(self, normal: Vec3, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        if self.len < 3 {
            return;
        }
        let v3 = if self.len >= 4 { self.verts[3] } else { self.verts[2] };
        target.push_quad(Quad::glowing(self.verts[0], self.verts[1], self.verts[2], v3, normal, col, glow));
        if self.len == 5 {
            target.push_quad(Quad::glowing(self.verts[0], self.verts[3], self.verts[4], self.verts[4], normal, col, glow));
        } else if self.len >= 6 {
            target.push_quad(Quad::glowing(self.verts[0], self.verts[3], self.verts[4], self.verts[5], normal, col, glow));
        }
    }
}

/// Horizontal world-space slab clipping projected quads into layer-by-layer holo reveals (`4` fields).
struct HorizontalSliceBand {
    floor: Vec3,
    up: Vec3,
    lo: f32,
    hi: f32,
}

impl HorizontalSliceBand {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(floor: Vec3, up: Vec3, lo: f32, hi: f32) -> Self {
        Self { floor, up, lo, hi }
    }

    fn emit_clipped(
        &self,
        verts: [Vec3; 4],
        normal: Vec3,
        col: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let (floor, up, lo, hi) = (self.floor, self.up, self.lo, self.hi);
        ClippedPolygon::from_quad(verts)
            .clipped(|v| (v - floor).dot(up) - lo)
            .clipped(|v| hi - (v - floor).dot(up))
            .emit(normal, col, glow, target);
    }
}

/// Quantized floor-to-cutoff reveal plane for bottom-to-top Construct-mode holo builds (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct RisePlane {
    floor: Vec3,
    up: Vec3,
    cutoff: f32,
}

impl RisePlane {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(floor: Vec3, up: Vec3, cutoff: f32) -> Self {
        Self { floor, up, cutoff }
    }

    /// Secondary constructor quantizing `[0..1]` build progress onto `BUILD_SLICES` steps of `height`.
    pub fn from_progress(floor: Vec3, up: Vec3, height: f32, progress: f32) -> Self {
        let slices = ((progress.clamp(0.0, 1.0) * (BUILD_SLICES as f32) + 1e-4).floor() as usize)
            .min(BUILD_SLICES);
        let cutoff = (slices as f32) * (height / (BUILD_SLICES as f32));
        Self::new(floor, up, cutoff)
    }
}

/// `MeshTarget` decorator slicing projected hologram geometry layer-by-layer up to `plane.cutoff` (`2` fields).
struct RisingFloorTarget<'a> {
    plane: RisePlane,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> RisingFloorTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(plane: RisePlane, origin: &'a mut dyn MeshTarget) -> Self {
        Self { plane, origin }
    }
}

impl MeshTarget for RisingFloorTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let cutoff = self.plane.cutoff;
        if cutoff <= 0.0 {
            return;
        }
        let (floor, up) = (self.plane.floor, self.plane.up);
        let glow = quad.radiate(|g| g);
        let (verts, normal, col) = quad.transfer(|v0, v1, v2, v3, n, c| ([v0, v1, v2, v3], n, c));
        let mut q_min = f32::INFINITY;
        let mut q_max = f32::NEG_INFINITY;
        for v in verts {
            let h = (v - floor).dot(up);
            q_min = q_min.min(h);
            q_max = q_max.max(h);
        }
        if (q_max - q_min) < 1e-4 {
            if q_min <= cutoff + 1e-4 {
                self.origin.push_quad(quad);
            } else if normal.dot(up) > 0.5 {
                let drop = |v: Vec3| v - up * ((v - floor).dot(up) - cutoff);
                self.origin.push_quad(Quad::glowing(
                    drop(verts[0]),
                    drop(verts[1]),
                    drop(verts[2]),
                    drop(verts[3]),
                    normal,
                    col,
                    glow,
                ));
            }
            return;
        }
        if q_min >= cutoff - 1e-5 {
            return;
        }
        HorizontalSliceBand::new(floor, up, -1e-4, cutoff).emit_clipped(
            verts,
            normal,
            col,
            glow,
            self.origin,
        );
    }
}

/// Pure-OOP `HoloProjection` decorator growing a wrapped block hologram from bottom to top (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct RisingBuildProjection<P> {
    origin: P,
    plane: RisePlane,
}

impl<P> RisingBuildProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, plane: RisePlane) -> Self {
        Self { origin, plane }
    }
}

impl<P: HoloProjection> HoloProjection for RisingBuildProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        let mut rising = RisingFloorTarget::new(self.plane, target);
        self.origin.project(&mut rising);
    }
}
