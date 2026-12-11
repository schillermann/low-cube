use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::wedge::WedgeHeading;
use super::CockpitHatchMesh;

#[test]
fn cockpit_hatch_mesh_has_expanse_inner_and_outer_jamb_panels() {
    struct PanelBounds {
        min_x: f32,
        max_x: f32,
        ext_panel_glows: usize,
        int_panel_glows: usize,
    }
    impl MeshTarget for PanelBounds {
        fn push_quad(&mut self, quad: Quad) {
            let glow = quad.radiate(|g| g);
            quad.transfer(|v0, v1, v2, v3, normal, _| {
                let cx = (v0.x + v1.x + v2.x + v3.x) * 0.25;
                for v in [v0, v1, v2, v3] {
                    self.min_x = self.min_x.min(v.x);
                    self.max_x = self.max_x.max(v.x);
                }
                if glow > 0.5 && cx > 0.75 && cx < 1.00 {
                    if normal.z < -0.5 { self.ext_panel_glows += 1; }
                    if normal.z > 0.5 { self.int_panel_glows += 1; }
                }
            });
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    for progress in [0.0_f32, 1.0_f32] {
        let mut sink = PanelBounds { min_x: f32::MAX, max_x: f32::MIN, ext_panel_glows: 0, int_panel_glows: 0 };
        CockpitHatchMesh::with_progress(WedgeHeading::South, progress).emit(cell, 0.0, &frame, &mut sink);
        if progress == 0.0 {
            assert!((sink.min_x - (-0.50)).abs() < 1e-3 && (sink.max_x - 1.00).abs() < 1e-3);
        }
        assert!(sink.ext_panel_glows >= 6, "Exterior jamb panel must emit Expanse telemetry & actuator glows");
        assert!(sink.int_panel_glows >= 6, "Interior jamb panel must emit Expanse telemetry & actuator glows");
    }
}

#[test]
fn airlock_interior_and_exterior_panels_sit_on_recessed_jamb_faces() {
    struct PanelProfile {
        ext_glows: usize,
        int_glows: usize,
        min_z: f32,
        max_z: f32,
    }
    impl MeshTarget for PanelProfile {
        fn push_quad(&mut self, quad: Quad) {
            let glow = quad.radiate(|g| g);
            quad.transfer(|v0, v1, v2, v3, normal, _| {
                let cx = (v0.x + v1.x + v2.x + v3.x) * 0.25;
                if cx > 0.75 && cx < 1.00 {
                    for v in [v0, v1, v2, v3] {
                        self.min_z = self.min_z.min(v.z);
                        self.max_z = self.max_z.max(v.z);
                    }
                    if glow > 0.5 {
                        if normal.z < -0.5 { self.ext_glows += 1; }
                        if normal.z > 0.5 { self.int_glows += 1; }
                    }
                }
            });
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut profile = PanelProfile { ext_glows: 0, int_glows: 0, min_z: f32::MAX, max_z: f32::MIN };
    CockpitHatchMesh::with_progress(WedgeHeading::South, 0.0).emit(GridCell::new(0, 0), 0.0, &frame, &mut profile);
    assert!(profile.ext_glows >= 11, "Exterior EVA panel must emit 6-LED bar, LCD & twin chunky buttons");
    assert!(profile.int_glows >= 12, "Interior panel must emit CRT bars, LEDs, hatch pills & 3 tactile buttons");
    assert!(
        profile.min_z >= -1e-4 && profile.min_z < 0.045,
        "Recessed exterior bay & EVA T-handle must stay within the 0.08 m hull recess, got {}",
        profile.min_z
    );
    assert!(
        profile.max_z > 0.235,
        "Interior guarded override switch must project inward from the recessed cabin face, got {}",
        profile.max_z
    );
}

#[test]
fn expanse_airlock_frame_and_sealed_leaf_sit_recessed_inside_hull_plane() {
    struct DepthProfile {
        hull_min_z: f32,
        leaf_min_z: f32,
        leaf_max_z: f32,
    }
    impl MeshTarget for DepthProfile {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, v1, v2, v3, _, _| {
                let cx = (v0.x + v1.x + v2.x + v3.x) * 0.25;
                let cy = (v0.y + v1.y + v2.y + v3.y) * 0.25;
                for v in [v0, v1, v2, v3] {
                    self.hull_min_z = self.hull_min_z.min(v.z);
                    if cx > 0.0 && cx < 0.5 && cy > 0.5 && cy < 2.0 {
                        self.leaf_min_z = self.leaf_min_z.min(v.z);
                        self.leaf_max_z = self.leaf_max_z.max(v.z);
                    }
                }
            });
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut depth = DepthProfile { hull_min_z: f32::MAX, leaf_min_z: f32::MAX, leaf_max_z: f32::MIN };
    CockpitHatchMesh::with_progress(WedgeHeading::South, 0.0).emit(GridCell::new(0, 0), 0.0, &frame, &mut depth);
    assert!(
        depth.hull_min_z >= -1e-4 && depth.hull_min_z <= 1e-4,
        "RecessedBay collar must sit flush with outer hull plane at z = 0.0, got {}",
        depth.hull_min_z
    );
    assert!(
        depth.leaf_min_z > 0.085 && depth.leaf_max_z < 0.18,
        "Sealed Expanse plug door leaf must sit inset inside recessed frame [0.08, 0.20], got [{}, {}]",
        depth.leaf_min_z,
        depth.leaf_max_z
    );
}

#[test]
fn retracted_plug_door_clears_recessed_bulkhead_back_before_sliding() {
    struct LeafDepth {
        min_z: f32,
        max_z: f32,
    }
    impl MeshTarget for LeafDepth {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, v1, v2, v3, _, _| {
                let cx = (v0.x + v1.x + v2.x + v3.x) * 0.25;
                let cy = (v0.y + v1.y + v2.y + v3.y) * 0.25;
                if cx > 0.0 && cx < 0.5 && cy > 0.5 && cy < 2.0 {
                    for v in [v0, v1, v2, v3] {
                        self.min_z = self.min_z.min(v.z);
                        self.max_z = self.max_z.max(v.z);
                    }
                }
            });
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let mut leaf = LeafDepth { min_z: f32::MAX, max_z: f32::MIN };
    CockpitHatchMesh::with_progress(WedgeHeading::South, 0.35).emit(GridCell::new(0, 0), 0.0, &frame, &mut leaf);
    assert!(
        leaf.min_z > 0.22 && leaf.max_z < 0.35,
        "Retracted plug leaf must clear recessed frame back (0.20) inside cell (0.50), got [{}, {}]",
        leaf.min_z,
        leaf.max_z
    );
}
