mod binds;
mod camera_span;
mod canvas;
mod frame_belt;
mod layouts;
mod monitor_pipelines;
mod monitor_target;
mod pipelines;
mod scratch;
mod stage_submit;
mod storage_arena;
mod targets;
mod uniforms;

use glam::{Mat4, Vec3};
use crate::exposure::ExposureAperture;
use crate::glyph_atlas::{GlyphAtlas, TrueTypeSdfAtlas, ATLAS_BYTES};
use crate::lighting::{PointLightCluster, SpotlightBeam};
use crate::power_profile::GpuPowerProfile;
use crate::quad_batch::QuadBatch;
use crate::radiance_volume::RadianceAnchor;
use crate::upload_ring::BufferSlot;
use crate::vram_ledger::{StrictVramGuard, VramLedger};
use crate::{Mesh, SlotExchange, SlotReclamation};
use self::binds::{WgpuBindGroups, WgpuDeviceQueue};
use self::layouts::SceneBindLayouts;
use self::pipelines::StagePipelines;
use self::stage_submit::StageDispatch;
use self::storage_arena::WgpuBufferArena;
use self::targets::WgpuTargets;

pub use self::canvas::PassDraft;
pub use self::targets::{MONITOR_TILE_H, MONITOR_TILE_W};
pub use self::uniforms::FirmamentUniform;

/// Complete `wgpu` rendering stage with Optimus GPU selection, `< 250 MB` VRAM guard, and `<= 1.5 MB/Frame` PCIe ring (`4` fields).
pub struct WgpuStage {
    core: WgpuDeviceQueue,
    pipelines: StagePipelines,
    targets: WgpuTargets,
    arena_binds: (WgpuBufferArena, WgpuBindGroups),
}

