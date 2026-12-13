use std::cell::RefCell;
use std::sync::Arc;
use glam::{Mat4, Vec3};
use winit::window::Window;

use engine::{
    AdaptedVisor, CameraAnchor, CameraRelativePass, GraphicPipeline, Mesh, PassDraft,
    PointLightCluster, QuadBatch, RadianceAnchor, WgpuStage,
};
use world::PerchedOptic;
use crate::attire::SightMode;
use crate::aurora_cadence::AuroraCadence;
use crate::aurora_canopy::AuroraCanopy;
use crate::avatar::Avatar;
use crate::celestial::CelestialCadence;
use crate::diurnal_pipeline::{DiurnalStageAssembly, WgpuDiurnalStage};
use crate::lens::{PerspectiveLens, ProjectionLens};
use crate::menu::{PreviewStripLayout, ScreenPoint, SessionModal, SystemClipboard, TextClipboard};
use crate::photo_plate::PhotoPlate;
use crate::preview_strip::PreviewAtlas;
use crate::rayleigh_shell::{PlateauZenith, ZenithField};

/// Interface for platform window and `wgpu` display surface operations.
pub trait PlatformSurface {
    fn resize(&mut self, width: u32, height: u32);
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

enum FrameLease {
    Idle,
    Acquired(wgpu::SurfaceTexture),
}

struct SwapChainState {
    stage: WgpuStage,
    config: wgpu::SurfaceConfiguration,
    lease: FrameLease,
    visor: AdaptedVisor,
}

/// Encapsulated `winit` window, `wgpu` Vulkan/DX12 surface, `<= 1.5 MB/Frame` stage, and `240×160` monitor atlas (`3` fields).
pub struct WgpuPlatformSurface {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    state: RefCell<(SwapChainState, PreviewAtlas, PassDraft)>,
}

impl WgpuPlatformSurface {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn with_state(
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        state: RefCell<(SwapChainState, PreviewAtlas, PassDraft)>,
    ) -> Self {
        Self { window, surface, state }
    }

    pub fn new(
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        stage: WgpuStage,
        config: wgpu::SurfaceConfiguration,
    ) -> Self {
        let swap = SwapChainState { stage, config, lease: FrameLease::Idle, visor: AdaptedVisor::awake() };
        Self::with_state(window, surface, RefCell::new((swap, PreviewAtlas::dormant(), PassDraft::empty())))
    }

