use glam::Vec3;
use world::{MeshTarget, Quad};
use crate::drive::{OverdrivePhase, OverdriveReadout};
use crate::menu::widget::ScreenPoint;
use super::overlays::{OpticOverlay, SilentOverlay};
use super::propulsion_arcs::PropulsionArcsOverlay;
use super::thrust_telemetry::ThrustTelemetry;

const DANGER_RED: Vec3 = Vec3::new(1.00, 0.26, 0.20);
const MAX_GOLD: Vec3 = Vec3::new(1.00, 0.92, 0.44);

struct ArcProbe {
    left: (usize, usize),
    right_quads: usize,
    max_gold: usize,
    danger_red: usize,
}

impl ArcProbe {
    const fn empty() -> Self {
        Self { left: (0, 0), right_quads: 0, max_gold: 0, danger_red: 0 }
    }
}

impl MeshTarget for ArcProbe {
    fn push_quad(&mut self, quad: Quad) {
        let glow = quad.radiate(|g| g);
        quad.transfer(|v0, _, v2, _, _, col| {
            let cx = (v0.x + v2.x) * 0.5;
            if cx < -0.20 {
                self.left.0 += 1;
                if glow > 0.50 {
                    self.left.1 += 1;
                }
            } else if cx > 0.20 {
                self.right_quads += 1;
            }
            if glow > 0.95 && (col - MAX_GOLD).length() < 0.03 {
                self.max_gold += 1;
            }
            if cx < -0.20 && glow > 0.90 && (col - DANGER_RED).length() < 0.03 {
                self.danger_red += 1;
            }
        });
    }
}

#[test]
fn concentric_dual_track_thrust_and_gload_arcs_flank_compass_ring_and_light_max() {
    let mut probe = ArcProbe::empty();
    PropulsionArcsOverlay::from_parts(
        SilentOverlay,
        ThrustTelemetry::new(1_420.0, 0.75, 5.2, 4.0),
        (ScreenPoint::center(), 0.5625),
        (1.0, false),
    )
    .emit(&mut probe);
    assert!(probe.left.0 >= 30 && probe.right_quads >= 30 && probe.max_gold >= 2);
}

#[test]
fn overdrive_and_juice_project_thermal_inner_track_and_relabel_arcs_without_extra_widgets() {
    let mut nominal = ArcProbe::empty();
    PropulsionArcsOverlay::from_parts(
        SilentOverlay,
        ThrustTelemetry::new(900.0, 0.0, 6.0, 8.5),
        (ScreenPoint::center(), 0.5625),
        (1.0, true),
    )
    .emit(&mut nominal);

    let mut armed_below_max = ArcProbe::empty();
    let armed_ovr = OverdriveReadout::new(OverdrivePhase::Overdrive, 0.0, false);
    PropulsionArcsOverlay::from_parts(
        SilentOverlay,
        ThrustTelemetry::with_overdrive(900.0, 0.0, (5.0, 8.5), armed_ovr),
        (ScreenPoint::center(), 0.5625),
        (0.70, true),
    )
    .emit(&mut armed_below_max);

    let mut overloaded = ArcProbe::empty();
    let hot_ovr = OverdriveReadout::new(OverdrivePhase::Overdrive, 0.80, true);
    PropulsionArcsOverlay::from_parts(
        SilentOverlay,
        ThrustTelemetry::with_overdrive(900.0, 0.0, (11.5, 13.5), hot_ovr),
        (ScreenPoint::center(), 0.5625),
        (1.50, true),
    )
    .emit(&mut overloaded);

    assert!(nominal.danger_red == 0 && armed_below_max.danger_red == 0);
    assert!(overloaded.danger_red > 4 && overloaded.right_quads >= 30);
}

#[test]
fn overdrive_arc_grows_visibly_from_hundred_to_one_fifty_percent() {
    let ovr = OverdriveReadout::new(OverdrivePhase::Overdrive, 0.25, true);
    let mut at_100 = ArcProbe::empty();
    PropulsionArcsOverlay::from_parts(
        SilentOverlay,
        ThrustTelemetry::with_overdrive(900.0, 0.0, (8.0, 13.5), ovr),
        (ScreenPoint::center(), 0.5625),
        (1.00, true),
    )
    .emit(&mut at_100);

    let mut at_150 = ArcProbe::empty();
    PropulsionArcsOverlay::from_parts(
        SilentOverlay,
        ThrustTelemetry::with_overdrive(900.0, 0.0, (12.0, 13.5), ovr),
        (ScreenPoint::center(), 0.5625),
        (1.50, true),
    )
    .emit(&mut at_150);

    assert!(OverdrivePhase::Overdrive.ceiling_fraction(1.00) < 0.70);
    assert!((OverdrivePhase::Overdrive.ceiling_fraction(1.50) - 1.0).abs() < 1e-4);
    assert!(at_150.left.1 > at_100.left.1);
}
