use glam::{DVec3, Vec3};
use world::{CelestialAtlas, MeshTarget, Quad};
use crate::drive::{CourseMode, NavigationCourse, OrrerySnapshot};
use crate::menu::widget::ScreenPoint;
use super::hologram::ChartHologram;
use super::viewport::{ChartSelection, ChartViewport};

struct BeaconProbe {
    quads: usize,
    bright_gold: usize,
    amber_gold: usize,
}

impl BeaconProbe {
    const fn empty() -> Self {
        Self { quads: 0, bright_gold: 0, amber_gold: 0 }
    }
}

impl MeshTarget for BeaconProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.quads += 1;
        quad.transfer(|_, _, _, _, _, col| {
            if col.x > 0.95 && col.y > 0.85 && col.z > 0.50 {
                self.bright_gold += 1;
            } else if col.x > 0.95 && col.y < 0.72 && col.z < 0.30 {
                self.amber_gold += 1;
            }
        });
    }
}

#[test]
fn chart_viewport_orbits_in_true_3d_perspective_and_pans_focus() {
    let atlas = CelestialAtlas::new(16.0, Vec3::new(180.0, 40.0, 0.0), 12.0);
    let mut vp = ChartViewport::calibrated(atlas, Vec3::ZERO, ScreenPoint::center());
    let elevated = DVec3::new(120.0, 95.0, -60.0);
    let before = vp.project(elevated, 9.0 / 16.0);

    vp.begin_drag();
    vp.move_cursor(ScreenPoint::new(0.28, 0.16), 9.0 / 16.0);
    vp.end_drag();
    let rotated = vp.project(elevated, 9.0 / 16.0);

    assert!(
        (rotated.0 - before.0).hypot(rotated.1 - before.1) > 0.06,
        "Dragging on the 3D hologram chart must orbit the 3D camera: before={before:?}, rotated={rotated:?}"
    );

    let focus_before = vp.transfer_frame(|f, _| f);
    vp.pan_plane(1.0, 0.5);
    let focus_after = vp.transfer_frame(|f, _| f);
    assert!(
        (focus_after - focus_before).length() > 10.0,
        "Keyboard pan must shift 3D focus across the ecliptic plane"
    );
}

#[test]
fn rocket_beacon_blinks_and_pulses_across_step_ticks() {
    let atlas = CelestialAtlas::new(16.0, Vec3::new(180.0, 30.0, 40.0), 12.0);
    let ship_pos = Vec3::new(0.0, 65.0, 0.0);
    let snap = OrrerySnapshot::new(
        atlas,
        ship_pos,
        (Vec3::Y, Vec3::new(12.0, 8.0, -24.0)),
        NavigationCourse::Uncharted,
    );
    let mut vp = ChartViewport::calibrated(atlas, ship_pos, ScreenPoint::center());

    vp.step(0.114);
    let peak_wave = vp.present_pulse(|_, blink, _, _| blink);
    assert!(peak_wave > 0.95, "Expected bright beacon phase, got {peak_wave}");
    let mut peak_probe = BeaconProbe::empty();
    ChartHologram::new(snap, vp, ChartSelection::Unselected, (CourseMode::Ballistic, 9.0 / 16.0))
        .emit(&mut peak_probe);

    vp.step(0.227);
    let trough_wave = vp.present_pulse(|_, blink, _, _| blink);
    assert!(trough_wave < 0.05, "Expected dim beacon phase, got {trough_wave}");
    let mut trough_probe = BeaconProbe::empty();
    ChartHologram::new(snap, vp, ChartSelection::Unselected, (CourseMode::Ballistic, 9.0 / 16.0))
        .emit(&mut trough_probe);

    assert!(peak_probe.quads > 120, "3D map must emit ecliptic grid, 3D cubes, stems, and beacon");
    assert!(
        peak_probe.bright_gold > trough_probe.bright_gold,
        "Blinking rocket beacon must flash bright gold at wave peak ({}) vs trough ({})",
        peak_probe.bright_gold,
        trough_probe.bright_gold
    );
    assert!(
        trough_probe.amber_gold > peak_probe.amber_gold,
        "Blinking rocket beacon must dim to amber at wave trough ({}) vs peak ({})",
        trough_probe.amber_gold,
        peak_probe.amber_gold
    );
}
