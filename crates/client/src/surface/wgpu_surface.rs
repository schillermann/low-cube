use std::cell::RefCell;
use std::sync::Arc;
use glam::{Mat4, Vec3};
use winit::window::Window;

use engine::{
    CameraAnchor, CameraRelativePass, GraphicPipeline, Mesh, PassDraft, PointLightCluster,
    QuadBatch, RadianceAnchor, WgpuStage,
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
use super::display_choice::{DisplayDeck, FileDisplay};
use super::display_mode::{DisplayProfile, UiScale};
use super::swap_chain::{SurfaceGrant, SwapChainState};
use super::viewport::DisplayFrame;
use super::PlatformSurface;

/// Encapsulated `winit` window, `wgpu` Vulkan/DX12 surface, `<= 1.5 MB/Frame` stage, and display deck (`4` fields).
pub struct WgpuPlatformSurface {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    state: RefCell<(SwapChainState, PreviewAtlas, PassDraft)>,
    display_deck: DisplayDeck,
}

impl WgpuPlatformSurface {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn with_state(
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        state: RefCell<(SwapChainState, PreviewAtlas, PassDraft)>,
        display_deck: DisplayDeck,
    ) -> Self {
        Self { window, surface, state, display_deck }
    }

    pub fn new(
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        stage: WgpuStage,
        config: wgpu::SurfaceConfiguration,
        initial_display: DisplayProfile,
    ) -> Self {
        Self::with_state(
            window,
            surface,
            RefCell::new((SwapChainState::awake(stage, config), PreviewAtlas::dormant(), PassDraft::empty())),
            DisplayDeck::new(FileDisplay::profile(), initial_display),
        )
    }

    fn frame_for_dims(&self, width: u32, height: u32) -> DisplayFrame {
        DisplayFrame::new(
            width.max(1),
            height.max(1),
            self.window.scale_factor() as f32,
            self.display_deck.ui_scale().factor(),
        )
    }

    fn current_frame(&self) -> DisplayFrame {
        let size = self.window.inner_size();
        self.frame_for_dims(size.width, size.height)
    }
}

impl PlatformSurface for WgpuPlatformSurface {
    fn resize(&mut self, width: u32, height: u32) {
        self.state.borrow_mut().0.resize(&self.surface, width, height, false);
    }

    fn fullscreen_active(&self) -> bool {
        self.window.fullscreen().is_some()
    }

    fn toggle_fullscreen(&self) -> bool {
        let next = self.display_deck.toggle_mode(self.window.fullscreen().is_some());
        self.window.set_fullscreen(next.winit_fullscreen());
        next.fullscreen()
    }

    fn ui_scale(&self) -> UiScale {
        self.display_deck.ui_scale()
    }

    fn cycle_ui_scale(&self) -> UiScale {
        self.display_deck.cycle_scale(self.window.fullscreen().is_some()).ui_scale()
    }

    fn display_frame(&self) -> DisplayFrame {
        self.current_frame()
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
        self.state.borrow_mut().0.upload_patch(batch)
    }

    fn replace_mesh(&self, previous: &dyn Mesh, batch: &QuadBatch) -> Box<dyn Mesh> {
        self.state.borrow_mut().0.replace_patch(previous, batch)
    }

    fn upload_radiance_volume(&self, texels: &[u8]) {
        self.state.borrow().0.upload_radiance_volume(texels);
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
        let (frame, (win_w, win_h)) = match swap.acquire_frame(&self.window, &self.surface) {
            SurfaceGrant::Suspended => return,
            SurfaceGrant::Ready(tex, dims) => (tex, dims),
        };
        swap.begin_frame_uploads();
        let target_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let aspect = (win_w as f32) / (win_h.max(1) as f32);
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
        swap.submit_main_draft(&target_view, draft, (Vec3::ZERO, up, 1.0), (rel_radiance, rel_beam), &rel_lights);

        if !modal.open() {
            let mut views = Vec::new();
            let active_slot = avatar.collect_camera_previews(PreviewStripLayout::TILE_ASPECT, &mut views);
            let screen_feed = (active_slot == 0)
                .then(|| {
                    avatar.cockpit_screen().or_else(|| match stage_optic {
                        PerchedOptic::Mounted(s, (e, f, u)) => {
                            let vp = PerspectiveLens::human_eye().projection_matrix(s.aspect()) * Mat4::look_to_rh(e, f, u);
                            Some((s, vp))
                        }
                        PerchedOptic::Absent => None,
                    })
                })
                .flatten();
            if let Some((screen, feed_vp)) = screen_feed {
                swap.draw_cockpit_screen(
                    monitors,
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
                swap.render_and_blit_monitors(
                    monitors,
                    &target_view,
                    pipeline,
                    coarse_mesh,
                    (&views, active_slot, (viewer, up), false),
                    (intercom, lights, (win_w, win_h)),
                );
            }
        }

        draft.reset();
        modal.draw_layer(draft, avatar, self.frame_for_dims(win_w, win_h));
        swap.submit_overlay_draft(&target_view, draft, lights);
        swap.store_frame(frame);
    }

    fn present_frame(&self) {
        self.state.borrow_mut().0.present_frame();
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
        let raw_rgba = swap.capture_polaroid_rgba((width, height), draft, (Vec3::ZERO, up, 1.0), (rel_radiance, rel_beam), &rel_lights);
        let plate = PhotoPlate::new(width, height, raw_rgba);
        let _ = plate.develop_to_disk(angle_label);
        plate.sample_mosaic()
    }
}
