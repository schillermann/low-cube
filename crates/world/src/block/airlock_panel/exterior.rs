use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::{
    AirlockState, BACKLIT_WHITE, CHARCOAL, COPPER_TRIM, CYCLE_AMBER, EXPANSE_CYAN, GUNMETAL,
    HATCH_EMERALD, JambFixture, JambMount, RAIL_STEEL, SCREEN_NAVY, SLATE_FACE, TITANIUM_FRAME,
};

/// Exterior EVA-rated airlock control panel (`EXT-04 // EVA-RATED` & `ARES-EXT`) with armored
/// titanium housing, side EVA grab rails in copper clamps, segmented LED bar, wide vacuum LCD,
/// twin chunky glowing buttons, and bottom copper manual T-handle (`1` field).
pub(super) struct ExteriorAirlockPanel {
    state: AirlockState,
}

impl ExteriorAirlockPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(state: AirlockState) -> Self {
        Self { state }
    }

    fn emit_armored_housing(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Heavy chamfered outer titanium frame & recessed dark slate core
        mount.emit_slab(-0.094, 0.094, 0.000, 0.016, b + 1.04, b + 1.48, TITANIUM_FRAME, GUNMETAL, frame, target);
        mount.emit_slab(-0.078, 0.078, 0.016, 0.020, b + 1.058, b + 1.462, SLATE_FACE, CHARCOAL, frame, target);

        // Left & right cylindrical EVA grab rails with top/bottom copper clamp brackets
        for sign in [-1.0_f32, 1.0] {
            let (r0, r1) = if sign < 0.0 { (-0.118, -0.106) } else { (0.106, 0.118) };
            let (c0, c1) = if sign < 0.0 { (-0.108, -0.088) } else { (0.088, 0.108) };
            // Vertical EVA grab bar projecting outward
            mount.emit_slab(r0, r1, 0.020, 0.032, b + 1.095, b + 1.425, RAIL_STEEL, GUNMETAL, frame, target);
            // Upper & lower horizontal rail standoffs + copper clamp brackets
            for cy in [b + 1.115, b + 1.385] {
                mount.emit_slab(c0, c1, 0.008, 0.030, cy, cy + 0.026, COPPER_TRIM, COPPER_TRIM, frame, target);
            }
        }
    }

    fn emit_led_bar_and_lcd(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Top 6-segment horizontal LED status bar
        mount.emit_slab(-0.056, 0.056, 0.020, 0.025, b + 1.424, b + 1.448, GUNMETAL, CHARCOAL, frame, target);
        let lit_col = match self.state {
            AirlockState::Sealed => CYCLE_AMBER,
            AirlockState::Cycling => CYCLE_AMBER,
            AirlockState::Open => HATCH_EMERALD,
        };
        for seg in 0..6 {
            let s0 = -0.048 + seg as f32 * 0.0165;
            let s1 = s0 + 0.012;
            let col = if seg < 2 { lit_col } else if seg < 5 { BACKLIT_WHITE } else { CYCLE_AMBER };
            mount.emit_glow(s0, s1, 0.027, b + 1.429, b + 1.443, col, 0.86, frame, target);
        }

        // Upper wide recessed LCD (0.0 kPa VACUUM / READY)
        mount.emit_slab(-0.070, 0.070, 0.020, 0.025, b + 1.340, b + 1.410, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_slab(-0.062, 0.062, 0.025, 0.027, b + 1.348, b + 1.402, SCREEN_NAVY, CHARCOAL, frame, target);
        // Left amber pressure readout + right cyan READY status
        mount.emit_glow(-0.054, -0.006, 0.029, b + 1.368, b + 1.390, CYCLE_AMBER, 0.88, frame, target);
        mount.emit_glow(0.006, 0.054, 0.029, b + 1.364, b + 1.390, self.state.status_tone(), 0.92, frame, target);
        // Subtle lower telemetry bar inside LCD
        mount.emit_glow(-0.054, -0.012, 0.029, b + 1.353, b + 1.362, CYCLE_AMBER, 0.62, frame, target);
    }

    fn emit_eva_buttons(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let glow = self.state.glow_intensity();
        // Left chunky glowing cyan button (OPEN / RAMP)
        mount.emit_slab(-0.068, -0.008, 0.020, 0.030, b + 1.218, b + 1.314, GUNMETAL, CHARCOAL, frame, target);
        let open_col = if self.state == AirlockState::Open { HATCH_EMERALD } else { EXPANSE_CYAN };
        mount.emit_glow(-0.058, -0.018, 0.032, b + 1.230, b + 1.302, open_col, glow, frame, target);

        // Right chunky glowing amber button (CYCLE / REFUEL)
        mount.emit_slab(0.008, 0.068, 0.020, 0.030, b + 1.218, b + 1.314, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_glow(0.018, 0.058, 0.032, b + 1.230, b + 1.302, CYCLE_AMBER, glow, frame, target);
    }

    fn emit_manual_override(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Recessed manual bay with heavy steel/copper T-handle
        mount.emit_slab(-0.068, 0.068, 0.020, 0.024, b + 1.106, b + 1.192, CHARCOAL, GUNMETAL, frame, target);
        // Horizontal mounting axle & end bearings
        mount.emit_slab(-0.056, 0.056, 0.024, 0.032, b + 1.124, b + 1.142, RAIL_STEEL, GUNMETAL, frame, target);
        mount.emit_slab(-0.058, -0.044, 0.024, 0.035, b + 1.120, b + 1.146, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_slab(0.044, 0.058, 0.024, 0.035, b + 1.120, b + 1.146, GUNMETAL, CHARCOAL, frame, target);
        // Copper T-handle stem & heavy copper crossbar
        mount.emit_slab(-0.008, 0.008, 0.028, 0.038, b + 1.132, b + 1.174, COPPER_TRIM, GUNMETAL, frame, target);
        mount.emit_slab(-0.044, 0.044, 0.034, 0.044, b + 1.164, b + 1.184, COPPER_TRIM, COPPER_TRIM, frame, target);

        // Flanking yellow/black MANUAL hazard stripes at bottom
        mount.emit_hazard_strip(-0.066, -0.024, 0.020, b + 1.072, b + 1.094, 5, frame, target);
        mount.emit_hazard_strip(0.024, 0.066, 0.020, b + 1.072, b + 1.094, 5, frame, target);
    }
}

impl JambFixture for ExteriorAirlockPanel {
    fn emit_fixture(
        &self,
        mount: JambMount,
        floor: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        self.emit_armored_housing(mount, floor, frame, target);
        self.emit_led_bar_and_lcd(mount, floor, frame, target);
        self.emit_eva_buttons(mount, floor, frame, target);
        self.emit_manual_override(mount, floor, frame, target);
    }
}