impl WgpuStage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        core: WgpuDeviceQueue,
        pipelines: StagePipelines,
        targets: WgpuTargets,
        arena_binds: (WgpuBufferArena, WgpuBindGroups),
    ) -> Self {
        Self { core, pipelines, targets, arena_binds }
    }

    pub fn initialize_for_surface(
        instance: &wgpu::Instance,
        surface: &wgpu::Surface<'static>,
        profile: GpuPowerProfile,
        dimensions: (u32, u32),
    ) -> (Self, wgpu::SurfaceConfiguration) {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: profile.wgpu_preference(),
            compatible_surface: Some(surface),
            force_fallback_adapter: false,
        }))
        .expect("Failed to acquire wgpu Vulkan/DX12 adapter");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("low_cube_wgpu_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            },
            None,
        ))
        .expect("Failed to open wgpu device");

        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: dimensions.0.max(1),
            height: dimensions.1.max(1),
            present_mode: profile.paced_present_mode(&caps.present_modes),
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let mut vram = StrictVramGuard::new(VramLedger::thinkpad_250mb());
        let layouts = SceneBindLayouts::assembled(&device);
        let pipelines = StagePipelines::assembled(&device, &layouts, format);
        let targets = WgpuTargets::allocate(&device, (config.width, config.height), format, &mut vram);
        let mut sdf_texels = vec![0u8; ATLAS_BYTES];
        TrueTypeSdfAtlas::expanse().bake_sdf(&mut sdf_texels);
        targets.shadow_lut().upload_font_sdf(&queue, &sdf_texels);
        let arena = WgpuBufferArena::allocate(&device, &queue, &layouts, &mut vram);
        let binds = WgpuBindGroups::allocate(&device, layouts, &targets, &mut vram);
        (Self::new(WgpuDeviceQueue::new(device, queue, vram, (format, std::time::Instant::now())), pipelines, targets, (arena, binds)), config)
    }

    pub const fn device(&self) -> &wgpu::Device { self.core.device() }

    pub fn resize_targets(&mut self, width: u32, height: u32) {
        let (dev, _, vram) = self.core.split_mut();
        self.targets.resize(dev, width, height, vram);
    }

    pub fn begin_frame_uploads(&mut self) {
        let (_, queue, vram) = self.core.split_mut();
        self.arena_binds.0.begin_frame(queue, vram);
    }

    pub fn upload_patch(&mut self, batch: &QuadBatch) -> Box<dyn Mesh> {
        let (dev, queue, vram) = self.core.split_mut();
        Box::new(self.arena_binds.0.upload_patch(dev, queue, self.arena_binds.1.layouts(), vram, batch))
    }

    /// Atomically double-buffer-swaps `previous` when it is an uploaded patch, keeping live geometry until upload seals.
    pub fn replace_patch(&mut self, previous: &dyn Mesh, batch: &QuadBatch) -> Box<dyn Mesh> {
        struct StageExchange<'a> {
            stage: &'a mut WgpuStage,
            batch: &'a QuadBatch,
        }
        impl SlotExchange for StageExchange<'_> {
            fn swap_slots(&mut self, prior: (BufferSlot, BufferSlot)) -> Box<dyn Mesh> {
                let (dev, queue, vram) = self.stage.core.split_mut();
                let (arena, binds) = &mut self.stage.arena_binds;
                Box::new(arena.swap_patch(prior, (dev, queue, binds.layouts()), vram, self.batch))
            }
        }
        let mut exchange = StageExchange { stage: self, batch };
        if let Some(swapped) = previous.replace_with(&mut exchange) {
            return swapped;
        }
        previous.release(self);
        self.upload_patch(batch)
    }

    fn dispatch(&self) -> StageDispatch<'_> {
        StageDispatch::new(&self.core, &self.pipelines, &self.targets, &self.arena_binds)
    }

    pub fn upload_radiance_volume(&self, texels: &[u8]) {
        self.targets.shadow_lut().upload_radiance(self.core.queue(), texels);
    }

    /// Submits a recorded main scene `PassDraft` (with `1024²` Sun Shadow Pass and `VisorExposure`) onto `target_view`.
    pub fn submit_main_draft(
        &self,
        target_view: &wgpu::TextureView,
        draft: &mut PassDraft,
        viewer_up_haze: (Vec3, Vec3, f32),
        lighting: (RadianceAnchor, SpotlightBeam),
        lights: &PointLightCluster,
        aperture: &mut dyn ExposureAperture,
    ) {
        self.dispatch().submit_main_draft(target_view, draft, viewer_up_haze, lighting, lights, aperture);
    }

    /// Renders AT MOST ONE `240 × 160` shadow-free phosphor monitor tile (`tile_idx`) and copies it into the atlas.
    pub fn submit_monitor_tile(&self, tile_idx: u32, draft: &mut PassDraft, viewer_up: (Vec3, Vec3), lights: &PointLightCluster) {
        self.dispatch().submit_monitor_tile(tile_idx, draft, viewer_up, lights);
    }

    /// Renders the `512 × 512` shadow-free live feed for the 3D cockpit flatscreen monitor.
    pub fn submit_cockpit_screen(&self, draft: &mut PassDraft, viewer_up: (Vec3, Vec3), lights: &PointLightCluster) {
        self.dispatch().submit_cockpit_screen(draft, viewer_up, lights);
    }

    /// Projects the `512 × 512` cockpit flatscreen onto a 3D world-space quad with Reverse-Z depth occlusion.
    pub fn draw_cockpit_screen(&self, target_view: &wgpu::TextureView, view_proj: Mat4, corners: [Vec3; 4]) {
        self.dispatch().draw_cockpit_screen(target_view, view_proj, corners);
    }

    /// Blits active `240 × 160` phosphor monitor tiles onto `target_view`.
    pub fn blit_monitor_strip(&self, target_view: &wgpu::TextureView, tiles: &[([f32; 4], [f32; 2], f32)]) {
        self.dispatch().blit_monitor_strip(target_view, tiles);
    }

    /// Submits an overlay/intercom `PassDraft` onto `target_view` preserving prior color.
    pub fn submit_overlay_draft(&self, target_view: &wgpu::TextureView, scissor: Option<[u32; 4]>, draft: &mut PassDraft, lights: &PointLightCluster) {
        self.dispatch().submit_overlay_draft(target_view, scissor, draft, lights);
    }

    /// Renders `draft` into an offscreen Polaroid plate and reads back bottom-up RGBA8 bytes.
    pub fn capture_polaroid_rgba(
        &self,
        dimensions: (u32, u32),
        draft: &mut PassDraft,
        viewer_up_haze: (Vec3, Vec3, f32),
        lighting: (RadianceAnchor, SpotlightBeam),
        lights: &PointLightCluster,
    ) -> Vec<u8> {
        self.dispatch().capture_polaroid_rgba(dimensions, draft, viewer_up_haze, lighting, lights)
    }
}

impl SlotReclamation for WgpuStage {
    fn reclaim_slot(&mut self, slot: BufferSlot) {
        self.arena_binds.0.reclaim(slot, self.core.vram_mut());
    }
}
