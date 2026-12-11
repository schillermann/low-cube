use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::{
    AirlockState, BACKLIT_WHITE, CHARCOAL, COPPER_TRIM, CRT_GLASS, CYCLE_AMBER, GUNMETAL,
    HATCH_EMERALD, JambFixture, JambMount, MINT_PHOSPHOR, OVERRIDE_RED, RAIL_STEEL, SLATE_FACE,
    TITANIUM_FRAME,
};

/// Interior cabin airlock control panel (`AL-01 // INT-SYS`) with copper-trimmed titanium bezel,
/// CRT dual-bar pressure monitor, hatch status pills, tactile buttons, and guarded override (`1` field).
pub(super) struct InteriorAirlockPanel {
    state: AirlockState,
}

impl InteriorAirlockPanel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(state: AirlockState) -> Self {
        Self { state }
    }

    fn emit_bezel(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Outer brushed titanium housing & recessed slate faceplate
        mount.emit_slab(-0.102, 0.102, 0.000, 0.012, b + 1.02, b + 1.50, TITANIUM_FRAME, GUNMETAL, frame, target);
        mount.emit_slab(-0.088, 0.088, 0.012, 0.016, b + 1.036, b + 1.484, SLATE_FACE, CHARCOAL, frame, target);

        // Stepped copper/bronze vertical trim rails on left & right flanks
        for sign in [-1.0_f32, 1.0] {
            let (l0, l1) = if sign < 0.0 { (-0.098, -0.088) } else { (0.088, 0.098) };
            mount.emit_slab(l0, l1, 0.012, 0.019, b + 1.09, b + 1.43, COPPER_TRIM, COPPER_TRIM, frame, target);
            // Corner hex bolts
            let (b0, b1) = if sign < 0.0 { (-0.097, -0.087) } else { (0.087, 0.097) };
            mount.emit_slab(b0, b1, 0.012, 0.017, b + 1.472, b + 1.486, RAIL_STEEL, GUNMETAL, frame, target);
            mount.emit_slab(b0, b1, 0.012, 0.017, b + 1.034, b + 1.048, RAIL_STEEL, GUNMETAL, frame, target);
        }
    }

    fn emit_crt_monitor(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Recessed CRT surround & dark-teal phosphor glass
        mount.emit_slab(-0.076, 0.076, 0.016, 0.021, b + 1.325, b + 1.468, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_slab(-0.068, 0.056, 0.021, 0.023, b + 1.335, b + 1.458, CRT_GLASS, CHARCOAL, frame, target);

        // Dual vertical pressure bar graphs (CABIN left, CHAMBER right)
        let chamber_top = b + 1.345 + 0.092 * self.state.chamber_bar_fill();
        let chamber_col = if self.state == AirlockState::Cycling { CYCLE_AMBER } else { MINT_PHOSPHOR };
        mount.emit_glow(-0.058, -0.044, 0.025, b + 1.345, b + 1.432, MINT_PHOSPHOR, 0.88, frame, target);
        mount.emit_glow(-0.036, -0.022, 0.025, b + 1.345, chamber_top, chamber_col, 0.88, frame, target);

        // Right-side mint phosphor telemetry lines (101.3 kPa / O2 OK / SEALED)
        mount.emit_glow(-0.010, 0.048, 0.025, b + 1.424, b + 1.440, MINT_PHOSPHOR, 0.84, frame, target);
        mount.emit_glow(-0.010, 0.036, 0.025, b + 1.392, b + 1.406, MINT_PHOSPHOR, 0.78, frame, target);
        mount.emit_glow(-0.010, 0.044, 0.025, b + 1.356, b + 1.372, self.state.status_tone(), 0.90, frame, target);

        // Vertical pair of monitor status LEDs on the right bezel (green + amber)
        mount.emit_glow(0.061, 0.070, 0.023, b + 1.425, b + 1.438, HATCH_EMERALD, 0.92, frame, target);
        mount.emit_glow(0.061, 0.070, 0.023, b + 1.372, b + 1.385, self.state.outer_hatch_tone(), 0.92, frame, target);
    }

    fn emit_hatch_indicators(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let glow = self.state.glow_intensity();
        // Upper pill: INNER HATCH (emerald green)
        mount.emit_slab(-0.072, -0.008, 0.016, 0.023, b + 1.268, b + 1.304, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_glow(-0.066, -0.014, 0.025, b + 1.274, b + 1.298, HATCH_EMERALD, glow, frame, target);
        mount.emit_slab(0.002, 0.070, 0.016, 0.019, b + 1.280, b + 1.292, RAIL_STEEL, GUNMETAL, frame, target);

        // Lower pill: OUTER HATCH (amber / state-driven)
        mount.emit_slab(-0.072, -0.008, 0.016, 0.023, b + 1.224, b + 1.260, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_glow(-0.066, -0.014, 0.025, b + 1.230, b + 1.254, self.state.outer_hatch_tone(), glow, frame, target);
        mount.emit_slab(0.002, 0.070, 0.016, 0.019, b + 1.236, b + 1.248, RAIL_STEEL, GUNMETAL, frame, target);
    }

    fn emit_tactile_buttons(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // 3 square backlit push buttons: PRESSURIZE / DEPRESSURIZE / CYCLE
        for center in [-0.052_f32, 0.0, 0.052] {
            mount.emit_slab(center - 0.018, center + 0.018, 0.016, 0.023, b + 1.150, b + 1.196, GUNMETAL, CHARCOAL, frame, target);
            mount.emit_glow(center - 0.013, center + 0.013, 0.025, b + 1.156, b + 1.190, BACKLIT_WHITE, 0.80, frame, target);
        }
    }

    fn emit_override_bay(&self, mount: JambMount, b: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        // Left: Red guarded flip switch (OVERRIDE)
        mount.emit_slab(-0.070, -0.036, 0.016, 0.026, b + 1.052, b + 1.124, GUNMETAL, CHARCOAL, frame, target);
        mount.emit_slab(-0.064, -0.042, 0.026, 0.038, b + 1.060, b + 1.116, OVERRIDE_RED, OVERRIDE_RED, frame, target);

        // Center: Hazard stripes under OVERRIDE label
        mount.emit_hazard_strip(-0.028, 0.024, 0.016, b + 1.066, b + 1.084, 6, frame, target);

        // Right: Copper-collared rotary toggle lever
        mount.emit_slab(0.036, 0.068, 0.016, 0.024, b + 1.064, b + 1.104, COPPER_TRIM, GUNMETAL, frame, target);
        mount.emit_slab(0.048, 0.076, 0.024, 0.034, b + 1.082, b + 1.106, RAIL_STEEL, GUNMETAL, frame, target);
    }
}

impl JambFixture for InteriorAirlockPanel {
    fn emit_fixture(
        &self,
        mount: JambMount,
        floor: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        self.emit_bezel(mount, floor, frame, target);
        self.emit_crt_monitor(mount, floor, frame, target);
        self.emit_hatch_indicators(mount, floor, frame, target);
        self.emit_tactile_buttons(mount, floor, frame, target);
        self.emit_override_bay(mount, floor, frame, target);
    }
}
