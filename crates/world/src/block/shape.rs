use glam::Vec3;
use crate::{MeshTarget, TurfMeshTarget};
use super::cell::GridCell;
use super::timber_grain::BlockMedium;
use super::wedge::WedgeHeading;
use crate::frame::SurfaceFrame;

/// Interface for predefined multi-form voxel geometries.
pub trait VoxelShape: Send + Sync {
    fn elevation_at(&self, local_u: f32, local_v: f32) -> f32;
    fn shape_color(&self) -> Vec3;
    fn block_medium(&self) -> BlockMedium {
        BlockMedium::TurfEarth
    }
    fn block_heading(&self) -> WedgeHeading {
        WedgeHeading::South
    }
    fn shape_stamp(&self) -> [u8; 3] {
        [0, self.block_heading().code(), self.block_medium().code()]
    }
    fn wheel_radius(&self) -> f32 {
        0.25
    }
    fn wheel_tread_drop(&self) -> Option<f32> {
        match self.block_medium() {
            BlockMedium::CarWheel => Some((self.wheel_radius() * 1.07 - 0.11).max(0.05)),
            BlockMedium::LandingLeg => Some(super::martian_parts::LANDING_LEG_DROP),
            _ => None,
        }
    }
    fn full_cube_envelope(&self) -> bool {
        false
    }
    fn flat_base_envelope(&self) -> bool {
        true
    }
    fn fertile_soil(&self) -> bool {
        matches!(self.block_medium(), BlockMedium::TurfEarth)
    }
    fn smothers_turf(&self) -> bool {
        self.fertile_soil() || self.full_cube_envelope()
    }
    fn verdant_turf(&self) -> bool {
        false
    }
    fn bare_turf(&self) -> bool {
        false
    }
    fn bare_surface(&self, ground_bare: bool) -> bool {
        self.fertile_soil() || ground_bare
    }
    fn smother_turf(&mut self) {}
    fn colonize_turf(&mut self, _cell: GridCell, _dt: f32, _grass_neighbors: u32) -> bool {
        false
    }
    fn step_camera_turn(&mut self, _delta: i32) -> bool {
        false
    }
    fn camera_tripod_hub(&self, _cell: GridCell, _floor_elevation: f32, _frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        None
    }
    fn rotate_quarter(&mut self) {}
    fn emit_shape(
        &self,
        cell: GridCell,
        base_elevation: f32,
        frame: &SurfaceFrame,
        color: Vec3,
        target: &mut dyn MeshTarget,
    );
    #[allow(clippy::too_many_arguments)]
    fn emit_driven_part(
        &self,
        cell: GridCell,
        base_elevation: f32,
        _spin_angle: f32,
        _steer_angle: f32,
        frame: &SurfaceFrame,
        top_color: Vec3,
        wall_color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        self.emit_terraced_shape(cell, base_elevation, frame, top_color, wall_color, true, target);
    }
    #[allow(clippy::too_many_arguments)]
    fn emit_terraced_shape(
        &self,
        cell: GridCell,
        base_elevation: f32,
        frame: &SurfaceFrame,
        top_color: Vec3,
        wall_color: Vec3,
        bare_top: bool,
        target: &mut dyn MeshTarget,
    ) {
        let cap = if bare_top { wall_color } else { top_color };
        let corners = cell.corner_points(frame, base_elevation);
        let mut turf = TurfMeshTarget::new(target, frame.normal(), corners, cap, wall_color, false);
        self.emit_shape(cell, base_elevation, frame, wall_color, &mut turf);
        if self.flat_base_envelope() {
            turf.seal_underside();
        }
    }
}
