use glam::Vec3;
use world::{HullWireframe, MeshTarget, Quad, MAX_WIRE_EDGES};
use super::holo_hull::ShipGlyph;
use super::phosphor::PhosphorTone;
use super::wire_stage::{HULL_EDGE, SchematicStage};

const HOLO_BODY: Vec3 = PhosphorTone::FarBand.color();
const RIB_HUD: Vec3 = PhosphorTone::SpineRule.color();
const DETAIL_HUD: Vec3 = PhosphorTone::StationLabel.color();

/// `ShipGlyph` decorator layering internal stringers, interstage truss bracing, swept tail fins,
/// and a pointed nosecone fairing with pitot mast and cockpit viewports onto a hull (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct HullDetailLayer<'a, G> {
    origin: G,
    wireframe: &'a HullWireframe,
}

impl<'a, G> HullDetailLayer<'a, G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, wireframe: &'a HullWireframe) -> Self {
        Self { origin, wireframe }
    }

    fn emit_nosecone(
        &self,
        stage: SchematicStage,
        bounds: (f32, f32, f32, f32),
        top: (f32, f32, f32),
        target: &mut dyn MeshTarget,
    ) {
        let (tx0, tx1, ty) = top;
        let width = (tx1 - tx0).max(0.18);
        let mid = (tx0 + tx1) * 0.5;
        let nose_h = (width * 0.52).clamp(0.16, 0.42);
        let apex_y = ty + nose_h;
        let tip_w = width * 0.09;
        let bl = stage.clamped_xy(tx0, ty, bounds);
        let br = stage.clamped_xy(tx1, ty, bounds);
        let tr = stage.clamped_xy(mid + tip_w, apex_y, bounds);
        let tl = stage.clamped_xy(mid - tip_w, apex_y, bounds);
        target.push_quad(Quad::glowing(
            Vec3::new(bl.x, bl.y, 0.0),
            Vec3::new(br.x, br.y, 0.0),
            Vec3::new(tr.x, tr.y, 0.0),
            Vec3::new(tl.x, tl.y, 0.0),
            Vec3::new(0.0, 1.0, 1.0),
            HOLO_BODY,
            -0.22,
        ));
        let apex = stage.clamped_xy(mid, apex_y, bounds);
        let mast = stage.clamped_xy(mid, apex_y + nose_h * 0.42, bounds);
        stage.emit_beam(bl, apex, 0.0015, HULL_EDGE, -0.62, target);
        stage.emit_beam(br, apex, 0.0015, HULL_EDGE, -0.62, target);
        stage.emit_beam(apex, mast, 0.0011, DETAIL_HUD, -0.70, target);

        let vy = ty + nose_h * 0.34;
        let vw = width * 0.22;
        let gap = width * 0.06;
        stage.emit_beam(
            stage.clamped_xy(mid - gap - vw, vy, bounds),
            stage.clamped_xy(mid - gap, vy + nose_h * 0.08, bounds),
            0.0014,
            DETAIL_HUD,
            -0.78,
            target,
        );
        stage.emit_beam(
            stage.clamped_xy(mid + gap, vy + nose_h * 0.08, bounds),
            stage.clamped_xy(mid + gap + vw, vy, bounds),
            0.0014,
            DETAIL_HUD,
            -0.78,
            target,
        );
    }

    fn emit_tail_fins(
        &self,
        stage: SchematicStage,
        bounds: (f32, f32, f32, f32),
        bot: (f32, f32, f32),
        band_h: f32,
        target: &mut dyn MeshTarget,
    ) {
        let (bx0, bx1, by) = bot;
        let fin_w = ((bx1 - bx0) * 0.34).clamp(0.10, 0.28);
        let fin_h = (band_h * 0.72).clamp(0.16, 0.40);
        let root_y = by + fin_h;
        let tip_y = by - fin_h * 0.14;
        for (sign, root_x) in [(-1.0_f32, bx0), (1.0_f32, bx1)] {
            let outer_x = root_x + sign * fin_w;
            let p_top = stage.clamped_xy(root_x, root_y, bounds);
            let p_bot = stage.clamped_xy(root_x, by, bounds);
            let p_out_bot = stage.clamped_xy(outer_x, tip_y, bounds);
            let p_out_mid = stage.clamped_xy(outer_x, by + fin_h * 0.22, bounds);
            target.push_quad(Quad::glowing(
                Vec3::new(p_bot.x, p_bot.y, 0.0),
                Vec3::new(p_out_bot.x, p_out_bot.y, 0.0),
                Vec3::new(p_out_mid.x, p_out_mid.y, 0.0),
                Vec3::new(p_top.x, p_top.y, 0.0),
                Vec3::new(0.0, 1.0, 1.0),
                HOLO_BODY,
                -0.20,
            ));
            stage.emit_beam(p_top, p_out_mid, 0.0014, HULL_EDGE, -0.58, target);
            stage.emit_beam(p_out_mid, p_out_bot, 0.0013, HULL_EDGE, -0.56, target);
            stage.emit_beam(p_out_bot, p_bot, 0.0012, RIB_HUD, -0.44, target);
        }
    }

    fn emit_band_truss(
        &self,
        stage: SchematicStage,
        bounds: (f32, f32, f32, f32),
        bot: (f32, f32, f32),
        top: (f32, f32, f32),
        target: &mut dyn MeshTarget,
    ) {
        let (bx0, bx1, by) = bot;
        let (tx0, tx1, ty) = top;
        let (bm, bw) = ((bx0 + bx1) * 0.5, (bx1 - bx0) * 0.5);
        let (tm, tw) = ((tx0 + tx1) * 0.5, (tx1 - tx0) * 0.5);
        for frac in [-0.54_f32, 0.0, 0.54] {
            let glow = if frac == 0.0 { -0.26 } else { -0.34 };
            stage.emit_beam(
                stage.clamped_xy(bm + bw * frac, by, bounds),
                stage.clamped_xy(tm + tw * frac, ty, bounds),
                0.0009,
                RIB_HUD,
                glow,
                target,
            );
        }
        let bl_in = stage.clamped_xy(bm - bw * 0.54, by, bounds);
        let br_in = stage.clamped_xy(bm + bw * 0.54, by, bounds);
        let tl_in = stage.clamped_xy(tm - tw * 0.54, ty, bounds);
        let tr_in = stage.clamped_xy(tm + tw * 0.54, ty, bounds);
        stage.emit_beam(bl_in, tr_in, 0.0008, RIB_HUD, -0.22, target);
        stage.emit_beam(br_in, tl_in, 0.0008, RIB_HUD, -0.22, target);
        let my = (by + ty) * 0.5;
        stage.emit_beam(
            stage.clamped_xy((bx0 + tx0) * 0.5, my, bounds),
            stage.clamped_xy((bx1 + tx1) * 0.5, my, bounds),
            0.0008,
            RIB_HUD,
            -0.24,
            target,
        );
    }
}

impl<G: ShipGlyph> ShipGlyph for HullDetailLayer<'_, G> {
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
            self.emit_band_truss(stage, bounds, (bx0, bx1, by), (tx0, tx1, ty), target);
            if band == 0 {
                self.emit_tail_fins(stage, bounds, (bx0, bx1, by), (ty - by).abs(), target);
            }
            if band + 1 == bands {
                self.emit_nosecone(stage, bounds, (tx0, tx1, ty), target);
            }
        }
    }
}
