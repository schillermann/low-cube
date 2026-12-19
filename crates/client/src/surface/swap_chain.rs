use glam::{Mat4, Vec3};
use winit::window::Window;
use engine::{AdaptedVisor, GraphicPipeline, Mesh, PassDraft, PointLightCluster, QuadBatch, RadianceAnchor, SpotlightBeam, WgpuStage};
use crate::preview_strip::PreviewAtlas;

/// Polymorphic acquired frame slot eliminating half-born `Option<SurfaceTexture>` state.
pub(super) enum FrameLease {
    Idle,
    Acquired(wgpu::SurfaceTexture),
}

/// Polymorphic swapchain frame acquisition outcome eliminating `Option` returns on minimized windows.
pub(super) enum SurfaceGrant {
    Suspended,
    Ready(wgpu::SurfaceTexture, (u32, u32)),
}

/// Atomically reconciled `wgpu::SurfaceConfiguration`, `DepthAttachment`, and `AdaptedVisor` (`4` private fields).
pub(super) struct SwapChainState {
    stage: WgpuStage,
    config: wgpu::SurfaceConfiguration,
    lease: FrameLease,
    visor: AdaptedVisor,
}

impl SwapChainState {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        stage: WgpuStage,
        config: wgpu::SurfaceConfiguration,
        lease: FrameLease,
        visor: AdaptedVisor,
    ) -> Self {
        Self { stage, config, lease, visor }
    }

    pub(super) fn awake(stage: WgpuStage, config: wgpu::SurfaceConfiguration) -> Self {
        Self::new(stage, config, FrameLease::Idle, AdaptedVisor::awake())
    }

    /// Reconciles swapchain and depth-attachment dimensions against `(width, height)`, skipping when unchanged.
    pub(super) fn resize(&mut self, surface: &wgpu::Surface<'static>, width: u32, height: u32, force: bool) {
        if width == 0 || height == 0 {
            return;
        }
        if force || self.config.width != width || self.config.height != height {
            self.config.width = width;
            self.config.height = height;
            surface.configure(self.stage.device(), &self.config);
            self.stage.resize_targets(width, height);
        }
    }

    /// Acquires a presentation texture after atomically syncing swapchain + depth targets to `window.inner_size()`.
    pub(super) fn acquire_frame(&mut self, window: &Window, surface: &wgpu::Surface<'static>) -> SurfaceGrant {
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return SurfaceGrant::Suspended;
        }
        self.resize(surface, size.width, size.height, false);
        match surface.get_current_texture() {
            Ok(tex) => SurfaceGrant::Ready(tex, (size.width, size.height)),
            Err(_) => {
                let fresh = window.inner_size();
                if fresh.width == 0 || fresh.height == 0 {
                    return SurfaceGrant::Suspended;
                }
                self.resize(surface, fresh.width, fresh.height, true);
                match surface.get_current_texture() {
                    Ok(tex) => SurfaceGrant::Ready(tex, (fresh.width, fresh.height)),
                    Err(_) => SurfaceGrant::Suspended,
                }
            }
        }
    }

    pub(super) fn upload_patch(&mut self, batch: &QuadBatch) -> Box<dyn Mesh> {
        self.stage.upload_patch(batch)
    }

    pub(super) fn replace_patch(&mut self, previous: &dyn Mesh, batch: &QuadBatch) -> Box<dyn Mesh> {
        self.stage.replace_patch(previous, batch)
    }

    pub(super) fn upload_radiance_volume(&self, texels: &[u8]) {
        self.stage.upload_radiance_volume(texels);
    }

    pub(super) fn begin_frame_uploads(&mut self) {
        self.stage.begin_frame_uploads();
    }

    pub(super) fn submit_main_draft(
        &mut self,
        target_view: &wgpu::TextureView,
        draft: &mut PassDraft,
        pose: (Vec3, Vec3, f32),
        lighting: (RadianceAnchor, SpotlightBeam),
        lights: &PointLightCluster,
    ) {
        self.stage.submit_main_draft(target_view, draft, pose, lighting, lights, &mut self.visor);
    }

    pub(super) fn draw_cockpit_screen(
        &self,
        monitors: &mut PreviewAtlas,
        target_view: &wgpu::TextureView,
        pipeline: &dyn GraphicPipeline,
        coarse_mesh: &dyn Mesh,
        camera: (engine::CameraAnchor, Mat4, Vec3),
        feed: (world::CockpitScreen, Mat4, &PointLightCluster),
    ) {
        monitors.draw_cockpit_screen(&self.stage, target_view, pipeline, coarse_mesh, camera, feed);
    }

    pub(super) fn render_and_blit_monitors(
        &self,
        monitors: &mut PreviewAtlas,
        target_view: &wgpu::TextureView,
        pipeline: &dyn GraphicPipeline,
        coarse_mesh: &dyn Mesh,
        strip: (&[Mat4], u8, (Vec3, Vec3), bool),
        extra: (Option<(Mat4, &QuadBatch)>, &PointLightCluster, (u32, u32)),
    ) {
        monitors.render_and_blit(&self.stage, target_view, pipeline, coarse_mesh, strip, extra);
    }

    pub(super) fn submit_overlay_draft(
        &mut self,
        target_view: &wgpu::TextureView,
        draft: &mut PassDraft,
        lights: &PointLightCluster,
    ) {
        self.stage.submit_overlay_draft(target_view, None, draft, lights);
    }

    pub(super) fn capture_polaroid_rgba(
        &self,
        dims: (u32, u32),
        draft: &mut PassDraft,
        pose: (Vec3, Vec3, f32),
        lighting: (RadianceAnchor, SpotlightBeam),
        lights: &PointLightCluster,
    ) -> Vec<u8> {
        self.stage.capture_polaroid_rgba(dims, draft, pose, lighting, lights)
    }

    pub(super) fn store_frame(&mut self, frame: wgpu::SurfaceTexture) {
        self.lease = FrameLease::Acquired(frame);
    }

    pub(super) fn present_frame(&mut self) {
        if let FrameLease::Acquired(frame) = std::mem::replace(&mut self.lease, FrameLease::Idle) {
            frame.present();
        }
    }
}
