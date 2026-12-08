use glam::Vec3;
use world::{MeshTarget, PlannedMount, Quad};
use super::projection::{HoloProjection, HOLO_CRIMSON, HOLO_CYAN};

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

/// `MeshTarget` decorator compressing projected hologram geometry vertically from its floor plane up to `progress` (`4` fields).
struct RisingFloorTarget<'a> {
    floor_origin: Vec3,
    up: Vec3,
    progress: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> RisingFloorTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(floor_origin: Vec3, up: Vec3, progress: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { floor_origin, up, progress, origin }
    }
}

impl MeshTarget for RisingFloorTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let scale = self.progress.clamp(0.02, 1.0);
        let collapse = 1.0 - scale;
        let floor = self.floor_origin;
        let up = self.up;
        let rise = |v: Vec3| {
            let height = (v - floor).dot(up).max(0.0);
            v - up * (height * collapse)
        };
        let glow = quad.radiate(|g| g);
        let risen = quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(rise(v0), rise(v1), rise(v2), rise(v3), n, col, glow)
        });
        self.origin.push_quad(risen);
    }
}

/// Pure-OOP `HoloProjection` decorator growing a wrapped block hologram from bottom to top (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct RisingBuildProjection<P> {
    origin: P,
    floor_origin: Vec3,
    up: Vec3,
    progress: f32,
}

impl<P> RisingBuildProjection<P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: P, floor_origin: Vec3, up: Vec3, progress: f32) -> Self {
        Self { origin, floor_origin, up, progress }
    }
}

impl<P: HoloProjection> HoloProjection for RisingBuildProjection<P> {
    fn project(&self, target: &mut dyn MeshTarget) {
        let mut rising = RisingFloorTarget::new(self.floor_origin, self.up, self.progress, target);
        self.origin.project(&mut rising);
    }
}
