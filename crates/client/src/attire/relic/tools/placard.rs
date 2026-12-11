use glam::{Vec2, Vec3};
use world::{MeshTarget, Quad, SurfaceCoat};
use super::super::super::limb::LimbFrame;

/// Narrow polymorphic contract for holographic figures and 2D emblems projected atop the Multi-Tool emitter deck.
pub(super) trait DeckGlyph {
    fn emit_glyph(&self, frame: &LimbFrame, target: &mut dyn MeshTarget);
}

/// Pure-OOP `MeshTarget` decorator mirroring flat 2D quads onto their reverse face for 1st- and 3rd-person legibility (`1` field).
pub(super) struct DoubleSidedTarget<'a> {
    origin: &'a mut dyn MeshTarget,
}

impl<'a> DoubleSidedTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(origin: &'a mut dyn MeshTarget) -> Self {
        Self { origin }
    }
}

impl MeshTarget for DoubleSidedTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        self.origin.push_quad(quad);
        let back = quad.transfer(|v0, v1, v2, v3, n, col| {
            quad.radiate(|glow| {
                if glow > 0.0 {
                    Quad::glowing(v0, v3, v2, v1, -n, col, glow)
                } else {
                    Quad::new(v0, v3, v2, v1, -n, col)
                }
            })
        });
        self.origin.push_quad(back);
    }
}

/// Pure-OOP `DeckGlyph` decorator emitting any flat 2D glyph through `DoubleSidedTarget` (`1` field).
#[derive(Clone, Copy)]
pub(super) struct DoubleSidedGlyph<G> {
    origin: G,
}

impl<G> DoubleSidedGlyph<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G) -> Self {
        Self { origin }
    }
}

impl<G: DeckGlyph> DeckGlyph for DoubleSidedGlyph<G> {
    fn emit_glyph(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut mirrored = DoubleSidedTarget::new(target);
        self.origin.emit_glyph(frame, &mut mirrored);
    }
}

/// Immutable 2D tapered stroke in a placard's local XY plane (`4` fields).
#[derive(Clone, Copy)]
struct TaperedStroke {
    start: Vec2,
    end: Vec2,
    half_widths: (f32, f32),
    shade: Vec3,
}

impl TaperedStroke {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(start: Vec2, end: Vec2, half_widths: (f32, f32), shade: Vec3) -> Self {
        Self { start, end, half_widths, shade }
    }

    fn emit_on(self, scale: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let a = self.start * scale;
        let b = self.end * scale;
        let dir = (b - a).normalize_or_zero();
        let perp = Vec2::new(-dir.y, dir.x);
        let (wa, wb) = (self.half_widths.0 * scale, self.half_widths.1 * scale);
        let p0 = frame.point(a.x - perp.x * wa, a.y - perp.y * wa, 0.0);
        let p1 = frame.point(b.x - perp.x * wb, b.y - perp.y * wb, 0.0);
        let p2 = frame.point(b.x + perp.x * wb, b.y + perp.y * wb, 0.0);
        let p3 = frame.point(a.x + perp.x * wa, a.y + perp.y * wa, 0.0);
        let normal = (p1 - p0).cross(p3 - p0).normalize_or_zero();
        target.push_quad(Quad::new(p0, p1, p2, p3, normal, self.shade));
    }
}

/// Flat 2D stylized pickaxe emblem communicating active excavation mode (`1` field).
#[derive(Clone, Copy)]
pub(super) struct PickaxeEmblem {
    scale: f32,
}

impl PickaxeEmblem {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(scale: f32) -> Self {
        Self { scale }
    }
}