    fn aspect_ratio(&self) -> f32 {
        let size = self.window.inner_size();
        (size.width as f32) / (size.height.max(1) as f32)
    }
}

impl PlatformSurface for WgpuPlatformSurface {
    fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            let mut guard = self.state.borrow_mut();
            let swap = &mut guard.0;
            swap.config.width = width;
            swap.config.height = height;
            self.surface.configure(swap.stage.device(), &swap.config);
            swap.stage.resize_targets(width, height);
        }
    }

    fn capture_cursor(&self) {
        let _ = self
            .window
            .set_cursor_grab(winit::window::CursorGrabMode::Locked)
            .or_else(|_| self.window.set_cursor_grab(winit::window::CursorGrabMode::Confined));
        self.window.set_cursor_visible(false);
    }

    fn release_cursor(&self) {
        let _ = self.window.set_cursor_grab(winit::window::CursorGrabMode::None);
        self.window.set_cursor_visible(true);
    }

    fn normalize_cursor(&self, x: f64, y: f64) -> ScreenPoint {
        let size = self.window.inner_size();
        let w = size.width.max(1) as f32;
        let h = size.height.max(1) as f32;
        ScreenPoint::new((x as f32 / w) * 2.0 - 1.0, 1.0 - (y as f32 / h) * 2.0)
    }

    fn attach_clipboard(&self) -> Box<dyn TextClipboard> {
        SystemClipboard::new().attach_window(&self.window)
    }

    fn upload_mesh(&self, batch: &QuadBatch) -> Box<dyn Mesh> {
        self.state.borrow_mut().0.stage.upload_patch(batch)
    }

    fn replace_mesh(&self, previous: &dyn Mesh, batch: &QuadBatch) -> Box<dyn Mesh> {
        self.state.borrow_mut().0.stage.replace_patch(previous, batch)
    }

    fn upload_radiance_volume(&self, texels: &[u8]) {
        self.state.borrow().0.stage.upload_radiance_volume(texels);
    }
    fn assemble_diurnal_pipeline(
        &self,
        cadence: Box<dyn CelestialCadence>,
        aurora: Box<dyn AuroraCadence>,
        canopy: Box<dyn AuroraCanopy>,
    ) -> Box<dyn GraphicPipeline> {
        WgpuDiurnalStage::new(cadence, aurora, canopy).assemble_stage()
    }

    fn render_frame(
        &self,
        pipeline: &dyn GraphicPipeline,
        (mesh, coarse_mesh): (&dyn Mesh, &dyn Mesh),
        (lights, radiance, stage_optic): (&PointLightCluster, RadianceAnchor, PerchedOptic),
        avatar: &dyn Avatar,
        modal: &dyn SessionModal,
    ) {
        let mut guard = self.state.borrow_mut();
        let (ref mut swap, ref mut monitors, ref mut draft) = *guard;
        swap.stage.begin_frame_uploads();

        let frame = match self.surface.get_current_texture() {
            Ok(tex) => tex,
            Err(_) => {
                self.surface.configure(swap.stage.device(), &swap.config);
                let Ok(tex) = self.surface.get_current_texture() else { return };
                tex
            }
        };
        let target_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let size = self.window.inner_size();
        let aspect = self.aspect_ratio();
        let viewer = avatar.sight_cone().observe_from(|eye| eye);
        let up = PlateauZenith::new().zenith_at(viewer);

        let anchor = CameraAnchor::from_eye_f32(viewer);
        let rel_lights = anchor.recenter_lights(lights);
        let rel_radiance = radiance.recentered(|pos| anchor.relative_from_f32(pos));
        let rel_beam = avatar.helmet_beam().recentered(|pos| anchor.relative_from_f32(pos));

        draft.reset();
        let view_proj = avatar.view_projection_matrix(aspect);
        {
            let mut rel_pass = CameraRelativePass::new(draft, anchor);
            pipeline.render(&mut rel_pass, mesh, &view_proj);
        }
        swap.stage.submit_main_draft(
            &target_view,
            draft,
            (Vec3::ZERO, up, 1.0),
            (rel_radiance, rel_beam),
            &rel_lights,
            &mut swap.visor,
        );

        if !modal.open() {
            let mut views = Vec::new();
            let active_slot = avatar.collect_camera_previews(PreviewStripLayout::TILE_ASPECT, &mut views);
            let screen_feed = (active_slot == 0).then(|| {
                avatar.cockpit_screen().or_else(|| match stage_optic {
                    PerchedOptic::Mounted(s, (e, f, u)) => {
                        let vp = PerspectiveLens::human_eye().projection_matrix(s.aspect()) * Mat4::look_to_rh(e, f, u);
                        Some((s, vp))
                    }
                    PerchedOptic::Absent => None,
                })
            }).flatten();
            if let Some((screen, feed_vp)) = screen_feed {
                monitors.draw_cockpit_screen(
                    &swap.stage,
                    &target_view,
                    pipeline,
                    coarse_mesh,
                    (anchor, view_proj, up),
                    (screen, feed_vp, lights),
                );
            } else {
                let mut intercom_batch = QuadBatch::empty();
                let intercom = avatar
                    .emit_intercom_bust(PreviewStripLayout::TILE_ASPECT, &mut intercom_batch)
                    .map(|vp| (vp, &intercom_batch));
                monitors.render_and_blit(
                    &swap.stage,
                    &target_view,
                    pipeline,
                    coarse_mesh,
                    (&views, active_slot, (viewer, up), false),
                    (intercom, lights, (size.width, size.height)),
                );
            }
        }

        draft.reset();
        modal.draw_layer(draft, avatar, aspect);
        swap.stage.submit_overlay_draft(&target_view, None, draft, lights);
        swap.lease = FrameLease::Acquired(frame);
    }

    fn present_frame(&self) {
        let prior = std::mem::replace(&mut self.state.borrow_mut().0.lease, FrameLease::Idle);
        if let FrameLease::Acquired(frame) = prior {
            frame.present();
        }
    }

    fn request_redraw(&self) {
        self.window.request_redraw();
    }

    fn capture_sight_frame(
        &self,
        pipeline: &dyn GraphicPipeline,
        mesh: &dyn Mesh,
        (lights, radiance): (&PointLightCluster, RadianceAnchor),
        avatar: &dyn Avatar,
        sight: SightMode,
        angle_label: &str,
    ) -> Vec<Vec3> {
        let size = self.window.inner_size();
        let (width, height) = (size.width.max(1), size.height.max(1));
        let aspect = (width as f32) / (height as f32);
        let view_proj = avatar.view_projection_for_sight(aspect, sight);
        let viewer = avatar.sight_cone_for_mode(sight).observe_from(|eye| eye);
        let up = PlateauZenith::new().zenith_at(viewer);

        let anchor = CameraAnchor::from_eye_f32(viewer);
        let rel_lights = anchor.recenter_lights(lights);
        let rel_radiance = radiance.recentered(|pos| anchor.relative_from_f32(pos));
        let rel_beam = avatar.helmet_beam().recentered(|pos| anchor.relative_from_f32(pos));
        let mut guard = self.state.borrow_mut();
        let (ref swap, _, ref mut draft) = *guard;
        draft.reset();
        {
            let mut rel_pass = CameraRelativePass::new(draft, anchor);
            pipeline.render(&mut rel_pass, mesh, &view_proj);
        }
        let raw_rgba = swap.stage.capture_polaroid_rgba((width, height), draft, (Vec3::ZERO, up, 1.0), (rel_radiance, rel_beam), &rel_lights);
        let plate = PhotoPlate::new(width, height, raw_rgba);
        let _ = plate.develop_to_disk(angle_label);
        plate.sample_mosaic()
    }
}
