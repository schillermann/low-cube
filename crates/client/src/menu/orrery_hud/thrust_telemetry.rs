use glam::{Vec2, Vec3};
use world::{HullWireframe, JetTone, MeshTarget, Quad};
use super::holo_hull::ShipGlyph;
use super::phosphor::PhosphorTone;
use super::wire_stage::SchematicStage;

const WELL_DARK: Vec3 = PhosphorTone::BadgeWell.color();
const BORDER_DIM: Vec3 = PhosphorTone::SpineRule.color();
const LABEL_DIM: Vec3 = PhosphorTone::StationLabel.color();
const LABEL_BRIGHT: Vec3 = PhosphorTone::NominalBeam.color();
const THRUST_HUD: Vec3 = PhosphorTone::NominalBeam.color();
const FUSION_HUD: Vec3 = PhosphorTone::CautionBeam.color();
const MAX_GOLD: Vec3 = Vec3::new(1.00, 0.92, 0.44);
const SAFE_GREEN: Vec3 = PhosphorTone::NominalBeam.color();
const WARN_AMBER: Vec3 = Vec3::new(1.00, 0.76, 0.22);
const DANGER_RED: Vec3 = Vec3::new(1.00, 0.26, 0.20);

/// Immutable speed, braking-demand, live G-load, and seat G-limit telemetry (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ThrustTelemetry {
    speed_mps: f32,
    brake_demand: f32,
    g_load: f32,
    onset_g: f32,
}

impl ThrustTelemetry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(speed_mps: f32, brake_demand: f32, g_load: f32, onset_g: f32) -> Self {
        Self { speed_mps, brake_demand, g_load, onset_g }
    }

    #[cfg(test)]
    pub const fn idle() -> Self {
        Self::new(0.0, 0.0, 0.0, 4.0)
    }

    /// Transfers `(speed_mps, brake_demand, g_load, onset_g)` to `ShipGlyph` decorators without getters.
    pub fn transfer<R>(self, f: impl FnOnce(f32, f32, f32, f32) -> R) -> R {
        f(self.speed_mps, self.brake_demand, self.g_load, self.onset_g)
    }
}

/// Vertical glass-well gauge geometry encapsulating frame, fill, cap, and threshold tick emission (`2` fields).
#[derive(Clone, Copy, Debug)]
struct GaugeWell {
    rect: (f32, f32, f32, f32),
    pad_ratio: f32,
}

impl GaugeWell {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(rect: (f32, f32, f32, f32), pad_ratio: f32) -> Self {
        Self { rect, pad_ratio }
    }

    fn emit_quad(&self, rect: (f32, f32, f32, f32), col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let norm = if glow < 0.0 { Vec3::new(0.0, 1.0, 1.0) } else { Vec3::Z };
        target.push_quad(Quad::glowing(
            Vec3::new(rect.0, rect.1, 0.0),
            Vec3::new(rect.2, rect.1, 0.0),
            Vec3::new(rect.2, rect.3, 0.0),
            Vec3::new(rect.0, rect.3, 0.0),
            norm,
            col,
            glow,
        ));
    }

    fn emit_frame(&self, stage: SchematicStage, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        self.emit_quad(self.rect, WELL_DARK, -0.52, target);
        let (x0, y0, x1, y1) = self.rect;
        let w = if glow > 0.0 { 0.0020 } else { 0.0014 };
        for (a, b) in [
            (Vec2::new(x0, y0), Vec2::new(x1, y0)),
            (Vec2::new(x1, y0), Vec2::new(x1, y1)),
            (Vec2::new(x1, y1), Vec2::new(x0, y1)),
            (Vec2::new(x0, y1), Vec2::new(x0, y0)),
        ] {
            stage.emit_beam(a, b, w, col, glow, target);
        }
        // Subtle 25% / 50% / 75% HUD graduation ticks along gauge edge
        for frac in [0.25_f32, 0.50, 0.75] {
            let y = y0 + (y1 - y0) * frac;
            stage.emit_beam(Vec2::new(x1, y), Vec2::new(x1 + 0.005, y), 0.0011, BORDER_DIM, -0.64, target);
        }
    }

