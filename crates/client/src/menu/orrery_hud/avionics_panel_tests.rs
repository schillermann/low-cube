use world::{MeshTarget, Quad};
use crate::drive::{CraneDockStatus, EngineIgnition};
use crate::menu::viewfinder::GuidanceReadout;
use super::avionics_panel::{AvionicsPanelOverlay, AvionicsStatus};
use super::overlays::{OpticOverlay, SilentOverlay};

struct PanelProbe {
    quads: usize,
    min_x: f32,
    max_x: f32,
    green_value: bool,
    warn_value: bool,
    dock_value: bool,
}

impl MeshTarget for PanelProbe {
    fn push_quad(&mut self, quad: Quad) {
        quad.transfer(|v0, _, v2, _, _, col| {
            let c = (v0 + v2) * 0.5;
            assert!(c.x > 0.38 && c.y < -0.54, "Avionics panel must stay in bottom-right corner: {c:?}");
            self.quads += 1;
            self.min_x = self.min_x.min(v0.x.min(v2.x));
            self.max_x = self.max_x.max(v0.x.max(v2.x));
            if col.y > 0.90 && col.x < 0.30 {
                self.green_value = true;
            }
            if col.x > 0.90 && col.y < 0.35 {
                self.warn_value = true;
            }
            if col.x > 0.25 && col.x < 0.55 && col.y > 0.70 && col.z > 0.50 {
                self.dock_value = true;
            }
        });
    }
}

fn probe_with(status: AvionicsStatus) -> PanelProbe {
    let mut p = PanelProbe {
        quads: 0,
        min_x: f32::INFINITY,
        max_x: f32::NEG_INFINITY,
        green_value: false,
        warn_value: false,
        dock_value: false,
    };
    AvionicsPanelOverlay::new(SilentOverlay, status, 16.0 / 9.0).emit(&mut p);
    p
}

#[test]
fn avionics_panel_expands_its_four_corners_outward_then_fades_in_details() {
    let absent = probe_with(AvionicsStatus::new(GuidanceReadout::Absent, EngineIgnition::Online, false, 1.0));
    assert_eq!(absent.quads, 0);

    let boot_start = probe_with(AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Booting(0.05), false, 1.0));
    assert_eq!(boot_start.quads, 8, "Initial boot must emit only the 4 expanding corner brackets of the box");

    let boot_mid = probe_with(AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Booting(0.80), false, 1.0));
    assert!(
        (boot_mid.max_x - boot_mid.min_x) > (boot_start.max_x - boot_start.min_x) + 0.12
            && boot_mid.quads > 40,
        "Box corners must expand outward and details must fade in"
    );

    let on = probe_with(AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Online, false, 1.0));
    assert!(on.quads > 40 && on.green_value && !on.warn_value);

    let off = probe_with(AvionicsStatus::new(GuidanceReadout::Manual, EngineIgnition::Online, true, 6.0));
    assert!(off.quads > 40 && off.warn_value);
}

#[test]
fn avionics_panel_shows_boarding_bridge_shortcut_row_in_bottom_right_box() {
    let base = probe_with(AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Online, false, 1.0));
    let in_range = probe_with(
        AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Online, false, 1.0)
            .with_dock(CraneDockStatus::GateInRange(4, 6.2), "K"),
    );
    assert!(
        in_range.quads > base.quads + 10 && in_range.dock_value,
        "Bottom-right box must render emerald docking shortcut row: base={} in_range={} dock_value={}",
        base.quads,
        in_range.quads,
        in_range.dock_value
    );

    let docked = probe_with(
        AvionicsStatus::new(GuidanceReadout::Engaged, EngineIgnition::Online, false, 1.0)
            .with_dock(CraneDockStatus::GateDocked(4), "K"),
    );
    assert!(
        docked.quads > base.quads + 10,
        "Bottom-right box must render undock shortcut row when sealed to a boarding bridge"
    );
}
