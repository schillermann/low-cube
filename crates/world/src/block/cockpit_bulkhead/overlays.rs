use crate::MeshTarget;
use super::tablet::{
    TabletDisplay, TabletSurface, ALERT_CRIMSON, BURN_AMBER, COMBAT_BLUE, DEEP_NAVY, ICE_WHITE,
    TAC_CYAN,
};

/// `TabletDisplay` decorator for the port MCRN tablet: subsystem matrix, star-sensor plot, and reactor bars (`1` field).
pub(super) struct SystemsOverlay<D> {
    origin: D,
}

impl<D> SystemsOverlay<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for SystemsOverlay<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);

        // Upper-left 2x2 tactical subsystem bays (3 cyan/blue + 1 crimson armed bay, echoing MCRN left console)
        s.frame([0.04, 0.50, 0.46, 0.89], 0.010, 0.0035, TAC_CYAN, 0.86, target);
        let bays = [
            ([0.07, 0.71, 0.23, 0.85], ALERT_CRIMSON),
            ([0.27, 0.71, 0.43, 0.85], COMBAT_BLUE),
            ([0.07, 0.53, 0.23, 0.67], TAC_CYAN),
            ([0.27, 0.53, 0.43, 0.67], COMBAT_BLUE),
        ];
        for (bounds, col) in bays {
            s.rect(bounds, 0.0045, col, 0.90, target);
        }

        // Upper-right star-sensor plot box with crisp contact dots & cyan target reticle
        s.rect([0.50, 0.50, 0.96, 0.89], 0.003, DEEP_NAVY, 0.55, target);
        s.frame([0.50, 0.50, 0.96, 0.89], 0.010, 0.004, TAC_CYAN, 0.88, target);
        s.frame([0.69, 0.66, 0.77, 0.74], 0.009, 0.005, ICE_WHITE, 0.98, target);
        for (du, dv) in [(0.58, 0.60), (0.64, 0.78), (0.73, 0.70), (0.84, 0.81), (0.87, 0.58)] {
            s.rect([du - 0.012, dv - 0.014, du + 0.012, dv + 0.014], 0.0055, ICE_WHITE, 0.98, target);
        }

        // Lower-left horizontal reactor & capacitor telemetry bars
        s.frame([0.04, 0.06, 0.52, 0.45], 0.010, 0.0035, COMBAT_BLUE, 0.82, target);
        for (idx, fill) in [(0, 0.44), (1, 0.36), (2, 0.41), (3, 0.28)] {
            let v0 = 0.10 + (idx as f32) * 0.085;
            let col = if idx == 2 { TAC_CYAN } else { COMBAT_BLUE };
            s.rect([0.07, v0, 0.07 + fill, v0 + 0.045], 0.0048, col, 0.92, target);
        }

        // Lower-right compact hull profile schematic & segmented bus status strip
        s.frame([0.56, 0.06, 0.96, 0.45], 0.010, 0.0035, TAC_CYAN, 0.84, target);
        s.rect([0.62, 0.28, 0.90, 0.36], 0.0048, COMBAT_BLUE, 0.88, target);
        s.rect([0.84, 0.30, 0.93, 0.34], 0.0052, ICE_WHITE, 0.96, target);
        for i in 0..5 {
            let u0 = 0.59 + (i as f32) * 0.070;
            let col = if i < 4 { TAC_CYAN } else { ICE_WHITE };
            s.rect([u0, 0.11, u0 + 0.052, 0.21], 0.0048, col, 0.90, target);
        }
    }
}

/// `TabletDisplay` decorator for the center MCRN tablet: vertical hull silhouette, attitude ring & live burn (`3` fields).
pub(super) struct AttitudeOverlay<D> {
    origin: D,
    motion: (f32, f32),
    guidance: bool,
}

impl<D> AttitudeOverlay<D> {
    pub(super) const fn new(origin: D, motion: (f32, f32), guidance: bool) -> Self {
        Self { origin, motion, guidance }
    }
}