    fn emit_fill(&self, frac: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        if frac <= 0.01 {
            return;
        }
        let (x0, y0, x1, y1) = self.rect;
        let pad_x = (x1 - x0) * self.pad_ratio;
        let pad_y = 0.005;
        let inner_h = (y1 - y0 - pad_y * 2.0).max(0.001);
        let y_top = y0 + pad_y + inner_h * frac.clamp(0.0, 1.0);
        self.emit_quad((x0 + pad_x, y0 + pad_y, x1 - pad_x, y_top), col, glow, target);
    }

    fn emit_max_cap(&self, col: Vec3, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.rect;
        let pad_x = (x1 - x0) * self.pad_ratio * 0.5;
        let cap_y = (y1 - 0.014).max(y0 + 0.005);
        self.emit_quad((x0 + pad_x, cap_y, x1 - pad_x, y1 - 0.002), col, 0.99, target);
    }

    fn emit_tick(&self, stage: SchematicStage, frac: f32, overhang: f32, col: Vec3, glow: f32, target: &mut dyn MeshTarget) {
        let (x0, y0, x1, y1) = self.rect;
        let pad_y = 0.005;
        let y = y0 + pad_y + (y1 - y0 - pad_y * 2.0).max(0.001) * frac.clamp(0.0, 1.0);
        stage.emit_beam(Vec2::new(x0 - overhang, y), Vec2::new(x1 + overhang, y), 0.0024, col, glow, target);
    }

    fn emit_labels(&self, stage: SchematicStage, top: (&str, Vec3), bot: (&str, Vec3), target: &mut dyn MeshTarget) {
        let cx = (self.rect.0 + self.rect.2) * 0.5;
        stage.emit_caption(top.0, (0.0034, 0.0049), Vec2::new(cx, self.rect.3 + 0.022), top.1, target);
        stage.emit_caption(bot.0, (0.0039, 0.0056), Vec2::new(cx, self.rect.1 - 0.024), bot.1, target);
    }
}

/// `ShipGlyph` decorator rendering the vertical `THRUST` bar (`0-100%`, `MAX` cap, brake tick) (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ThrustBarLayer<'a, G> {
    origin: G,
    wireframe: &'a HullWireframe,
    brake_demand: f32,
}

impl<'a, G> ThrustBarLayer<'a, G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, wireframe: &'a HullWireframe, brake_demand: f32) -> Self {
        Self { origin, wireframe, brake_demand }
    }

    fn sample_main(&self) -> (f32, bool) {
        let mut main_thr = 0.0_f32;
        let mut fusion_lit = false;
        self.wireframe.visit_jets(|tone, _, _, thr| match tone {
            JetTone::BellAmber => main_thr = main_thr.max(thr),
            JetTone::FusionBlue => {
                main_thr = main_thr.max(thr);
                if thr > 0.02 {
                    fusion_lit = true;
                }
            }
            JetTone::VernierCyan => {}
        });
        (main_thr.clamp(0.0, 1.0), fusion_lit)
    }
}

