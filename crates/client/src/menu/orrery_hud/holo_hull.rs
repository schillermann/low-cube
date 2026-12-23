use glam::Vec3;
use world::{HullWireframe, MeshTarget, Quad, MAX_WIRE_EDGES};
use super::phosphor::PhosphorTone;
use super::wire_stage::{HULL_EDGE, SchematicStage};

const HOLO_BODY: Vec3 = PhosphorTone::FarBand.color();
const HOLO_CORE: Vec3 = PhosphorTone::NearBand.color();
const RIB_HUD: Vec3 = PhosphorTone::SpineRule.color();

/// Focused 1-method contract for composable static 2D spacecraft schematic layers.
pub(super) trait ShipGlyph {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget);
}

/// Composite `ShipGlyph` painting an ordered slice of schematic layers (`1` field).
#[derive(Clone, Copy)]
pub(super) struct ShipGlyphLayers<'a> {
    layers: &'a [&'a dyn ShipGlyph],
}

impl<'a> ShipGlyphLayers<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(layers: &'a [&'a dyn ShipGlyph]) -> Self {
        Self { layers }
    }
}

impl ShipGlyph for ShipGlyphLayers<'_> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        for layer in self.layers {
            layer.paint(stage, bounds, target);
        }
    }
}

/// `ShipGlyph` layer painting the HUD-green translucent 2D hull silhouette, core highlight, and contour (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct HoloHullLayer<'a> {
    wireframe: &'a HullWireframe,
}

impl<'a> HoloHullLayer<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(wireframe: &'a HullWireframe) -> Self {
        Self { wireframe }
    }

    fn emit_trapezoid(
        &self,
        stage: SchematicStage,
        bounds: (f32, f32, f32, f32),
        bot: (f32, f32, f32),
        top: (f32, f32, f32),
        style: (Vec3, f32),
        target: &mut dyn MeshTarget,
    ) {
        let bl = stage.clamped_xy(bot.0, bot.2, bounds);
        let br = stage.clamped_xy(bot.1, bot.2, bounds);
        let tr = stage.clamped_xy(top.1, top.2, bounds);
        let tl = stage.clamped_xy(top.0, top.2, bounds);
        target.push_quad(Quad::glowing(
            Vec3::new(bl.x, bl.y, 0.0),
            Vec3::new(br.x, br.y, 0.0),
            Vec3::new(tr.x, tr.y, 0.0),
            Vec3::new(tl.x, tl.y, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            style.0,
            style.1,
        ));
    }
}

impl ShipGlyph for HoloHullLayer<'_> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        let mut edges = [(Vec3::ZERO, Vec3::ZERO); MAX_WIRE_EDGES];
        let mut elen = 0usize;
        self.wireframe.visit_edges(|a, b| {
            if elen < MAX_WIRE_EDGES {
                edges[elen] = (a, b);
                elen += 1;
            }
        });
        let slice = &edges[..elen];
        if slice.len() < 12 || !(slice.len() - 4).is_multiple_of(8) {
            for &(a, b) in slice {
                stage.emit_beam(
                    stage.clamped_xy(a.x, a.y, bounds),
                    stage.clamped_xy(b.x, b.y, bounds),
                    0.0015,
                    HULL_EDGE,
                    -0.58,
                    target,
                );
            }
            return;
        }
        let bands = (slice.len() - 4) / 8;
        for band in 0..bands {
            let base = band * 8 + 4;
            let (mut bx0, mut bx1, mut by) = (f32::INFINITY, f32::NEG_INFINITY, 0.0_f32);
            let (mut tx0, mut tx1, mut ty) = (f32::INFINITY, f32::NEG_INFINITY, 0.0_f32);
            for k in 0..4 {
                let (a, b) = slice[base + k];
                bx0 = bx0.min(a.x);
                bx1 = bx1.max(a.x);
                by += a.y * 0.25;
                tx0 = tx0.min(b.x);
                tx1 = tx1.max(b.x);
                ty += b.y * 0.25;
            }
            self.emit_trapezoid(stage, bounds, (bx0, bx1, by), (tx0, tx1, ty), (HOLO_BODY, -0.20), target);

            let (bm, bw) = ((bx0 + bx1) * 0.5, (bx1 - bx0) * 0.25);
            let (tm, tw) = ((tx0 + tx1) * 0.5, (tx1 - tx0) * 0.25);
            self.emit_trapezoid(
                stage,
                bounds,
                (bm - bw, bm + bw, by),
                (tm - tw, tm + tw, ty),
                (HOLO_CORE, -0.26),
                target,
            );

            let (bl, br) = (stage.clamped_xy(bx0, by, bounds), stage.clamped_xy(bx1, by, bounds));
            let (tl, tr) = (stage.clamped_xy(tx0, ty, bounds), stage.clamped_xy(tx1, ty, bounds));
            stage.emit_beam(bl, tl, 0.0016, HULL_EDGE, -0.62, target);
            stage.emit_beam(br, tr, 0.0016, HULL_EDGE, -0.62, target);
            if band == 0 {
                stage.emit_beam(bl, br, 0.0015, HULL_EDGE, -0.56, target);
            }
            let (rib_col, rib_glow) = if band + 1 == bands { (HULL_EDGE, -0.62) } else { (RIB_HUD, -0.34) };
            stage.emit_beam(tl, tr, 0.0013, rib_col, rib_glow, target);
        }
    }
}
