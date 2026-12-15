use crate::MeshTarget;
use super::tablet::{GlowInk, TabletDisplay, TabletSurface};

/// `TabletDisplay` decorator painting the upper-left 2×2 tactical subsystem status bays (`1` field).
pub(super) struct SubsystemMatrix<D> {
    origin: D,
}

impl<D> SubsystemMatrix<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for SubsystemMatrix<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.frame([0.04, 0.50, 0.46, 0.89], (0.010, 0.0035), GlowInk::cyan(0.86), target);
        let bays = [
            ([0.07, 0.71, 0.23, 0.85], GlowInk::crimson(0.90)),
            ([0.27, 0.71, 0.43, 0.85], GlowInk::blue(0.90)),
            ([0.07, 0.53, 0.23, 0.67], GlowInk::cyan(0.90)),
            ([0.27, 0.53, 0.43, 0.67], GlowInk::blue(0.90)),
        ];
        for (bounds, ink) in bays {
            s.rect(bounds, 0.0045, ink, target);
        }
    }
}

/// `TabletDisplay` decorator painting the upper-right star-sensor plot and target reticle (`1` field).
pub(super) struct SensorPlot<D> {
    origin: D,
}

impl<D> SensorPlot<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for SensorPlot<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.rect([0.50, 0.50, 0.96, 0.89], 0.003, GlowInk::navy(0.55), target);
        s.frame([0.50, 0.50, 0.96, 0.89], (0.010, 0.004), GlowInk::cyan(0.88), target);
        s.frame([0.69, 0.66, 0.77, 0.74], (0.009, 0.005), GlowInk::ice(0.98), target);
        for (du, dv) in [(0.58, 0.60), (0.64, 0.78), (0.73, 0.70), (0.84, 0.81), (0.87, 0.58)] {
            s.rect([du - 0.012, dv - 0.014, du + 0.012, dv + 0.014], 0.0055, GlowInk::ice(0.98), target);
        }
    }
}

/// `TabletDisplay` decorator painting the lower-left horizontal reactor & capacitor bar meters (`1` field).
pub(super) struct ReactorBars<D> {
    origin: D,
}

impl<D> ReactorBars<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for ReactorBars<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.frame([0.04, 0.06, 0.52, 0.45], (0.010, 0.0035), GlowInk::blue(0.82), target);
        for (idx, fill) in [(0, 0.44), (1, 0.36), (2, 0.41), (3, 0.28)] {
            let v0 = 0.10 + (idx as f32) * 0.085;
            let ink = if idx == 2 { GlowInk::cyan(0.92) } else { GlowInk::blue(0.92) };
            s.rect([0.07, v0, 0.07 + fill, v0 + 0.045], 0.0048, ink, target);
        }
    }
}

/// `TabletDisplay` decorator painting the lower-right hull profile schematic and bus status strip (`1` field).
pub(super) struct HullBusStrip<D> {
    origin: D,
}

impl<D> HullBusStrip<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for HullBusStrip<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.frame([0.56, 0.06, 0.96, 0.45], (0.010, 0.0035), GlowInk::cyan(0.84), target);
        s.rect([0.62, 0.28, 0.90, 0.36], 0.0048, GlowInk::blue(0.88), target);
        s.rect([0.84, 0.30, 0.93, 0.34], 0.0052, GlowInk::ice(0.96), target);
        for i in 0..5 {
            let u0 = 0.59 + (i as f32) * 0.070;
            let ink = if i < 4 { GlowInk::cyan(0.90) } else { GlowInk::ice(0.90) };
            s.rect([u0, 0.11, u0 + 0.052, 0.21], 0.0048, ink, target);
        }
    }
}

/// `TabletDisplay` decorator painting the vertical Dart silhouette and live attitude gimbal (`3` fields).
pub(super) struct AttitudeGimbal<D> {
    origin: D,
    motion: (f32, f32),
    guidance: bool,
}

impl<D> AttitudeGimbal<D> {
    pub(super) const fn new(origin: D, motion: (f32, f32), guidance: bool) -> Self {
        Self { origin, motion, guidance }
    }
}

impl<D: TabletDisplay> TabletDisplay for AttitudeGimbal<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        let (thrust, stick) = (self.motion.0.clamp(-1.0, 1.0), self.motion.1.clamp(-1.0, 1.0));
        let accent = GlowInk::drive_accent(thrust, self.guidance);

        s.rect([0.42, 0.938, 0.58, 0.954], 0.005, accent, target);
        s.rect([0.06, 0.42, 0.94, 0.89], 0.003, GlowInk::navy(0.50), target);
        s.frame([0.06, 0.42, 0.94, 0.89], (0.010, 0.004), GlowInk::blue(0.86), target);
        s.ring([0.50, 0.64, 0.34, 0.10], (0.014, 0.0045), GlowInk::cyan(0.92), target);
        s.rect([0.494, 0.44, 0.506, 0.87], 0.0042, GlowInk::blue(0.78), target);
        s.rect([0.10, 0.634, 0.90, 0.646], 0.0042, GlowInk::blue(0.78), target);

        s.rect([0.455, 0.49, 0.545, 0.76], 0.005, GlowInk::blue(0.94), target);
        s.rect([0.475, 0.76, 0.525, 0.84], 0.0052, GlowInk::ice(0.98), target);
        s.rect([0.42, 0.52, 0.58, 0.57], 0.005, GlowInk::cyan(0.92), target);

        let pip_u = (0.50 + stick * 0.24).clamp(0.18, 0.82);
        s.rect([pip_u - 0.032, 0.618, pip_u + 0.032, 0.662], 0.006, GlowInk::ice(1.00), target);
    }
}

