use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::cell::GridCell;
use super::super::wedge::WedgeHeading;
use super::{ArmorBulkhead, BulkheadFixture, BulkheadFrame};

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.18, 0.20, 0.24);
const TITANIUM: Vec3 = Vec3::new(0.36, 0.39, 0.44);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);
const COPPER: Vec3 = Vec3::new(0.68, 0.44, 0.24);
const SCREEN_CYAN: Vec3 = Vec3::new(0.16, 0.88, 0.80);
const SCREEN_AMBER: Vec3 = Vec3::new(0.95, 0.48, 0.14);
const HORIZON_GOLD: Vec3 = Vec3::new(0.98, 0.84, 0.28);
const ATMOS_GREEN: Vec3 = Vec3::new(0.22, 0.94, 0.56);
const LIGHT_ICE: Vec3 = Vec3::new(0.08, 0.62, 1.00);
const LIGHT_ALERT: Vec3 = Vec3::new(0.98, 0.30, 0.10);

struct WallDisplayBezel<P> {
    origin: P,
    motion: (f32, f32),
    guidance: bool,
}

impl<P> WallDisplayBezel<P> {
    const fn new(origin: P, motion: (f32, f32), guidance: bool) -> Self {
        Self { origin, motion, guidance }
    }
}

impl<P: BulkheadFixture> BulkheadFixture for WallDisplayBezel<P> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        // Recessed armored MCRN console housing staying strictly inside the wall cell (y >= -0.02)
        wall.emit_prism([-0.22, 0.04, 0.04], [0.22, 0.125, 0.47], GUNMETAL, target);
        wall.emit_prism([-0.23, 0.02, 0.05], [-0.20, 0.125, 0.46], MCRN_ORANGE, target);
        wall.emit_prism([0.20, 0.02, 0.05], [0.23, 0.125, 0.46], MCRN_ORANGE, target);
        wall.emit_prism([-0.21, 0.01, 0.21], [0.21, 0.125, 0.24], CHARCOAL, target);

        // Tactical upper orbital glass screen
        let (thrust, stick) = (self.motion.0.clamp(-1.0, 1.0), self.motion.1.clamp(-1.0, 1.0));
        let screen_col = if thrust > 0.12 || !self.guidance { SCREEN_AMBER } else { SCREEN_CYAN };
        wall.emit_inward_glow(-0.175, 0.175, 0.04, 0.255, 0.435, screen_col, 0.88, target);

        // Live orbital horizon bar & delta-V burn gauge on screen
        let needle = (stick * 0.055).clamp(-0.07, 0.07);
        wall.emit_inward_glow(needle - 0.045, needle + 0.045, 0.036, 0.338, 0.352, HORIZON_GOLD, 0.98, target);
        let burn_top = 0.275 + thrust.max(0.0) * 0.14;
        wall.emit_inward_glow(0.125, 0.155, 0.036, 0.270, burn_top, LIGHT_ALERT, 0.96, target);

        // Lower illuminated tactical buttons (ATMOS / BURN / RCS) & guarded copper ignition lever
        wall.emit_inward_glow(-0.17, -0.06, 0.04, 0.145, 0.195, ATMOS_GREEN, 0.82, target);
        wall.emit_inward_glow(-0.04, 0.06, 0.04, 0.145, 0.195, SCREEN_AMBER, 0.82, target);
        wall.emit_inward_glow(0.08, 0.17, 0.04, 0.145, 0.195, SCREEN_CYAN, 0.82, target);

        // Compact lower thrust slider & guarded ignition switch
        wall.emit_prism([-0.16, 0.015, 0.065], [-0.04, 0.04, 0.125], CHARCOAL, target);
        let slider_z = 0.075 + thrust.max(0.0) * 0.035;
        wall.emit_prism([-0.145, 0.00, slider_z], [-0.055, 0.025, slider_z + 0.016], COPPER, target);
        wall.emit_prism([0.05, 0.015, 0.065], [0.16, 0.04, 0.125], CHARCOAL, target);
        wall.emit_prism([0.085, -0.01, 0.078], [0.125, 0.025, 0.114], MCRN_ORANGE, target);
    }
}

/// Recessed wall-mounted MCRN tactical flight console (`3` private fields).
pub struct WallConsoleMesh {
    heading: WedgeHeading,
    motion: (f32, f32),
    guidance: bool,
}

impl WallConsoleMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_guidance(heading: WedgeHeading, motion: (f32, f32), guidance: bool) -> Self {
        Self { heading, motion, guidance }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let wall = BulkheadFrame::mounted(cell, floor_elev, self.heading, frame);
        WallDisplayBezel::new(ArmorBulkhead::new(), self.motion, self.guidance).emit(&wall, target);
    }
}

