use glam::{Vec2, Vec3};
use world::MeshTarget;
use crate::drive::OverdriveReadout;
use super::holo_hull::ShipGlyph;
use super::phosphor::PhosphorTone;
use super::wire_stage::SchematicStage;

const LABEL_DIM: Vec3 = PhosphorTone::StationLabel.color();
const LABEL_BRIGHT: Vec3 = PhosphorTone::NominalBeam.color();

/// Immutable speed, braking-demand, live G-envelope, and `OverdriveReadout` telemetry (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ThrustTelemetry {
    speed_mps: f32,
    brake_demand: f32,
    g_envelope: (f32, f32),
    overdrive: OverdriveReadout,
}

impl ThrustTelemetry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_overdrive(
        speed_mps: f32,
        brake_demand: f32,
        g_envelope: (f32, f32),
        overdrive: OverdriveReadout,
    ) -> Self {
        Self { speed_mps, brake_demand, g_envelope, overdrive }
    }

    #[cfg(test)]
    pub const fn new(speed_mps: f32, brake_demand: f32, g_load: f32, onset_g: f32) -> Self {
        Self::with_overdrive(speed_mps, brake_demand, (g_load, onset_g), OverdriveReadout::nominal())
    }

    #[cfg(test)]
    pub const fn idle() -> Self {
        Self::new(0.0, 0.0, 0.0, 4.0)
    }

    /// Transfers `(speed_mps, brake_demand, g_load, onset_g)` to HUD decorators without getters.
    pub fn transfer<R>(self, f: impl FnOnce(f32, f32, f32, f32) -> R) -> R {
        f(self.speed_mps, self.brake_demand, self.g_envelope.0, self.g_envelope.1)
    }

    /// Transfers propulsion telemetry paired with `OverdriveReadout` to arc decorators without getters.
    pub fn transfer_overdrive<R>(self, f: impl FnOnce(f32, f32, f32, f32, OverdriveReadout) -> R) -> R {
        f(self.speed_mps, self.brake_demand, self.g_envelope.0, self.g_envelope.1, self.overdrive)
    }
}

/// `ShipGlyph` decorator rendering the calm, stationary `SPEED` readout at the rocket frame base (`2` fields).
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
