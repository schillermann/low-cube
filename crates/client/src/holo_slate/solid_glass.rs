use glam::Vec3;
use engine::{HOLO_GLASS_FLOOR, SDF_GLOW_BASE, SOLID_GLASS_SHIFT, SOLID_INK_MARK, SOLID_RADIANCE};
use world::{MeshTarget, Quad};

const HOLO_GLASS_CEILING: f32 = -7.5;
const HOLO_RADIANCE_FLOOR: f32 = 0.55;
const HOLO_RADIANCE_CEILING: f32 = 1.0;

/// `MeshTarget` decorator marking SDF typography as steady solid-glass ink (`1` private field).
///
/// Compose as `SteadyInkTarget(SteadyPaneTarget(SteadyRadianceTarget(origin)))` so inventory
/// and crafting tablets render as physical glass that never flickers like a hologram.
pub struct SteadyInkTarget<T> {
    origin: T,
}

impl<T> SteadyInkTarget<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: MeshTarget> MeshTarget for SteadyInkTarget<T> {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| g > SDF_GLOW_BASE + 0.5) {
            self.origin.push_quad(quad);
            return;
        }
        let glow = quad.radiate(|g| g);
        self.origin.push_quad(quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, Vec3::new(n.x, SOLID_INK_MARK, n.z), col, glow)
        }));
    }
}

/// `MeshTarget` decorator moving translucent hologram panes into the steady glass band (`1` private field).
pub struct SteadyPaneTarget<T> {
    origin: T,
}

impl<T> SteadyPaneTarget<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: MeshTarget> MeshTarget for SteadyPaneTarget<T> {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        if glow <= SDF_GLOW_BASE + 0.5 || glow >= HOLO_GLASS_CEILING {
            self.origin.push_quad(quad);
            return;
        }
        assert!(
            glow > HOLO_GLASS_FLOOR,
            "translucent tablet glow {glow} already lies outside the hologram glass band"
        );
        self.origin.push_quad(quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, n, col, glow + SOLID_GLASS_SHIFT)
        }));
    }
}

/// `MeshTarget` decorator turning radiant hologram diodes into steady solid-glass radiance (`1` private field).
pub struct SteadyRadianceTarget<T> {
    origin: T,
}

impl<T> SteadyRadianceTarget<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: MeshTarget> MeshTarget for SteadyRadianceTarget<T> {
    fn push_quad(&mut self, quad: Quad) {
        if !quad.radiate(|g| (HOLO_RADIANCE_FLOOR..=HOLO_RADIANCE_CEILING).contains(&g)) {
            self.origin.push_quad(quad);
            return;
        }
        self.origin.push_quad(quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, n, col, SOLID_RADIANCE)
        }));
    }
}
