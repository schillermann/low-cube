use glam::Vec3;
use crate::block::{GridCell, WedgeHeading};
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::{CabinLightMesh, CabinPanelMesh, WallConsoleMesh};

struct FixtureProbe {
    counts: (usize, usize),
    glow_rb: (f32, f32),
    z_span: (f32, f32),
}

impl FixtureProbe {
    const fn empty() -> Self {
        Self {
            counts: (0, 0),
            glow_rb: (0.0, 0.0),
            z_span: (f32::MAX, f32::MIN),
        }
    }
}

impl MeshTarget for FixtureProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.counts.0 += 1;
        let glow = quad.radiate(|g| g);
        quad.transfer(|v0, v1, v2, v3, _, color| {
            if glow > 0.5 {
                self.counts.1 += 1;
                self.glow_rb.0 = self.glow_rb.0.max(color.x);
                self.glow_rb.1 = self.glow_rb.1.max(color.z);
            }
            for v in [v0, v1, v2, v3] {
                self.z_span.0 = self.z_span.0.min(v.z);
                self.z_span.1 = self.z_span.1.max(v.z);
            }
        });
    }
}

fn flat_frame() -> SurfaceFrame {
    SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0)
}

#[test]
fn wall_console_stays_within_wall_cell_and_emits_glowing_tactical_screen() {
    let mut probe = FixtureProbe::empty();
    WallConsoleMesh::with_guidance(WedgeHeading::North, (0.0, 0.0), true).emit(
        GridCell::new(0, 0),
        0.0,
        &flat_frame(),
        &mut probe,
    );
    assert!(probe.counts.0 >= 50, "WallConsole must emit armor backing, bezel, switches, and screen");
    assert!(probe.counts.1 >= 5, "WallConsole must emit glowing tactical screen and illuminated buttons");
    let (_, vc) = GridCell::new(0, 0).center();
    assert!(
        probe.z_span.0 >= vc - 0.02,
        "WallConsole must stay recessed inside its wall cell without protruding into the aisle"
    );
}

#[test]
fn cabin_light_shifts_from_tactical_ice_to_crimson_alert_under_epstein_burn() {
    let frame = flat_frame();
    let mut calm = FixtureProbe::empty();
    CabinLightMesh::new(WedgeHeading::East, false).emit(GridCell::new(0, 0), 0.0, &frame, &mut calm);

    let mut alert = FixtureProbe::empty();
    CabinLightMesh::new(WedgeHeading::East, true).emit(GridCell::new(0, 0), 0.0, &frame, &mut alert);

    assert!(calm.glow_rb.1 > 0.90, "Calm cabin light must glow cool tactical ice-white/cyan");
    assert!(
        alert.glow_rb.0 > 0.90 && alert.glow_rb.1 < 0.20,
        "Burn cabin light must shift to MCRN red-orange"
    );
}

#[test]
fn cabin_panel_emits_distinct_port_and_starboard_mcrn_blue_tablets_within_wall_cell() {
    let frame = flat_frame();
    let mut port = FixtureProbe::empty();
    CabinPanelMesh::new(WedgeHeading::East).emit(GridCell::new(2, -1), 0.0, &frame, &mut port);

    let mut starboard = FixtureProbe::empty();
    CabinPanelMesh::new(WedgeHeading::East).emit(GridCell::new(2, 1), 0.0, &frame, &mut starboard);

    assert!(port.counts.0 >= 40, "Port SystemsTablet must emit armor backing, tablet chassis, and subsystem telemetry");
    assert!(port.counts.1 >= 15, "Port SystemsTablet must emit glowing blue/cyan data widgets");
    assert!(port.glow_rb.1 > 0.90, "Port SystemsTablet must glow MCRN combat-blue/cyan");

    assert!(starboard.counts.0 >= 50, "Starboard RadarTablet must emit armor backing, tablet chassis, and radar rings");
    assert!(starboard.counts.1 >= 25, "Starboard RadarTablet must emit glowing radar rings and bar gauges");
    assert!(starboard.glow_rb.1 > 0.90, "Starboard RadarTablet must glow MCRN combat-blue/cyan");
    assert_ne!(
        port.counts.1, starboard.counts.1,
        "Port and starboard tablets must display distinct MCRN tactical data layouts"
    );
}

#[test]
fn wall_console_tablet_highlights_crimson_under_epstein_burn() {
    let frame = flat_frame();
    let mut idle = FixtureProbe::empty();
    WallConsoleMesh::with_guidance(WedgeHeading::East, (0.0, 0.0), true).emit(
        GridCell::new(2, 0),
        0.0,
        &frame,
        &mut idle,
    );

    let mut burn = FixtureProbe::empty();
    WallConsoleMesh::with_guidance(WedgeHeading::East, (0.85, 0.25), true).emit(
        GridCell::new(2, 0),
        0.0,
        &frame,
        &mut burn,
    );

    assert!(idle.glow_rb.1 > 0.90, "Idle AttitudeTablet must glow MCRN combat-blue/cyan");
    assert!(idle.glow_rb.0 < 0.70, "Idle AttitudeTablet must not trigger burn crimson");
    assert!(burn.glow_rb.0 > 0.90, "Active Epstein burn must highlight AttitudeTablet gauge in crimson");
}
