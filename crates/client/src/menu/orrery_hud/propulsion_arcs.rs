use glam::{Vec2, Vec3};
use world::{HullWireframe, JetTone, MeshTarget};
use crate::drive::{OverdrivePhase, OverdriveReadout};
use crate::menu::widget::ScreenPoint;
use super::curved_arc::{
    ArcCaptions, ArcFrame, ArcLayer, ArcRail, InnerTrackArc, SegmentedArc, ThresholdTickArc,
};
use super::hud_pen::HudPen;
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;
use super::thrust_telemetry::ThrustTelemetry;

const HALF_SPAN: f32 = 34.0_f32.to_radians();

const WELL_HUD: Vec3 = PhosphorTone::GlassTint.color();
const RAIL_HUD: Vec3 = PhosphorTone::SpineRule.color();
const LABEL_DIM: Vec3 = PhosphorTone::StationLabel.color();
const LABEL_BRIGHT: Vec3 = PhosphorTone::NominalBeam.color();
const THRUST_HUD: Vec3 = PhosphorTone::NominalBeam.color();
const FUSION_HUD: Vec3 = PhosphorTone::CautionBeam.color();
const MAX_GOLD: Vec3 = Vec3::new(1.00, 0.92, 0.44);
const SAFE_GREEN: Vec3 = PhosphorTone::NominalBeam.color();
const WARN_AMBER: Vec3 = Vec3::new(1.00, 0.76, 0.22);
const DANGER_RED: Vec3 = Vec3::new(1.00, 0.26, 0.20);

/// `ArcLayer` decorator projecting reactor `core_heat` on the inner track only when thermally elevated (`2` fields).
struct ThermalArcLayer<L> {
    origin: L,
    thermal: (f32, bool),
}

impl<L> ThermalArcLayer<L> {
    const fn new(origin: L, core_heat: f32, scrammed: bool) -> Self {
        Self { origin, thermal: (core_heat, scrammed) }
    }
}

impl<L: ArcLayer> ArcLayer for ThermalArcLayer<L> {
    fn paint(&self, frame: ArcFrame, target: &mut dyn MeshTarget) {
        let (core_heat, scrammed) = self.thermal;
        if core_heat > 0.02 {
            let col = if scrammed || core_heat >= 0.72 { DANGER_RED } else { WARN_AMBER };
            InnerTrackArc::new(&self.origin, (0.0, core_heat.clamp(0.0, 1.0)), col, 0.95)
                .paint(frame, target);
        } else {
            InnerTrackArc::new(&self.origin, (0.0, 0.0), WELL_HUD, -0.32).paint(frame, target);
        }
    }
}

/// `ArcLayer` decorator projecting a `100%` nominal safety tick whenever `OverdrivePhase::Overdrive` expands the scale (`2` fields).
struct NominalTickLayer<L> {
    origin: L,
    phase: OverdrivePhase,
}

impl<L> NominalTickLayer<L> {
    const fn new(origin: L, phase: OverdrivePhase) -> Self {
        Self { origin, phase }
    }
}

impl<L: ArcLayer> ArcLayer for NominalTickLayer<L> {
    fn paint(&self, frame: ArcFrame, target: &mut dyn MeshTarget) {
        if self.phase == OverdrivePhase::Overdrive {
            ThresholdTickArc::new(&self.origin, self.phase.ceiling_fraction(1.0), WARN_AMBER, 0.96)
                .paint(frame, target);
        } else {
            self.origin.paint(frame, target);
        }
    }
}

impl<L: ArcLayer> ArcLayer for &L {
    fn paint(&self, frame: ArcFrame, target: &mut dyn MeshTarget) {
        (*self).paint(frame, target);
    }
}

/// `OpticOverlay` decorator projecting concentric dual-track `THRUST` (left) and `G-LOAD` (right)
/// HUD arcs flanking the central compass ring (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct PropulsionArcsOverlay<O> {
    origin: O,
    telemetry: ThrustTelemetry,
    reticle_ux_gain: (ScreenPoint, f32, f32),
    thrust_mode: (f32, bool),
}

