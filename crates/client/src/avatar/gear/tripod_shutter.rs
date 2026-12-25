use world::{BlockMedium, PlanetaryWorld};
use crate::attire::{CameraMount, EvaAttire};
use crate::earthworks::{PalmEarthworks, SurfaceReach};
use super::super::bearing::AvatarBearing;

/// Focused collaborator triggering a placed `FieldCamera` self-timer only when the Multi-Tool is holstered (`1` field).
pub(super) struct TripodShutterClick {
    reach: SurfaceReach,
}

impl TripodShutterClick {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(reach: SurfaceReach) -> Self {
        Self { reach }
    }

    pub(super) fn trigger_if_aimed(
        &self,
        attire: EvaAttire,
        earthworks: &mut PalmEarthworks,
        bearing: &mut AvatarBearing,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        if earthworks.satchel_open() || attire.armed() {
            return false;
        }
        if world.aimed_surface_medium(self.reach.eye(), self.reach.view_dir()) != Some(BlockMedium::FieldCamera) {
            return false;
        }
        if matches!(earthworks.camera_mount(), CameraMount::Unmounted) {
            *earthworks = earthworks.sync_placed_tripod(world);
        }
        bearing.press_shutter(earthworks.camera_mount())
    }
}
