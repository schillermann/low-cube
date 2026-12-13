use glam::{Mat4, Vec3};
use crate::exposure::{
    BeamPhotometry, CavityPhotometry, ExposureAperture, GlowPhotometry, InstantAperture,
    ReliefGlarePhotometry, SolarPhotometry, VisorExposure,
};
use crate::lighting::{PointLightCluster, SpotlightBeam};
use crate::radiance_volume::RadianceAnchor;
use crate::shadow_cast::{NocturnalLampCast, ShadowCast, SunShadowCast};
use super::binds::{PolaroidReadback, WgpuBindGroups, WgpuDeviceQueue};
use super::canvas::PassDraft;
use super::pipelines::StagePipelines;
use super::storage_arena::WgpuBufferArena;
use super::targets::{WgpuTargets, MONITOR_ATLAS_SLOTS, MONITOR_TILE_H, MONITOR_TILE_W};
use super::uniforms::{AlignedMonitorUniform, CockpitScreenUniform, SceneUniformBlock};

/// Per-frame GPU pass dispatch binding uniforms, shadow maps, and color passes (`4` private fields).
pub(super) struct StageDispatch<'a> {
    core: &'a WgpuDeviceQueue,
    pipelines: &'a StagePipelines,
    targets: &'a WgpuTargets,
    arena_binds: &'a (WgpuBufferArena, WgpuBindGroups),
}

