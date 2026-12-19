use glam::{Vec2, Vec3};
use world::{CellRole, HullWireframe, JetTone, MeshTarget, MAX_EXHAUST_JETS};
use crate::drive::EngineIgnition;
use super::holo_hull::{BlankShipCanvas, HoloHullLayer, ShipGlyph};
use super::hull_detail::HullDetailLayer;
use super::overlays::OpticOverlay;
use super::panel_frame::BootFrameOverlay;
use super::thrust_telemetry::{SpeedReadoutLayer, ThrustTelemetry};
use super::wire_stage::{FUSION_BELL_HUD, IDLE_POD, MAIN_BELL_HUD, SchematicStage};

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
                stage.emit_bell_nozzle(pos, half, (IDLE_POD, -0.42), target);
            }
            CellRole::FusionBell => {
                stage.emit_bell_nozzle(pos, half, (IDLE_POD, -0.44), target);
            }
            CellRole::AttitudePod => {
                stage.emit_idle_pod(pos, half.x * 0.95, target);
            }
            _ => {}
        });

        let mut strong_rcs = false;
        self.wireframe.visit_jets(|tone, _, _, thr| {
            if tone == JetTone::VernierCyan && thr >= 0.28 {
                strong_rcs = true;
            }
        });

        self.wireframe.visit_cells(|role, pos, half| match role {
            CellRole::ActiveMainBell => {
                stage.emit_bell_nozzle(pos, half, (MAIN_BELL_HUD, 0.99), target);
            }
            CellRole::ActiveFusionBell => {
                stage.emit_bell_nozzle(pos, half, (FUSION_BELL_HUD, 0.99), target);
            }
            CellRole::ActivePod if strong_rcs => {
                stage.emit_active_pod(pos, half.x * 1.05, target);
            }
            CellRole::ActivePod => {
                stage.emit_idle_pod(pos, half.x * 0.95, target);
            }
            _ => {}
        });
    }
}

/// `ShipGlyph` decorator layering depth-sorted exhaust plumes (`2` fields).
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
    }
}

/// Inner `OpticOverlay` painting the 2D spacecraft hologram `ShipGlyph` chain inside `BootFrameOverlay` (`4` fields).
#[derive(Clone, Copy, Debug)]
struct ShipSchematicContent<'a> {
    wireframe: &'a HullWireframe,
    speed_mps: f32,
    stage: SchematicStage,
    bounds: (f32, f32, f32, f32),
}

impl<'a> ShipSchematicContent<'a> {
    const fn new(
        wireframe: &'a HullWireframe,
        speed_mps: f32,
        stage: SchematicStage,
        bounds: (f32, f32, f32, f32),
    ) -> Self {
        Self { wireframe, speed_mps, stage, bounds }
    }
}

impl OpticOverlay for ShipSchematicContent<'_> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let wf = self.wireframe;
        let ship = SpeedReadoutLayer::new(
            ExhaustPlumesLayer::new(
                ThrusterStationsLayer::new(
                    HullDetailLayer::new(HoloHullLayer::new(BlankShipCanvas::new(), wf), wf),
                    wf,
                ),
                wf,
            ),
            self.speed_mps,
        );
        ship.paint(self.stage, self.bounds, target);
    }
}

/// Framed upright 2D spacecraft thruster & propulsion-telemetry HUD animating on boot (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct WireframeShipCard {
    wireframe: HullWireframe,
    telemetry: ThrustTelemetry,
    ignition: EngineIgnition,
    inv_aspect: f32,
}

impl WireframeShipCard {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        wireframe: HullWireframe,
        telemetry: ThrustTelemetry,
        ignition: EngineIgnition,
        inv_aspect: f32,
    ) -> Self {
        Self { wireframe, telemetry, ignition, inv_aspect }
    }

    pub fn emit(self, target: &mut dyn MeshTarget) {
        let ux = self.inv_aspect.max(0.25);
        let (x0, y0, y1) = (-0.945, -0.920, -0.300);
        let x1 = (x0 + 0.60 * ux).min(-0.560);
        let box_fit = ((x1 - x0) / (0.60 * ux)).clamp(0.55, 1.0);
        let bounds = (x0, y0, x1, y1);
        let center = Vec2::new((x0 + x1) * 0.5, y0 + (y1 - y0) * 0.54);
        let stage = SchematicStage::upright(center, 0.195 * box_fit, ux);

        self.telemetry.transfer(|speed_mps, _, _, _| {
            let content = ShipSchematicContent::new(&self.wireframe, speed_mps, stage, bounds);
            BootFrameOverlay::new(content, bounds, self.ignition, ux).emit(target);
        });
    }
}

/// `OpticOverlay` decorator layering the framed upright 2D spacecraft thruster & propulsion HUD (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct WireframeShipOverlay<O> {
    origin: O,
    card: WireframeShipCard,
}

impl<O> WireframeShipOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_card(origin: O, card: WireframeShipCard) -> Self {
        Self { origin, card }
    }

    #[cfg(test)]
    pub const fn with_telemetry(
        origin: O,
        wireframe: HullWireframe,
        telemetry: ThrustTelemetry,
        inv_aspect: f32,
    ) -> Self {
        Self::from_card(origin, WireframeShipCard::new(wireframe, telemetry, EngineIgnition::Online, inv_aspect))
    }

    #[cfg(test)]
    pub const fn with_ignition(
        origin: O,
        wireframe: HullWireframe,
        telemetry: ThrustTelemetry,
        ignition: EngineIgnition,
        inv_aspect: f32,
    ) -> Self {
        Self::from_card(origin, WireframeShipCard::new(wireframe, telemetry, ignition, inv_aspect))
    }
}

impl<O: OpticOverlay> OpticOverlay for WireframeShipOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        self.card.emit(target);
    }
}