impl<G: ShipGlyph> ShipGlyph for ThrustBarLayer<'_, G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

        let (main_thr, fusion_lit) = self.sample_main();
        let (w, h) = (bounds.2 - bounds.0, bounds.3 - bounds.1);
        let well = GaugeWell::new((bounds.0 + w * 0.61, bounds.1 + h * 0.22, bounds.0 + w * 0.72, bounds.1 + h * 0.80), 0.14);

        let full = main_thr >= 0.98;
        let fill_col = if fusion_lit { FUSION_HUD } else { THRUST_HUD };
        let cap_col = if fusion_lit { LABEL_BRIGHT } else { MAX_GOLD };
        let (border_col, border_glow) = if full { (cap_col, 0.98) } else { (BORDER_DIM, -0.74) };
        well.emit_frame(stage, border_col, border_glow, target);
        well.emit_fill(main_thr, fill_col, if full { 0.99 } else { 0.94 }, target);
        if full {
            well.emit_max_cap(cap_col, target);
        }
        if self.brake_demand > 0.01 {
            let req = self.brake_demand.clamp(0.0, 1.0);
            let enough = self.brake_demand <= 1.0 && main_thr >= req - 0.06;
            well.emit_tick(stage, req, 0.008, if enough { SAFE_GREEN } else { DANGER_RED }, 0.99, target);
        }

        let pct = (main_thr * 100.0).round() as u32;
        let pct_label = format!("{pct}%");
        let top_col = if full { cap_col } else { LABEL_DIM };
        let bot_col = if full { cap_col } else if pct > 0 { fill_col } else { LABEL_DIM };
        well.emit_labels(stage, (if full { "MAX" } else { "THRUST" }, top_col), (&pct_label, bot_col), target);
    }
}

/// `ShipGlyph` decorator rendering the live biological `G-LOAD` bar with seat-tolerance threshold (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct GLoadBarLayer<G> {
    origin: G,
    g_load: f32,
    onset_g: f32,
}

impl<G> GLoadBarLayer<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, g_load: f32, onset_g: f32) -> Self {
        Self { origin, g_load, onset_g }
    }
}

impl<G: ShipGlyph> ShipGlyph for GLoadBarLayer<G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

        let (w, h) = (bounds.2 - bounds.0, bounds.3 - bounds.1);
        let well = GaugeWell::new((bounds.0 + w * 0.79, bounds.1 + h * 0.22, bounds.0 + w * 0.89, bounds.1 + h * 0.80), 0.16);

        let g = self.g_load.max(0.0);
        let limit = self.onset_g.max(2.0);
        let ceiling = (limit * 1.35).max(10.0);
        let (bar_col, critical) = if g >= limit {
            (DANGER_RED, true)
        } else if g >= limit * 0.70 {
            (WARN_AMBER, false)
        } else {
            (SAFE_GREEN, false)
        };
        let (border_col, border_glow) = if critical { (DANGER_RED, 0.98) } else { (BORDER_DIM, -0.70) };
        well.emit_frame(stage, border_col, border_glow, target);
        well.emit_fill(g / ceiling, bar_col, if critical { 0.99 } else { 0.95 }, target);
        well.emit_tick(stage, (limit / ceiling).clamp(0.1, 0.95), 0.006, DANGER_RED, 0.96, target);

        let g_label = format!("{:.1}G", g);
        let top_col = if critical { DANGER_RED } else { LABEL_DIM };
        let bot_col = if g >= 0.15 { bar_col } else { LABEL_DIM };
        well.emit_labels(stage, ("G-LOAD", top_col), (&g_label, bot_col), target);
    }
}

/// `ShipGlyph` decorator rendering the calm, stationary `SPEED` readout at the card base (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SpeedReadoutLayer<G> {
    origin: G,
    speed_mps: f32,
}

impl<G> SpeedReadoutLayer<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: G, speed_mps: f32) -> Self {
        Self { origin, speed_mps }
    }
}

impl<G: ShipGlyph> ShipGlyph for SpeedReadoutLayer<G> {
    fn paint(&self, stage: SchematicStage, bounds: (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        self.origin.paint(stage, bounds, target);

        let s = self.speed_mps.max(0.0);
        let label = if s >= 1_000.0 {
            format!("SPEED {:.1} KM/S", s * 0.001)
        } else {
            format!("SPEED {:.0} M/S", s)
        };
        let pos = Vec2::new(bounds.0 + (bounds.2 - bounds.0) * 0.50, bounds.1 + 0.036);
        let col = if s >= 0.5 { LABEL_BRIGHT } else { LABEL_DIM };
        stage.emit_caption(&label, (0.0040, 0.0058), pos, col, target);
    }
}
