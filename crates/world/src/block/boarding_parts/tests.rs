use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::mold::{BlockMold, MoldArchetype};
use super::super::timber_grain::BlockMedium;
use super::super::wedge::WedgeHeading;
use super::{CockpitHatchMesh, HatchForm, HatchPose};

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
        CockpitHatchMesh::with_form(WedgeHeading::South, HatchForm::LateralPocket, progress).emit(cell, 0.0, &frame, &mut sink);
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
    CockpitHatchMesh::with_form(WedgeHeading::South, HatchForm::LateralPocket, 0.0).emit(GridCell::new(0, 0), 0.0, &frame, &mut profile);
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
    CockpitHatchMesh::with_form(WedgeHeading::South, HatchForm::LateralPocket, 0.0).emit(GridCell::new(0, 0), 0.0, &frame, &mut depth);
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
    CockpitHatchMesh::with_form(WedgeHeading::South, HatchForm::LateralPocket, 0.35).emit(GridCell::new(0, 0), 0.0, &frame, &mut leaf);
    assert!(
        leaf.min_z > 0.22 && leaf.max_z < 0.35,
        "Retracted plug leaf must clear recessed frame back (0.20) inside cell (0.50), got [{}, {}]",
        leaf.min_z,
        leaf.max_z
    );
}

#[test]
fn floor_pocket_hatch_retracts_inward_and_sinks_into_floor_without_hull_protrusion() {
    struct Bounds {
        min_x: f32,
        max_x: f32,
        min_y: f32,
        max_y: f32,
        min_z: f32,
        max_z: f32,
        leaf_max_y: f32,
    }
    impl MeshTarget for Bounds {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, v1, v2, v3, _, _| {
                let cx = (v0.x + v1.x + v2.x + v3.x) * 0.25;
                let cy = (v0.y + v1.y + v2.y + v3.y) * 0.25;
                for v in [v0, v1, v2, v3] {
                    self.min_x = self.min_x.min(v.x);
                    self.max_x = self.max_x.max(v.x);
                    self.min_y = self.min_y.min(v.y);
                    self.max_y = self.max_y.max(v.y);
                    self.min_z = self.min_z.min(v.z);
                    self.max_z = self.max_z.max(v.z);
                    if cx > 0.0 && cx < 0.5 && cy > 0.09 && cy < 2.36 {
                        self.leaf_max_y = self.leaf_max_y.max(v.y);
                    }
                }
            });
        }
    }

    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let cell = GridCell::new(0, 0);
    let mut mid_leaf_y = 0.0_f32;
    let mut open_leaf_y = 0.0_f32;
    for progress in [0.0_f32, 0.35, 0.65, 1.0] {
        let mut bounds = Bounds {
            min_x: f32::MAX, max_x: f32::MIN, min_y: f32::MAX, max_y: f32::MIN,
            min_z: f32::MAX, max_z: f32::MIN, leaf_max_y: 0.0,
        };
        CockpitHatchMesh::with_form(WedgeHeading::South, HatchForm::FloorPocket, progress)
            .emit(cell, 0.0, &frame, &mut bounds);
        assert!(
            bounds.min_x >= -0.505 && bounds.max_x <= 1.005,
            "FloorPocket hatch at progress {progress} must never protrude laterally beyond [-0.50, 1.00], got [{}, {}]",
            bounds.min_x, bounds.max_x
        );
        assert!(
            bounds.min_z >= -1e-4 && bounds.max_z < 0.36,
            "FloorPocket hatch at progress {progress} must stay within [0.0, 0.36] depth, got [{}, {}]",
            bounds.min_z, bounds.max_z
        );
        assert!(
            bounds.min_y >= -1e-4 && bounds.max_y <= 2.96,
            "FloorPocket hatch at progress {progress} must stay within [0.0, 2.95] height (door + 1-block docking header), got [{}, {}]",
            bounds.min_y, bounds.max_y
        );
        if (progress - 0.65).abs() < 1e-3 { mid_leaf_y = bounds.leaf_max_y; }
        if (progress - 1.0).abs() < 1e-3 { open_leaf_y = bounds.leaf_max_y; }
    }
    assert!(mid_leaf_y > 0.5 && mid_leaf_y < 1.9, "Mid-drop leaf must sink partway into floor, got {mid_leaf_y}");
    assert!(open_leaf_y < 0.10, "Fully open FloorPocket leaf must be sunk flush into floor, got {open_leaf_y}");
}

#[test]
fn hatch_form_cycles_like_block_forms_and_preserves_variant_through_actuation() {
    let lateral = BlockMold::cube().in_medium(BlockMedium::CockpitHatch);
    assert_eq!(HatchPose::from_code(lateral.chronicle_bytes()[0]).form(), HatchForm::LateralPocket);
    let floor = lateral.next_form();
    assert_eq!(HatchPose::from_code(floor.chronicle_bytes()[0]).form(), HatchForm::FloorPocket);
    assert_eq!(floor.next_form(), lateral);
    assert_eq!(lateral.prev_form(), floor);

    let mut pose = HatchPose::sealed(HatchForm::FloorPocket);
    assert!(!pose.passable());
    for stage in 0..=8 {
        pose = HatchPose::from_code(pose.at_stage(stage).archetype().code());
        assert_eq!(pose.form(), HatchForm::FloorPocket);
        assert_eq!(pose.passable(), stage >= 5);
    }
    let closed = HatchPose::from_code(pose.toggled().archetype().code());
    assert_eq!(closed.form(), HatchForm::FloorPocket);
    assert!(!closed.passable());
    assert_eq!(closed.archetype(), MoldArchetype::GentleUpperWedge);
}

#[test]
fn cockpit_hatch_header_emits_centered_one_block_docking_collar_above_door() {
    struct LintelProbe {
        header_quads: usize,
        header_glows: usize,
        x_span: (f32, f32),
        y_span: (f32, f32),
    }
    impl MeshTarget for LintelProbe {
        fn push_quad(&mut self, quad: Quad) {
            let glow = quad.radiate(|g| g);
            quad.transfer(|v0, v1, v2, v3, normal, _| {
                if (v0.y + v1.y + v2.y + v3.y) * 0.25 > 2.50 && normal.z < -0.5 {
                    self.header_quads += 1;
                    if glow > 0.8 {
                        self.header_glows += 1;
                        for v in [v0, v1, v2, v3] {
                            self.x_span = (self.x_span.0.min(v.x), self.x_span.1.max(v.x));
                            self.y_span = (self.y_span.0.min(v.y), self.y_span.1.max(v.y));
                        }
                    }
                }
            });
        }
    }
    let frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
    let code = HatchPose::sealed(HatchForm::FloorPocket).archetype().code();
    for med in [BlockMedium::CockpitHatch, BlockMedium::UnnHatch, BlockMedium::BelterHatch, BlockMedium::CommercialHatch] {
        let mut probe = LintelProbe { header_quads: 0, header_glows: 0, x_span: (f32::MAX, f32::MIN), y_span: (f32::MAX, f32::MIN) };
        CockpitHatchMesh::for_medium(med, WedgeHeading::South, code).emit(GridCell::new(0, 0), 0.0, &frame, &mut probe);
        assert!(probe.header_quads >= 4 && probe.header_glows >= 1, "{med:?} docking lintel must emit geometry & indicator");
        assert!(probe.x_span.0 >= 0.0 && probe.x_span.1 <= 0.50, "{med:?} indicator X out of center block: {:?}", probe.x_span);
        assert!(probe.y_span.0 >= 2.50 && probe.y_span.1 <= 2.95, "{med:?} indicator Y out of lintel: {:?}", probe.y_span);
    }
}