impl DeckGlyph for PickaxeEmblem {
    fn emit_glyph(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let shaft = Vec3::splat(0.66);
        let blade = Vec3::splat(0.98);
        let strokes = [
            // Diagonal handle running from lower-left to upper-right collar
            TaperedStroke::new(Vec2::new(-0.56, -0.56), Vec2::new(0.40, 0.40), (0.082, 0.092), shaft),
            // Reinforced pickaxe eye / collar joining shaft and curved head
            TaperedStroke::new(Vec2::new(0.18, 0.18), Vec2::new(0.36, 0.36), (0.135, 0.135), blade),
            // Upper-left arched blade tapering to a sharp excavation tip
            TaperedStroke::new(Vec2::new(0.28, 0.28), Vec2::new(-0.08, 0.52), (0.125, 0.095), blade),
            TaperedStroke::new(Vec2::new(-0.08, 0.52), Vec2::new(-0.52, 0.46), (0.095, 0.016), blade),
            // Lower-right symmetrical arched blade tapering to a sharp excavation tip
            TaperedStroke::new(Vec2::new(0.28, 0.28), Vec2::new(0.52, -0.08), (0.125, 0.095), blade),
            TaperedStroke::new(Vec2::new(0.52, -0.08), Vec2::new(0.46, -0.52), (0.095, 0.016), blade),
        ];
        for stroke in strokes {
            stroke.emit_on(self.scale, frame, target);
        }
    }
}

/// Flat 2D framed swatch emblem displaying the active `SurfaceCoat` on the Multi-Tool holo glass (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct CoatEmblem {
    scale: f32,
    coat: SurfaceCoat,
}

impl CoatEmblem {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(scale: f32, coat: SurfaceCoat) -> Self {
        Self { scale, coat }
    }
}

impl DeckGlyph for CoatEmblem {
    fn emit_glyph(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let rim = Vec3::new(0.68, 0.94, 1.00);
        let swatch = self.coat.swatch_rgb();
        // Outer luminous holo-glass frame
        let border = [
            TaperedStroke::new(Vec2::new(-0.56, -0.56), Vec2::new(0.56, -0.56), (0.06, 0.06), rim),
            TaperedStroke::new(Vec2::new(0.56, -0.56), Vec2::new(0.56, 0.56), (0.06, 0.06), rim),
            TaperedStroke::new(Vec2::new(0.56, 0.56), Vec2::new(-0.56, 0.56), (0.06, 0.06), rim),
            TaperedStroke::new(Vec2::new(-0.56, 0.56), Vec2::new(-0.56, -0.56), (0.06, 0.06), rim),
        ];
        for edge in border {
            edge.emit_on(self.scale, frame, target);
        }
        // Central pigment swatch square showing the selected coat color (matte black or clear glass)
        let s = 0.42 * self.scale;
        let p0 = frame.point(-s, -s, 0.0);
        let p1 = frame.point(s, -s, 0.0);
        let p2 = frame.point(s, s, 0.0);
        let p3 = frame.point(-s, s, 0.0);
        let normal = (p1 - p0).cross(p3 - p0).normalize_or_zero();
        target.push_quad(Quad::new(p0, p1, p2, p3, normal, swatch));
        // Diagonal strip-coat slash when set to remove paint (`SurfaceCoat::Bare`)
        if !self.coat.painted() {
            TaperedStroke::new(
                Vec2::new(-0.46, -0.46),
                Vec2::new(0.46, 0.46),
                (0.07, 0.07),
                Vec3::new(0.98, 0.36, 0.24),
            )
            .emit_on(self.scale, frame, target);
        }
    }
}

/// Pure-OOP `DeckGlyph` decorator turning a 2D placard gently back and forth around its vertical axis (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct SwayingPlacard<G> {
    origin: G,
    phase: f32,
}

impl<G> SwayingPlacard<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, phase: f32) -> Self {
        Self { origin, phase }
    }
}

impl<G: DeckGlyph> DeckGlyph for SwayingPlacard<G> {
    fn emit_glyph(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let yaw = (self.phase * 2.0).sin() * 0.22;
        let swayed = frame.yawed(yaw);
        self.origin.emit_glyph(&swayed, target);
    }
}

/// Pure-OOP `DeckGlyph` decorator rotating a 3D item miniature continuously around its vertical axis (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct SpinningGlyph<G> {
    origin: G,
    angle: f32,
}

impl<G> SpinningGlyph<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, angle: f32) -> Self {
        Self { origin, angle }
    }
}

impl<G: DeckGlyph> DeckGlyph for SpinningGlyph<G> {
    fn emit_glyph(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let rotated = frame.yawed(self.angle);
        self.origin.emit_glyph(&rotated, target);
    }
}