impl<D: TabletDisplay> TabletDisplay for AttitudeOverlay<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);
        let (thrust, stick) = (self.motion.0.clamp(-1.0, 1.0), self.motion.1.clamp(-1.0, 1.0));
        let accent = if thrust > 0.12 { ALERT_CRIMSON } else if !self.guidance { BURN_AMBER } else { TAC_CYAN };

        // Guidance lock indicator on header bar
        s.rect([0.42, 0.938, 0.58, 0.954], 0.005, accent, 0.98, target);

        // Upper central attitude reticle: horizontal gimbal ellipse, crosshairs & vertical Dart silhouette
        s.rect([0.06, 0.42, 0.94, 0.89], 0.003, DEEP_NAVY, 0.50, target);
        s.frame([0.06, 0.42, 0.94, 0.89], 0.010, 0.004, COMBAT_BLUE, 0.86, target);
        s.ring((0.50, 0.64), (0.34, 0.10), 0.014, 0.0045, TAC_CYAN, 0.92, target);
        s.rect([0.494, 0.44, 0.506, 0.87], 0.0042, COMBAT_BLUE, 0.78, target);
        s.rect([0.10, 0.634, 0.90, 0.646], 0.0042, COMBAT_BLUE, 0.78, target);

        // Vertical MCRN Dart silhouette centered inside attitude ring
        s.rect([0.455, 0.49, 0.545, 0.76], 0.005, COMBAT_BLUE, 0.94, target);
        s.rect([0.475, 0.76, 0.525, 0.84], 0.0052, ICE_WHITE, 0.98, target);
        s.rect([0.42, 0.52, 0.58, 0.57], 0.005, TAC_CYAN, 0.92, target);

        // Live steering attitude pip moving along gimbal axis
        let pip_u = (0.50 + stick * 0.24).clamp(0.18, 0.82);
        s.rect([pip_u - 0.032, 0.618, pip_u + 0.032, 0.662], 0.006, ICE_WHITE, 1.00, target);

        // Lower-left tabular thruster readout rows
        s.frame([0.06, 0.06, 0.56, 0.38], 0.010, 0.0035, TAC_CYAN, 0.84, target);
        for row in 0..4 {
            let v0 = 0.095 + (row as f32) * 0.068;
            let bar_w = 0.20 + ((row % 3) as f32) * 0.07;
            s.rect([0.09, v0, 0.09 + bar_w, v0 + 0.032], 0.0048, TAC_CYAN, 0.88, target);
            s.rect([0.44, v0, 0.53, v0 + 0.032], 0.0048, COMBAT_BLUE, 0.85, target);
        }

        // Lower-right live Epstein drive burn gauge & core status
        s.frame([0.60, 0.06, 0.94, 0.38], 0.010, 0.0035, TAC_CYAN, 0.84, target);
        let burn_h = 0.06 + thrust.max(0.0) * 0.20;
        s.rect([0.64, 0.09, 0.76, 0.09 + burn_h], 0.0052, accent, 0.98, target);
        s.rect([0.80, 0.09, 0.90, 0.34], 0.0048, COMBAT_BLUE, 0.86, target);
    }
}

/// `TabletDisplay` decorator for the starboard MCRN tablet: circular radar graticule & orbital bar gauges (`1` field).
pub(super) struct RadarOverlay<D> {
    origin: D,
}

impl<D> RadarOverlay<D> {
    pub(super) const fn new(origin: D) -> Self {
        Self { origin }
    }
}

impl<D: TabletDisplay> TabletDisplay for RadarOverlay<D> {
    fn paint(&self, s: &TabletSurface, target: &mut dyn MeshTarget) {
        self.origin.paint(s, target);

        // Left vertical Delta-V & RCS propellant bar gauges
        s.frame([0.04, 0.06, 0.24, 0.89], 0.010, 0.0035, COMBAT_BLUE, 0.84, target);
        s.rect([0.07, 0.10, 0.125, 0.72], 0.0048, TAC_CYAN, 0.92, target);
        s.rect([0.155, 0.10, 0.21, 0.56], 0.0048, COMBAT_BLUE, 0.90, target);
        s.rect([0.07, 0.78, 0.21, 0.85], 0.005, ICE_WHITE, 0.96, target);

        // Central circular tactical radar graticule with concentric rings & contacts
        s.rect([0.27, 0.18, 0.80, 0.89], 0.003, DEEP_NAVY, 0.55, target);
        s.frame([0.27, 0.18, 0.80, 0.89], 0.010, 0.004, TAC_CYAN, 0.88, target);
        s.ring((0.535, 0.535), (0.22, 0.27), 0.013, 0.0045, COMBAT_BLUE, 0.88, target);
        s.ring((0.535, 0.535), (0.11, 0.135), 0.012, 0.0048, TAC_CYAN, 0.92, target);
        s.rect([0.529, 0.22, 0.541, 0.85], 0.0044, COMBAT_BLUE, 0.76, target);
        s.rect([0.30, 0.529, 0.77, 0.541], 0.0044, COMBAT_BLUE, 0.76, target);
        s.rect([0.515, 0.512, 0.555, 0.558], 0.0056, ICE_WHITE, 0.98, target);
        for (bu, bv, col) in [(0.42, 0.67, ICE_WHITE), (0.65, 0.63, TAC_CYAN), (0.61, 0.36, ALERT_CRIMSON)] {
            s.rect([bu - 0.016, bv - 0.018, bu + 0.016, bv + 0.018], 0.0058, col, 0.98, target);
        }

        // Far-right vertical telemetry column & bottom orbital vector strip
        s.frame([0.83, 0.06, 0.96, 0.89], 0.010, 0.0035, TAC_CYAN, 0.84, target);
        for i in 0..5 {
            let v0 = 0.12 + (i as f32) * 0.15;
            let col = if i == 4 { ICE_WHITE } else { COMBAT_BLUE };
            s.rect([0.855, v0, 0.935, v0 + 0.09], 0.0048, col, 0.90, target);
        }
        s.rect([0.27, 0.06, 0.80, 0.14], 0.0042, COMBAT_BLUE, 0.76, target);
        s.rect([0.31, 0.085, 0.62, 0.115], 0.005, TAC_CYAN, 0.94, target);
    }
}