impl<O> PropulsionArcsOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_scaled_parts(
        origin: O,
        telemetry: ThrustTelemetry,
        reticle_ux_gain: (ScreenPoint, f32, f32),
        thrust_mode: (f32, bool),
    ) -> Self {
        Self { origin, telemetry, reticle_ux_gain, thrust_mode }
    }

    #[cfg(test)]
    pub const fn from_parts(
        origin: O,
        telemetry: ThrustTelemetry,
        (reticle, inv_aspect): (ScreenPoint, f32),
        thrust_mode: (f32, bool),
    ) -> Self {
        Self::from_scaled_parts(origin, telemetry, (reticle, inv_aspect, 1.0), thrust_mode)
    }

    pub fn from_wireframe_scaled(
        origin: O,
        wireframe: &HullWireframe,
        telemetry: ThrustTelemetry,
        reticle: ScreenPoint,
        (inv_aspect, text_gain): (f32, f32),
    ) -> Self {
        let mut main_thr = 0.0_f32;
        let mut fusion_lit = false;
        wireframe.visit_jets(|tone, _, _, thr| match tone {
            JetTone::BellAmber => main_thr = main_thr.max(thr),
            JetTone::FusionBlue => {
                main_thr = main_thr.max(thr);
                if thr > 0.02 {
                    fusion_lit = true;
                }
            }
            JetTone::VernierCyan => {}
        });
        Self::from_scaled_parts(origin, telemetry, (reticle, inv_aspect, text_gain), (main_thr.clamp(0.0, 1.6), fusion_lit))
    }

    fn emit_thrust_arc(
        &self,
        pen: HudPen,
        center: Vec2,
        brake_demand: f32,
        overdrive: OverdriveReadout,
        target: &mut dyn MeshTarget,
    ) {
        let (main_thr, fusion_lit) = self.thrust_mode;
        let pi = std::f32::consts::PI;
        let frame = ArcFrame::new(pen, center, (pi + HALF_SPAN, pi - HALF_SPAN));
        overdrive.transfer(|phase, core_heat, _| {
            let hot = core_heat >= 0.72;
            let full = main_thr >= 0.98;
            let overloaded = main_thr > 1.005;
            let bar_level = phase.ceiling_fraction(main_thr);
            let pct = (main_thr * 100.0).round() as u32;
            let (bar_thr, fill_col, cap_col, rail_lit, top, bot_text) = match phase {
                OverdrivePhase::Scram => (
                    0.0,
                    DANGER_RED,
                    DANGER_RED,
                    true,
                    ("SCRAM", DANGER_RED),
                    String::from("COOL"),
                ),
                OverdrivePhase::Overdrive if overloaded => {
                    let col = if hot { DANGER_RED } else { WARN_AMBER };
                    (bar_level, col, col, true, ("OVR", col), format!("{pct}%"))
                }
                OverdrivePhase::Overdrive => {
                    let fill = if fusion_lit { FUSION_HUD } else { THRUST_HUD };
                    (bar_level, fill, WARN_AMBER, full, ("OVR", WARN_AMBER), format!("{pct}%"))
                }
                OverdrivePhase::Nominal => {
                    let fill = if fusion_lit { FUSION_HUD } else { THRUST_HUD };
                    let cap = if full { if fusion_lit { LABEL_BRIGHT } else { MAX_GOLD } } else { fill };
                    let top = if full { ("MAX", cap) } else { ("THR", LABEL_DIM) };
                    (bar_level, fill, cap, full, top, format!("{pct}%"))
                }
            };
            let (rail_col, rail_glow) = if rail_lit { (cap_col, 0.96) } else { (RAIL_HUD, -0.68) };
            let bot_col = if rail_lit { cap_col } else if bar_thr > 0.005 { fill_col } else { LABEL_DIM };
            let segs = SegmentedArc::new(
                ArcRail::new(rail_col, rail_glow),
                (bar_thr, if rail_lit { 0.99 } else { 0.92 }),
                fill_col,
                cap_col,
            );
            if brake_demand > 0.01 {
                let req = phase.ceiling_fraction(brake_demand);
                let enough = main_thr >= brake_demand - 0.06;
                let track = InnerTrackArc::new(segs, (0.0, req), if enough { FUSION_HUD } else { DANGER_RED }, 0.94);
                let ticked = ThresholdTickArc::new(track, req, if enough { SAFE_GREEN } else { DANGER_RED }, 0.99);
                ArcCaptions::new(ticked, top, (bot_text.as_str(), bot_col)).paint(frame, target);
            } else {
                let thermal = ThermalArcLayer::new(segs, core_heat, phase == OverdrivePhase::Scram);
                let marked = NominalTickLayer::new(thermal, phase);
                ArcCaptions::new(marked, top, (bot_text.as_str(), bot_col)).paint(frame, target);
            }
        });
    }

    fn emit_gload_arc(
        &self,
        pen: HudPen,
        center: Vec2,
        g_load: f32,
        onset_g: f32,
        juice_active: bool,
        target: &mut dyn MeshTarget,
    ) {
        let frame = ArcFrame::new(pen, center, (-HALF_SPAN, HALF_SPAN));
        let g = g_load.max(0.0);
        let limit = onset_g.max(2.0);
        let ceiling = (limit * 1.35).max(10.0);
        let (bar_col, critical) = if g >= limit {
            (DANGER_RED, true)
        } else if g >= limit * 0.70 {
            (WARN_AMBER, false)
        } else {
            (SAFE_GREEN, false)
        };
        let (rail_col, rail_glow) = if critical { (DANGER_RED, 0.96) } else { (RAIL_HUD, -0.68) };
        let g_frac = g / ceiling;
        let lim_frac = (limit / ceiling).clamp(0.1, 0.95);
        let g_label = format!("{g:.1}G");
        let top = if critical {
            ("G-LOAD", DANGER_RED)
        } else if juice_active {
            ("JUICE", SAFE_GREEN)
        } else {
            ("G-LOAD", LABEL_DIM)
        };

        let gauge = ArcCaptions::new(
            ThresholdTickArc::new(
                InnerTrackArc::new(
                    SegmentedArc::new(
                        ArcRail::new(rail_col, rail_glow),
                        (g_frac, if critical { 0.99 } else { 0.94 }),
                        bar_col,
                        bar_col,
                    ),
                    (g_frac, lim_frac),
                    SAFE_GREEN,
                    0.88,
                ),
                lim_frac,
                DANGER_RED,
                0.96,
            ),
            top,
            (&g_label, if g >= 0.15 { bar_col } else { LABEL_DIM }),
        );
        gauge.paint(frame, target);
    }
}

impl<O: OpticOverlay> OpticOverlay for PropulsionArcsOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        let (reticle, ux, gain) = self.reticle_ux_gain;
        let center = reticle.transfer(Vec2::new);
        let pen = HudPen::with_gain(center, ux, gain);
        self.telemetry.transfer_overdrive(|_, brake_demand, g_load, onset_g, overdrive| {
            let juice_active = overdrive.transfer(|_, _, juice| juice);
            self.emit_thrust_arc(pen, center, brake_demand, overdrive, target);
            self.emit_gload_arc(pen, center, g_load, onset_g, juice_active, target);
        });
    }
}
