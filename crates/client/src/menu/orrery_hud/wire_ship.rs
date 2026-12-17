use glam::{Vec2, Vec3};
use world::{CellRole, HullWireframe, JetTone, MeshTarget, MAX_EXHAUST_JETS};
use super::holo_hull::{AttitudeSpine, FrontAttitudeArc, HoloHullLayer, ShipGlyph};
use super::overlays::OpticOverlay;
use super::wire_stage::{AMBER_WIRE, CYAN_WIRE, IDLE_POD, SchematicStage};

/// `ShipGlyph` decorator layering idle and active main bells and RCS pods over the hull (`2` fields).
#[derive(Clone, Copy, Debug)]
struct ThrusterStationsLayer<'a, G> {
    origin: G,
    wireframe: &'a HullWireframe,
}

impl<'a, G> ThrusterStationsLayer<'a, G> {
    const fn new(origin: G, wireframe: &'a HullWireframe) -> Self {
        Self { origin, wireframe }
    }
}

impl<G: ShipGlyph> ShipGlyph for ThrusterStationsLayer<'_, G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

        self.wireframe.visit_cells(|role, pos, half| match role {
            CellRole::MainBell => {
                stage.emit_bell_nozzle(pos, half, (IDLE_POD, -0.62), target);
            }
            CellRole::FusionBell => {
                stage.emit_bell_nozzle(pos, half, (Vec3::new(0.42, 0.84, 1.00), -0.66), target);
            }
            CellRole::AttitudePod => {
                stage.emit_idle_pod(pos, half.x * 0.95, target);
            }
            _ => {}
        });

        self.wireframe.visit_cells(|role, pos, half| match role {
            CellRole::ActiveMainBell => {
                stage.emit_bell_nozzle(pos, half, (AMBER_WIRE, 0.98), target);
            }
            CellRole::ActiveFusionBell => {
                stage.emit_bell_nozzle(pos, half, (Vec3::new(0.46, 0.92, 1.00), 0.98), target);
            }
            CellRole::ActivePod => {
                stage.emit_active_pod(pos, half.x * 1.12, target);
            }
            _ => {}
        });
    }
}

/// `ShipGlyph` decorator layering depth-sorted exhaust plumes and `EXHAUST` caption (`2` fields).
#[derive(Clone, Copy, Debug)]
struct ExhaustPlumesLayer<'a, G> {
    origin: G,
    wireframe: &'a HullWireframe,
}

impl<'a, G> ExhaustPlumesLayer<'a, G> {
    const fn new(origin: G, wireframe: &'a HullWireframe) -> Self {
        Self { origin, wireframe }
    }
}

impl<G: ShipGlyph> ShipGlyph for ExhaustPlumesLayer<'_, G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

        let mut sorted = [(0.0_f32, JetTone::VernierCyan, Vec3::ZERO, Vec3::NEG_Y, 0.0_f32); MAX_EXHAUST_JETS];
        let mut jlen = 0usize;
        self.wireframe.visit_jets(|tone, mouth, dir, thr| {
            if jlen < MAX_EXHAUST_JETS {
                sorted[jlen] = (mouth.z, tone, mouth, dir, thr);
                jlen += 1;
            }
        });
        sorted[..jlen].sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, tone, mouth, dir, thr) in &sorted[..jlen] {
            stage.emit_jet(tone, mouth, dir, thr, bounds, target);
        }

        self.wireframe.transfer_steer(|_, _, exhaust_lit| {
            if exhaust_lit {
                let caption_pos = Vec2::new(bounds.0 + (bounds.2 - bounds.0) * 0.16, bounds.1 + 0.044);
                stage.emit_caption("EXHAUST", (0.0044, 0.0066), caption_pos, CYAN_WIRE, target);
            }
        });
    }
}

/// `ShipGlyph` decorator layering the ship-local `STEER >` / `< STEER` resultant vector (`2` fields).
#[derive(Clone, Copy, Debug)]
struct SteerVectorLayer<'a, G> {
    origin: G,
    wireframe: &'a HullWireframe,
}

impl<'a, G> SteerVectorLayer<'a, G> {
    const fn new(origin: G, wireframe: &'a HullWireframe) -> Self {
        Self { origin, wireframe }
    }
}

impl<G: ShipGlyph> ShipGlyph for SteerVectorLayer<'_, G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

        let mut hull_lo = Vec3::splat(f32::INFINITY);
        let mut hull_hi = Vec3::splat(f32::NEG_INFINITY);
        self.wireframe.visit_edges(|a, b| {
            hull_lo = hull_lo.min(a).min(b);
            hull_hi = hull_hi.max(a).max(b);
        });
        let anchor = if hull_lo.x <= hull_hi.x {
            let mid = (hull_lo + hull_hi) * 0.5;
            Vec3::new(mid.x, mid.y + (hull_hi.y - hull_lo.y) * 0.28, mid.z)
        } else {
            Vec3::ZERO
        };
        self.wireframe.transfer_steer(|_, steer_local, _| {
            stage.emit_steer_cue(anchor, steer_local, bounds, target);
        });
    }
}

/// Frameless static upright 2D MCRN spacecraft & thruster HUD composed from `ShipGlyph` decorators (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct WireframeShipCard {
    wireframe: HullWireframe,
    inv_aspect: f32,
}

impl WireframeShipCard {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(wireframe: HullWireframe, inv_aspect: f32) -> Self {
        Self { wireframe, inv_aspect }
    }

    pub fn emit(self, target: &mut dyn MeshTarget) {
        let ux = self.inv_aspect.max(0.25);
        let (x0, y0, y1) = (-0.945, -0.920, -0.300);
        let x1 = (x0 + 1.02 * ux).min(-0.345);
        let bounds = (x0, y0, x1, y1);
        let center = Vec2::new(x0 + (x1 - x0) * 0.50, y0 + (y1 - y0) * 0.48);
        let stage = SchematicStage::upright(center, 0.21, ux);

        let wf = &self.wireframe;
        let glyph = SteerVectorLayer::new(
            ExhaustPlumesLayer::new(
                FrontAttitudeArc::new(
                    ThrusterStationsLayer::new(
                        HoloHullLayer::new(AttitudeSpine::new(), wf),
                        wf,
                    ),
                ),
                wf,
            ),
            wf,
        );
        glyph.paint(stage, bounds, target);
    }
}

/// `OpticOverlay` decorator layering the static upright 2D MCRN hologram ship HUD onto rocket cameras (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct WireframeShipOverlay<O> {
    origin: O,
    wireframe: HullWireframe,
    inv_aspect: f32,
}

impl<O> WireframeShipOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: O, wireframe: HullWireframe, inv_aspect: f32) -> Self {
        Self { origin, wireframe, inv_aspect }
    }
}

impl<O: OpticOverlay> OpticOverlay for WireframeShipOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        WireframeShipCard::new(self.wireframe, self.inv_aspect).emit(target);
    }
}