/// `TabletDisplay` decorator painting the lower-left tabular thruster readout rows (`1` field).
pub(super) struct ThrusterTable<D> {
    origin: D,
}

impl<D> ThrusterTable<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for ThrusterTable<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.frame([0.06, 0.06, 0.56, 0.38], (0.010, 0.0035), GlowInk::cyan(0.84), target);
        for row in 0..4 {
            let v0 = 0.095 + (row as f32) * 0.068;
            let bar_w = 0.20 + ((row % 3) as f32) * 0.07;
            s.rect([0.09, v0, 0.09 + bar_w, v0 + 0.032], 0.0048, GlowInk::cyan(0.88), target);
            s.rect([0.44, v0, 0.53, v0 + 0.032], 0.0048, GlowInk::blue(0.85), target);
        }
    }
}

/// `TabletDisplay` decorator painting the lower-right live Epstein drive burn gauge (`3` fields).
pub(super) struct DriveBurnGauge<D> {
    origin: D,
    thrust: f32,
    guidance: bool,
}

impl<D> DriveBurnGauge<D> {
    pub(super) const fn new(origin: D, thrust: f32, guidance: bool) -> Self {
        Self { origin, thrust, guidance }
    }
}

impl<D: TabletDisplay> TabletDisplay for DriveBurnGauge<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        let burn = self.thrust.clamp(-1.0, 1.0);
        let ink = GlowInk::drive_accent(burn, self.guidance);
        s.frame([0.60, 0.06, 0.94, 0.38], (0.010, 0.0035), GlowInk::cyan(0.84), target);
        let burn_h = 0.06 + burn.max(0.0) * 0.20;
        s.rect([0.64, 0.09, 0.76, 0.09 + burn_h], 0.0052, ink, target);
        s.rect([0.80, 0.09, 0.90, 0.34], 0.0048, GlowInk::blue(0.86), target);
    }
}

/// `TabletDisplay` decorator painting the starboard left-column Delta-V & RCS bar gauges (`1` field).
pub(super) struct PropellantBars<D> {
    origin: D,
}

impl<D> PropellantBars<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for PropellantBars<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.frame([0.04, 0.06, 0.24, 0.89], (0.010, 0.0035), GlowInk::blue(0.84), target);
        s.rect([0.07, 0.10, 0.125, 0.72], 0.0048, GlowInk::cyan(0.92), target);
        s.rect([0.155, 0.10, 0.21, 0.56], 0.0048, GlowInk::blue(0.90), target);
        s.rect([0.07, 0.78, 0.21, 0.85], 0.005, GlowInk::ice(0.96), target);
    }
}

/// `TabletDisplay` decorator painting the circular tactical radar graticule and contacts (`1` field).
pub(super) struct RadarScope<D> {
    origin: D,
}

impl<D> RadarScope<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for RadarScope<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.rect([0.27, 0.18, 0.80, 0.89], 0.003, GlowInk::navy(0.55), target);
        s.frame([0.27, 0.18, 0.80, 0.89], (0.010, 0.004), GlowInk::cyan(0.88), target);
        s.ring([0.535, 0.535, 0.22, 0.27], (0.013, 0.0045), GlowInk::blue(0.88), target);
        s.ring([0.535, 0.535, 0.11, 0.135], (0.012, 0.0048), GlowInk::cyan(0.92), target);
        s.rect([0.529, 0.22, 0.541, 0.85], 0.0044, GlowInk::blue(0.76), target);
        s.rect([0.30, 0.529, 0.77, 0.541], 0.0044, GlowInk::blue(0.76), target);
        s.rect([0.515, 0.512, 0.555, 0.558], 0.0056, GlowInk::ice(0.98), target);
        let blips = [
            (0.42, 0.67, GlowInk::ice(0.98)),
            (0.65, 0.63, GlowInk::cyan(0.98)),
            (0.61, 0.36, GlowInk::crimson(0.98)),
        ];
        for (bu, bv, ink) in blips {
            s.rect([bu - 0.016, bv - 0.018, bu + 0.016, bv + 0.018], 0.0058, ink, target);
        }
    }
}

/// `TabletDisplay` decorator painting the far-right telemetry column and orbital vector bar (`1` field).
pub(super) struct TelemetryColumn<D> {
    origin: D,
}

impl<D> TelemetryColumn<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for TelemetryColumn<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        s.frame([0.83, 0.06, 0.96, 0.89], (0.010, 0.0035), GlowInk::cyan(0.84), target);
        for i in 0..5 {
            let v0 = 0.12 + (i as f32) * 0.15;
            let ink = if i == 4 { GlowInk::ice(0.90) } else { GlowInk::blue(0.90) };
            s.rect([0.855, v0, 0.935, v0 + 0.09], 0.0048, ink, target);
        }
        s.rect([0.27, 0.06, 0.80, 0.14], 0.0042, GlowInk::blue(0.76), target);
        s.rect([0.31, 0.085, 0.62, 0.115], 0.005, GlowInk::cyan(0.94), target);
    }
}
