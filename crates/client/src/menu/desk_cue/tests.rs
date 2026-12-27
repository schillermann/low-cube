use glam::{Mat4, Vec2, Vec3};
use world::{DeskControlCue, MeshTarget, Quad};
use crate::surface::DisplayFrame;
use super::{DeskAimReadout, DeskControlHud};

struct CalloutProbe {
    total: usize,
    lock_quads: usize,
    callout_quads: usize,
    translucent_washes: usize,
    max_opaque_area: f32,
    wash_width: f32,
    wash_height: f32,
    corner_luminance: f32,
    focus: Vec2,
}

impl CalloutProbe {
    const fn around(focus: Vec2) -> Self {
        Self {
            total: 0,
            lock_quads: 0,
            callout_quads: 0,
            translucent_washes: 0,
            max_opaque_area: 0.0,
            wash_width: 0.0,
            wash_height: 0.0,
            corner_luminance: 0.0,
            focus,
        }
    }
}

impl MeshTarget for CalloutProbe {
    fn push_quad(&mut self, quad: Quad) {
        self.total += 1;
        let glow = quad.radiate(|g| g);
        quad.transfer(|v0, v1, v2, v3, _, col| {
            let rel = Vec2::new((v0.x + v2.x) * 0.5, (v0.y + v2.y) * 0.5) - self.focus;
            if rel.x.abs() < 0.07 && rel.y.abs() < 0.07 {
                self.lock_quads += 1;
            }
            if rel.x > 0.075 && rel.y > 0.05 {
                self.callout_quads += 1;
                let orthogonal = (v1.x - v0.x).abs() < 1e-4 || (v1.y - v0.y).abs() < 1e-4;
                if orthogonal && col.x > 0.30 {
                    self.corner_luminance = self.corner_luminance.max(col.x);
                }
            }
            let width = (v2.x - v0.x).abs();
            let height = (v2.y - v0.y).abs();
            let axis_aligned = (v1.y - v0.y).abs() < 1e-4 && (v3.x - v0.x).abs() < 1e-4;
            let area = (v1 - v0).cross(v2 - v0).length() * 0.5 + (v2 - v0).cross(v3 - v0).length() * 0.5;
            if axis_aligned && (-0.40..=-0.01).contains(&glow) && width > 0.02 && height > 0.01 {
                self.translucent_washes += 1;
                self.wash_width = self.wash_width.max(width);
                self.wash_height = self.wash_height.max(height);
            } else if glow >= 0.0 {
                self.max_opaque_area = self.max_opaque_area.max(area);
            }
        });
    }
}

#[test]
fn desk_control_hud_tracks_projected_anchor_and_hides_beyond_release_radius() {
    let mut absent = CalloutProbe::around(Vec2::ZERO);
    DeskControlHud::new(DeskAimReadout::Absent, Mat4::IDENTITY, DisplayFrame::hd()).emit(&mut absent);
    assert_eq!(absent.total, 0);

    let off_center = Vec2::new(-0.18, -0.12);
    for cue in [
        DeskControlCue::HoistStick,
        DeskControlCue::ReachStick,
        DeskControlCue::SlewStick,
        DeskControlCue::MagLockDock,
        DeskControlCue::MagLockUndock,
        DeskControlCue::MagLockNoTarget,
    ] {
        let mut probe = CalloutProbe::around(off_center);
        let readout = DeskAimReadout::Latched { cue, anchor: off_center.extend(0.0), phase: 1.0 };
        DeskControlHud::new(readout, Mat4::IDENTITY, DisplayFrame::hd()).emit(&mut probe);
        assert!(probe.lock_quads >= 16, "Latched {cue:?} must glue lock-on brackets to projected anchor");
        assert!(probe.callout_quads > 40, "Latched {cue:?} must project diagonal callout from anchor");
        assert_eq!(probe.translucent_washes, 1, "Callout text must have a light translucent dark wash for {cue:?}");
        assert!(probe.max_opaque_area < 0.008, "Visor HUD must never emit an opaque box for {cue:?}");
    }

    let mut far = CalloutProbe::around(Vec2::ZERO);
    let out_of_radius = DeskAimReadout::Latched {
        cue: DeskControlCue::HoistStick,
        anchor: Vec3::new(0.65, 0.0, 0.0),
        phase: 1.0,
    };
    DeskControlHud::new(out_of_radius, Mat4::IDENTITY, DisplayFrame::hd()).emit(&mut far);
    assert_eq!(far.total, 0, "Anchor outside visor release radius must hide callout cleanly");
}

#[test]
fn callout_animation_expands_box_and_four_corners_outward_then_fades_in_details_like_nose_cam() {
    let mut early = CalloutProbe::around(Vec2::ZERO);
    let start = DeskAimReadout::Latched { cue: DeskControlCue::HoistStick, anchor: Vec3::ZERO, phase: 0.02 };
    DeskControlHud::new(start, Mat4::IDENTITY, DisplayFrame::hd()).emit(&mut early);

    let mut mid = CalloutProbe::around(Vec2::ZERO);
    let expanded = start.advanced(0.10).advanced(0.10).advanced(0.10);
    DeskControlHud::new(expanded, Mat4::IDENTITY, DisplayFrame::hd()).emit(&mut mid);

    let mut settled = CalloutProbe::around(Vec2::ZERO);
    let full = expanded.advanced(0.10).advanced(0.10).advanced(0.10).advanced(0.10);
    DeskControlHud::new(full, Mat4::IDENTITY, DisplayFrame::hd()).emit(&mut settled);

    assert!(
        mid.wash_width > early.wash_width + 0.12 && mid.wash_height > early.wash_height + 0.05,
        "Translucent dark box must visibly grow in width & height during expansion (early={}x{} vs mid={}x{})",
        early.wash_width,
        early.wash_height,
        mid.wash_width,
        mid.wash_height
    );
    assert!(
        mid.corner_luminance > early.corner_luminance + 0.25,
        "Expanding four corners must smoothly brighten from dim to full luminance ({} -> {})",
        early.corner_luminance,
        mid.corner_luminance
    );
    assert!(settled.total > mid.total && settled.translucent_washes == 1);

    let retracting = DeskAimReadout::Retracting { cue: DeskControlCue::HoistStick, anchor: Vec3::ZERO, phase: 1.0 };
    let halfway = retracting.advanced(0.10);
    assert!(matches!(halfway, DeskAimReadout::Retracting { phase, .. } if phase > 0.4 && phase < 0.8));
    assert_eq!(halfway.advanced(0.10).advanced(0.10), DeskAimReadout::Absent);
}
