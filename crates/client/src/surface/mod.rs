mod display_choice;
mod display_mode;
mod swap_chain;
mod viewport;
mod wgpu_surface;

use glam::Vec3;
use engine::{GraphicPipeline, Mesh, PointLightCluster, QuadBatch, RadianceAnchor};
use world::PerchedOptic;
use crate::attire::SightMode;
use crate::aurora_cadence::AuroraCadence;
use crate::aurora_canopy::AuroraCanopy;
use crate::avatar::Avatar;
use crate::celestial::CelestialCadence;
use crate::menu::{ScreenPoint, SessionModal, SystemClipboard, TextClipboard};

pub use self::display_choice::{DisplayChoice, ServerDisplay};
pub use self::display_mode::{DisplayProfile, UiScale};
pub use self::viewport::DisplayFrame;
pub use self::wgpu_surface::WgpuPlatformSurface;

/// Interface for platform window and `wgpu` display surface operations.
pub trait PlatformSurface {
    fn resize(&mut self, width: u32, height: u32);
    fn fullscreen_active(&self) -> bool { false }
    fn toggle_fullscreen(&self) -> bool { false }
    fn ui_scale(&self) -> UiScale { UiScale::Nominal }
    fn cycle_ui_scale(&self) -> UiScale { UiScale::Nominal }
    fn display_frame(&self) -> DisplayFrame { DisplayFrame::hd() }
    fn viewport_aspect(&self) -> f32 { self.display_frame().aspect() }
    fn capture_cursor(&self);
    fn release_cursor(&self);
    fn normalize_cursor(&self, x: f64, y: f64) -> ScreenPoint;
    fn attach_clipboard(&self) -> Box<dyn TextClipboard> {
        SystemClipboard::new().detached()
    }
    fn upload_mesh(&self, batch: &QuadBatch) -> Box<dyn Mesh>;
    fn replace_mesh(&self, _previous: &dyn Mesh, batch: &QuadBatch) -> Box<dyn Mesh> {
        self.upload_mesh(batch)
    }
    fn upload_radiance_volume(&self, _texels: &[u8]) {}
    fn assemble_diurnal_pipeline(
        &self,
        cadence: Box<dyn CelestialCadence>,
        aurora: Box<dyn AuroraCadence>,
        canopy: Box<dyn AuroraCanopy>,
    ) -> Box<dyn GraphicPipeline>;
    fn render_frame(
        &self,
        pipeline: &dyn GraphicPipeline,
        scenes: (&dyn Mesh, &dyn Mesh),
        lighting: (&PointLightCluster, RadianceAnchor, PerchedOptic),
        avatar: &dyn Avatar,
        modal: &dyn SessionModal,
    );
    fn present_frame(&self) {}
    fn request_redraw(&self) {}
    fn capture_sight_frame(
        &self,
        _pipeline: &dyn GraphicPipeline,
        _mesh: &dyn Mesh,
        _lighting: (&PointLightCluster, RadianceAnchor),
        _avatar: &dyn Avatar,
        _sight: SightMode,
        _angle_label: &str,
    ) -> Vec<Vec3> {
        Vec::new()
    }
}
