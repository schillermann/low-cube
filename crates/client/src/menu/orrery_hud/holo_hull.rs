use glam::Vec3;
use world::{HullWireframe, MeshTarget, Quad, MAX_WIRE_EDGES};
use super::wire_stage::{HULL_EDGE, SchematicStage};

const HOLO_BODY: Vec3 = Vec3::new(0.20, 0.62, 0.98);
const HOLO_CORE: Vec3 = Vec3::new(0.52, 0.86, 1.00);
const RING_FAR: Vec3 = Vec3::new(0.28, 0.64, 0.94);
const RING_NEAR: Vec3 = Vec3::new(0.80, 0.95, 1.00);
const AXIS_BLUE: Vec3 = Vec3::new(0.46, 0.82, 1.00);
const RIB_BLUE: Vec3 = Vec3::new(0.44, 0.80, 0.98);

const RING_SEGMENTS: usize = 28;
const RING_RX: f32 = 1.04;
const RING_RY: f32 = 0.22;

/// Focused 1-method contract for composable static 2D MCRN spacecraft schematic layers.
pub(super) trait ShipGlyph {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget);
}

/// Origin `ShipGlyph` painting the vertical attitude spine and far arc of the equatorial ellipse (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct AttitudeSpine;

impl AttitudeSpine {
    /// Primary constructor doing nothing except returning the origin value.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl ShipGlyph for AttitudeSpine {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        let tail = stage.clamped_xy(0.0, -1.16, bounds);
        let nose = stage.clamped_xy(0.0, 1.20, bounds);
        stage.emit_beam(tail, nose, 0.0012, AXIS_BLUE, -0.46, target);

        for (y, span, glow) in [(1.06_f32, 0.34_f32, -0.62_f32), (-1.02, 0.26, -0.46)] {
            let a = stage.clamped_xy(-span, y, bounds);
            let b = stage.clamped_xy(span, y, bounds);
            stage.emit_beam(a, b, 0.0012, RING_NEAR, glow, target);
        }

        let step = core::f32::consts::TAU / (RING_SEGMENTS as f32);
        for i in 0..RING_SEGMENTS {
            let a0 = (i as f32) * step;
            let a1 = ((i + 1) as f32) * step;
            if ((a0 + a1) * 0.5).sin() > 0.0 {
                let p0 = stage.clamped_xy(a0.cos() * RING_RX, a0.sin() * RING_RY, bounds);
                let p1 = stage.clamped_xy(a1.cos() * RING_RX, a1.sin() * RING_RY, bounds);
                stage.emit_beam(p0, p1, 0.0013, RING_FAR, -0.36, target);
            }
        }
    }
}

/// `ShipGlyph` decorator layering the translucent 2D MCRN hull body, core highlight, and outer contour (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct HoloHullLayer<'a, G> {
    origin: G,
    wireframe: &'a HullWireframe,
}

impl<'a, G> HoloHullLayer<'a, G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, wireframe: &'a HullWireframe) -> Self {
        Self { origin, wireframe }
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

impl<G: ShipGlyph> ShipGlyph for HoloHullLayer<'_, G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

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
                    0.0017,
                    HULL_EDGE,
                    -0.88,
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
            self.emit_trapezoid(stage, bounds, (bx0, bx1, by), (tx0, tx1, ty), (HOLO_BODY, -0.32), target);

            let (bm, bw) = ((bx0 + bx1) * 0.5, (bx1 - bx0) * 0.27);
            let (tm, tw) = ((tx0 + tx1) * 0.5, (tx1 - tx0) * 0.27);
            self.emit_trapezoid(
                stage,
                bounds,
                (bm - bw, bm + bw, by),
                (tm - tw, tm + tw, ty),
                (HOLO_CORE, -0.44),
                target,
            );

            let (bl, br) = (stage.clamped_xy(bx0, by, bounds), stage.clamped_xy(bx1, by, bounds));
            let (tl, tr) = (stage.clamped_xy(tx0, ty, bounds), stage.clamped_xy(tx1, ty, bounds));
            stage.emit_beam(bl, tl, 0.0018, HULL_EDGE, -0.92, target);
            stage.emit_beam(br, tr, 0.0018, HULL_EDGE, -0.92, target);
            if band == 0 {
                stage.emit_beam(bl, br, 0.0016, HULL_EDGE, -0.84, target);
            }
            let (rib_col, rib_glow) = if band + 1 == bands { (HULL_EDGE, -0.92) } else { (RIB_BLUE, -0.58) };
            stage.emit_beam(tl, tr, 0.0014, rib_col, rib_glow, target);
        }
    }
}

/// `ShipGlyph` decorator layering the near equatorial attitude arc and side ticks in front of the hull (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct FrontAttitudeArc<G> {
    origin: G,
}

impl<G> FrontAttitudeArc<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G) -> Self {
        Self { origin }
    }
}

impl<G: ShipGlyph> ShipGlyph for FrontAttitudeArc<G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

        let step = core::f32::consts::TAU / (RING_SEGMENTS as f32);
        for i in 0..RING_SEGMENTS {
            let a0 = (i as f32) * step;
            let a1 = ((i + 1) as f32) * step;
            if ((a0 + a1) * 0.5).sin() <= 0.0 {
                let p0 = stage.clamped_xy(a0.cos() * RING_RX, a0.sin() * RING_RY, bounds);
                let p1 = stage.clamped_xy(a1.cos() * RING_RX, a1.sin() * RING_RY, bounds);
                stage.emit_beam(p0, p1, 0.0019, RING_NEAR, -0.88, target);
            }
        }
        for sx in [-1.0_f32, 1.0_f32] {
            let a = stage.clamped_xy(sx * (RING_RX - 0.08), 0.0, bounds);
            let b = stage.clamped_xy(sx * (RING_RX + 0.08), 0.0, bounds);
            stage.emit_beam(a, b, 0.0017, RING_NEAR, -0.84, target);
        }
    }
}
