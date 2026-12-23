use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::cell::GridCell;
use super::super::wedge::WedgeHeading;
use super::overlays::{
    AttitudeGimbal, DriveBurnGauge, HullBusStrip, PropellantBars, RadarScope, ReactorBars,
    SensorPlot, SubsystemMatrix, TelemetryColumn, ThrusterTable,
};
use super::tablet::{HeaderStrip, MountedTablet, ObsidianGlass, TabletDisplay, TabletLayers, TabletSurface};
use super::{ArmorBulkhead, BulkheadFixture, BulkheadFrame};

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.18, 0.20, 0.24);
const LIGHT_ICE: Vec3 = Vec3::new(0.08, 0.62, 1.00);
const LIGHT_ALERT: Vec3 = Vec3::new(0.98, 0.30, 0.10);

/// Wall-mounted center MCRN tactical attitude & live drive telemetry tablet (`3` private fields).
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
        let glass = ObsidianGlass::new();
        let header = HeaderStrip::new();
        let gimbal = AttitudeGimbal::new(self.motion, self.guidance);
        let thrusters = ThrusterTable::new();
        let burn = DriveBurnGauge::new(self.motion.0, self.guidance);
        let layers: [&dyn TabletDisplay; 5] = [&glass, &header, &gimbal, &thrusters, &burn];
        MountedTablet::new(ArmorBulkhead::new(), TabletLayers::new(&layers)).emit(&wall, target);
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

struct PortTabletDisplay;

impl PortTabletDisplay {
    const fn new() -> Self {
        Self
    }
}

impl TabletDisplay for PortTabletDisplay {
    fn paint(&self, surface: &TabletSurface, target: &mut dyn MeshTarget) {
        let glass = ObsidianGlass::new();
        let header = HeaderStrip::new();
        let matrix = SubsystemMatrix::new();
        let sensor = SensorPlot::new();
        let reactor = ReactorBars::new();
        let bus = HullBusStrip::new();
        let layers: [&dyn TabletDisplay; 6] = [&glass, &header, &matrix, &sensor, &reactor, &bus];
        TabletLayers::new(&layers).paint(surface, target);
    }
}

struct StarboardTabletDisplay;

impl StarboardTabletDisplay {
    const fn new() -> Self {
        Self
    }
}

impl TabletDisplay for StarboardTabletDisplay {
    fn paint(&self, surface: &TabletSurface, target: &mut dyn MeshTarget) {
        let glass = ObsidianGlass::new();
        let header = HeaderStrip::new();
        let propellant = PropellantBars::new();
        let radar = RadarScope::new();
        let telemetry = TelemetryColumn::new();
        let layers: [&dyn TabletDisplay; 5] = [&glass, &header, &propellant, &radar, &telemetry];
        TabletLayers::new(&layers).paint(surface, target);
    }
}

/// Wall-mounted port/starboard MCRN tactical telemetry tablet (`1` field).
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
        let starboard = cell.feed_coordinates(|u, v| self.heading.lateral_index(u, v) > 0);
        if starboard {
            MountedTablet::new(ArmorBulkhead::new(), StarboardTabletDisplay::new()).emit(&wall, target);
        } else {
            MountedTablet::new(ArmorBulkhead::new(), PortTabletDisplay::new()).emit(&wall, target);
        }
    }
}