struct LightStripFixture<P> {
    origin: P,
    burn_alert: bool,
}

impl<P> LightStripFixture<P> {
    const fn new(origin: P, burn_alert: bool) -> Self {
        Self { origin, burn_alert }
    }
}

impl<P: BulkheadFixture> BulkheadFixture for LightStripFixture<P> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        // Twin recessed MCRN combat-blue horizontal LED slats flush against the dark bulkhead
        let (col, glow) = if self.burn_alert { (LIGHT_ALERT, 1.00) } else { (LIGHT_ICE, 0.98) };
        for (z0, z1) in [(0.07, 0.21), (0.29, 0.43)] {
            wall.emit_prism([-0.23, 0.065, z0], [0.23, 0.125, z1], GUNMETAL, target);
            wall.emit_prism([-0.24, 0.058, z0 + 0.01], [-0.205, 0.125, z1 - 0.01], CHARCOAL, target);
            wall.emit_prism([0.205, 0.058, z0 + 0.01], [0.24, 0.125, z1 - 0.01], CHARCOAL, target);
            wall.emit_inward_glow(-0.195, 0.195, 0.065, z0 + 0.025, z1 - 0.025, col, glow, target);
        }
    }
}

/// Recessed MCRN cockpit LED status light strip shifting to red-orange under Epstein burn (`2` fields).
pub struct CabinLightMesh {
    heading: WedgeHeading,
    burn_alert: bool,
}

impl CabinLightMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading, burn_alert: bool) -> Self {
        Self { heading, burn_alert }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let wall = BulkheadFrame::mounted(cell, floor_elev, self.heading, frame);
        LightStripFixture::new(ArmorBulkhead::new(), self.burn_alert).emit(&wall, target);
    }
}

struct DiagnosticsBulkhead<P> {
    origin: P,
}

impl<P> DiagnosticsBulkhead<P> {
    const fn new(origin: P) -> Self {
        Self { origin }
    }
}

impl<P: BulkheadFixture> BulkheadFixture for DiagnosticsBulkhead<P> {
    fn emit(&self, wall: &BulkheadFrame, target: &mut dyn MeshTarget) {
        self.origin.emit(wall, target);
        // Recessed MCRN life-support & reactor diagnostics bay
        wall.emit_prism([-0.21, 0.075, 0.14], [0.21, 0.125, 0.45], GUNMETAL, target);
        wall.emit_prism([-0.19, 0.065, 0.37], [0.19, 0.125, 0.43], CHARCOAL, target);

        // Segmented atmospheric & Epstein core status LEDs
        wall.emit_inward_glow(-0.16, -0.09, 0.065, 0.388, 0.415, ATMOS_GREEN, 0.88, target);
        wall.emit_inward_glow(-0.07, 0.00, 0.065, 0.388, 0.415, ATMOS_GREEN, 0.88, target);
        wall.emit_inward_glow(0.02, 0.09, 0.065, 0.388, 0.415, SCREEN_AMBER, 0.88, target);
        wall.emit_inward_glow(0.11, 0.16, 0.065, 0.388, 0.415, SCREEN_CYAN, 0.88, target);

        // Recessed CO2 / pressure telemetry screen & manual copper breaker
        wall.emit_inward_glow(-0.16, 0.04, 0.075, 0.22, 0.34, SCREEN_CYAN, 0.78, target);
        wall.emit_prism([0.07, 0.055, 0.21], [0.17, 0.075, 0.34], CHARCOAL, target);
        wall.emit_prism([0.10, 0.03, 0.25], [0.14, 0.06, 0.30], COPPER, target);

        // Sculpted MCRN zero-G horizontal grab rail along lower bulkhead edge
        for sign in [-1.0_f32, 1.0_f32] {
            let (x0, x1) = if sign < 0.0 { (-0.19, -0.15) } else { (0.15, 0.19) };
            wall.emit_prism([x0, 0.015, 0.065], [x1, 0.125, 0.105], TITANIUM, target);
        }
        wall.emit_prism([-0.19, 0.005, 0.070], [0.19, 0.032, 0.100], MCRN_ORANGE, target);
    }
}

/// Recessed MCRN life-support & diagnostics bulkhead panel with integrated zero-G grab rail (`1` field).
pub struct CabinPanelMesh {
    heading: WedgeHeading,
}

impl CabinPanelMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heading: WedgeHeading) -> Self {
        Self { heading }
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let wall = BulkheadFrame::mounted(cell, floor_elev, self.heading, frame);
        DiagnosticsBulkhead::new(ArmorBulkhead::new()).emit(&wall, target);
    }
}