impl<'a> StageDispatch<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        core: &'a WgpuDeviceQueue,
        pipelines: &'a StagePipelines,
        targets: &'a WgpuTargets,
        arena_binds: &'a (WgpuBufferArena, WgpuBindGroups),
    ) -> Self {
        Self { core, pipelines, targets, arena_binds }
    }

    fn upload_lut_if_present(&self, draft: &mut PassDraft) {
        if let Some(bytes) = draft.state_mut().take_lut() {
            self.targets.shadow_lut().upload_lut(self.core.queue(), &bytes);
        }
    }

    pub fn submit_main_draft(
        &self,
        target_view: &wgpu::TextureView,
        draft: &mut PassDraft,
        viewer_up_haze: (Vec3, Vec3, f32),
        (radiance, beam): (RadianceAnchor, SpotlightBeam),
        lights: &PointLightCluster,
        aperture: &mut dyn ExposureAperture,
    ) {
        self.upload_lut_if_present(draft);
        let (vp, sun_dir) = draft.state_mut().camera();
        let dispatch = NocturnalLampCast::new(SunShadowCast::near_field(), beam)
            .resolve(viewer_up_haze.0, sun_dir, viewer_up_haze.1);
        let (light_vp, shadow_mode) = dispatch.uniform_pair();
        let photometry = BeamPhotometry::new(
            GlowPhotometry::new(
                CavityPhotometry::new(
                    ReliefGlarePhotometry::new(
                        SolarPhotometry::new(sun_dir, viewer_up_haze.1),
                        sun_dir,
                    ),
                    radiance.viewer_sky(),
                ),
                radiance.viewer_glow(),
            ),
            beam,
        );
        let exposure = aperture.expose(&photometry);
        let globals = SceneUniformBlock::composed(
            (vp, light_vp),
            (sun_dir, shadow_mode),
            viewer_up_haze,
            radiance.uniform_vec(),
            (beam, exposure, self.core.elapsed_secs()),
            lights,
        );
        let queue = self.core.queue();
        let binds = &self.arena_binds.1;
        binds.write_scene(queue, globals.raw_bytes());
        binds.write_firmament(queue, draft.state_mut().firmament().raw_bytes());
        draft.flush_streams(queue, &self.arena_binds.0);

        let mut enc = self.core.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("main_enc") });
        if dispatch.active() {
            draft.execute_shadow_pass(
                &mut enc,
                self.targets.shadow_lut().shadow_view(),
                self.pipelines,
                binds.scene_shadow_bg(),
                &self.arena_binds.0,
            );
        }
        draft.execute_color_pass(
            &mut enc,
            (target_view, self.targets.main_depth()),
            (false, None),
            self.pipelines,
            (binds.scene_bg(), binds.firmament_bg()),
            &self.arena_binds.0,
        );
        queue.submit(core::iter::once(enc.finish()));
    }

    pub fn submit_monitor_tile(&self, tile_idx: u32, draft: &mut PassDraft, viewer_up: (Vec3, Vec3), lights: &PointLightCluster) {
        self.upload_lut_if_present(draft);
        let (vp, sun_dir) = draft.state_mut().camera();
        let globals = SceneUniformBlock::composed(
            (vp, Mat4::IDENTITY),
            (sun_dir, 0.0),
            (viewer_up.0, viewer_up.1, 0.0),
            [0.0; 4],
            (SpotlightBeam::extinguished(), VisorExposure::cockpit(), self.core.elapsed_secs()),
            lights,
        );
        let queue = self.core.queue();
        let binds = &self.arena_binds.1;
        binds.write_scene(queue, globals.raw_bytes());
        binds.write_firmament(queue, draft.state_mut().firmament().raw_bytes());
        draft.flush_streams(queue, &self.arena_binds.0);

        let mon = self.targets.monitors();
        let mut enc = self.core.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("mon_tile_enc") });
        draft.execute_color_pass(
            &mut enc,
            (mon.tile_color_view(), mon.tile_depth_view()),
            (false, None),
            self.pipelines,
            (binds.scene_bg(), binds.firmament_bg()),
            &self.arena_binds.0,
        );
        enc.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo { texture: mon.tile_color_texture(), mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyTextureInfo {
                texture: mon.atlas_texture(),
                mip_level: 0,
                origin: wgpu::Origin3d { x: (tile_idx % MONITOR_ATLAS_SLOTS) * MONITOR_TILE_W, y: 0, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d { width: MONITOR_TILE_W, height: MONITOR_TILE_H, depth_or_array_layers: 1 },
        );
        queue.submit(core::iter::once(enc.finish()));
    }

    pub fn submit_cockpit_screen(&self, draft: &mut PassDraft, viewer_up: (Vec3, Vec3), lights: &PointLightCluster) {
        self.upload_lut_if_present(draft);
        let (vp, sun_dir) = draft.state_mut().camera();
        let globals = SceneUniformBlock::composed(
            (vp, Mat4::IDENTITY),
            (sun_dir, 0.0),
            (viewer_up.0, viewer_up.1, 0.0),
            [0.0; 4],
            (SpotlightBeam::extinguished(), VisorExposure::cockpit(), self.core.elapsed_secs()),
            lights,
        );
        let queue = self.core.queue();
        let binds = &self.arena_binds.1;
        binds.write_scene(queue, globals.raw_bytes());
        binds.write_firmament(queue, draft.state_mut().firmament().raw_bytes());
        draft.flush_streams(queue, &self.arena_binds.0);

        let screen = self.targets.monitors().cockpit();
        let mut enc = self.core.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("cockpit_screen_enc") });
        draft.execute_color_pass(
            &mut enc,
            (screen.color_view(), screen.depth_view()),
            (false, None),
            self.pipelines,
            (binds.scene_bg(), binds.firmament_bg()),
            &self.arena_binds.0,
        );
        queue.submit(core::iter::once(enc.finish()));
    }

    pub fn draw_cockpit_screen(&self, target_view: &wgpu::TextureView, view_proj: Mat4, corners: [Vec3; 4]) {
        let uniform = CockpitScreenUniform::from_quad(view_proj, corners);
        let queue = self.core.queue();
        let binds = &self.arena_binds.1;
        binds.write_cockpit_screen(queue, uniform.raw_bytes());

        let mut enc = self.core.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("cockpit_draw_enc") });
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cockpit_screen_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: self.targets.main_depth(),
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rp.set_pipeline(self.pipelines.cockpit_screen());
            rp.set_bind_group(0, binds.cockpit_screen_bg(), &[]);
            rp.draw(0..6, 0..1);
        }
        queue.submit(core::iter::once(enc.finish()));
    }

    pub fn blit_monitor_strip(&self, target_view: &wgpu::TextureView, tiles: &[([f32; 4], [f32; 2], f32)]) {
        let cap = tiles.len().min(MONITOR_ATLAS_SLOTS as usize);
        if cap == 0 {
            return;
        }
        let aligned: Vec<AlignedMonitorUniform> = tiles[..cap].iter().map(|&(r, u, p)| AlignedMonitorUniform::tile(r, u, p)).collect();
        let bytes = unsafe {
            core::slice::from_raw_parts(aligned.as_ptr().cast::<u8>(), cap * core::mem::size_of::<AlignedMonitorUniform>())
        };
        let queue = self.core.queue();
        let binds = &self.arena_binds.1;
        binds.write_monitors(queue, bytes);

        let mut enc = self.core.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("mon_blit_enc") });
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mon_blit_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rp.set_pipeline(self.pipelines.monitor_blit());
            for idx in 0..cap {
                rp.set_bind_group(0, binds.monitor_bg(), &[(idx as u32) * 256]);
                rp.draw(0..6, 0..1);
            }
        }
        queue.submit(core::iter::once(enc.finish()));
    }

    pub fn submit_overlay_draft(&self, target_view: &wgpu::TextureView, scissor: Option<[u32; 4]>, draft: &mut PassDraft, lights: &PointLightCluster) {
        let queue = self.core.queue();
        let binds = &self.arena_binds.1;
        draft.flush_streams(queue, &self.arena_binds.0);
        for span in draft.camera_spans() {
            let (vp, sun_dir) = span.camera();
            let globals = SceneUniformBlock::composed(
                (vp, Mat4::IDENTITY),
                (sun_dir, 0.0),
                (Vec3::ZERO, Vec3::Y, 0.0),
                [0.0; 4],
                (SpotlightBeam::extinguished(), VisorExposure::cockpit(), self.core.elapsed_secs()),
                lights,
            );
            binds.write_scene(queue, globals.raw_bytes());
            let mut enc = self.core.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("overlay_enc") });
            draft.execute_color_span(
                span.ops(),
                &mut enc,
                (target_view, self.targets.main_depth()),
                (true, scissor),
                self.pipelines,
                (binds.scene_bg(), binds.firmament_bg()),
                &self.arena_binds.0,
            );
            queue.submit(core::iter::once(enc.finish()));
        }
    }

    pub fn capture_polaroid_rgba(
        &self,
        (w, h): (u32, u32),
        draft: &mut PassDraft,
        viewer_up_haze: (Vec3, Vec3, f32),
        lighting: (RadianceAnchor, SpotlightBeam),
        lights: &PointLightCluster,
    ) -> Vec<u8> {
        let plate = PolaroidReadback::new(w.max(1), h.max(1));
        let fmt = self.core.color_format();
        let (tex, view) = plate.create_plate(self.core.device(), fmt);
        let mut instant = InstantAperture::new();
        self.submit_main_draft(&view, draft, viewer_up_haze, lighting, lights, &mut instant);
        let bgra = matches!(fmt, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let rgba = plate.read_bottom_up_rgba(self.core.device(), self.core.queue(), &tex, bgra);
        tex.destroy();
        rgba
    }
}
