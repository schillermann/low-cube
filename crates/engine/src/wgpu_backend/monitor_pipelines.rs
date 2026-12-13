use crate::wgsl::{COCKPIT_SCREEN_WGSL, MONITOR_BLIT_WGSL};
use super::layouts::SceneBindLayouts;

/// Compiled `wgpu::RenderPipeline` pair for 2D HUD monitor strip and 3D world-space cockpit flatscreen (`2` private fields).
pub struct MonitorPipelines {
    strip: wgpu::RenderPipeline,
    cockpit_3d: wgpu::RenderPipeline,
}

impl MonitorPipelines {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(strip: wgpu::RenderPipeline, cockpit_3d: wgpu::RenderPipeline) -> Self {
        Self { strip, cockpit_3d }
    }

    pub fn assembled(
        device: &wgpu::Device,
        layouts: &SceneBindLayouts,
        color_fmt: wgpu::TextureFormat,
        depth_opaque: Option<wgpu::DepthStencilState>,
    ) -> Self {
        let sh_mon = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("monitor_blit_wgsl"),
            source: wgpu::ShaderSource::Wgsl(MONITOR_BLIT_WGSL.into()),
        });
        let mon_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mon_pl"),
            bind_group_layouts: &[layouts.monitor()],
            push_constant_ranges: &[],
        });
        let strip = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("monitor_blit_rp"),
            layout: Some(&mon_layout),
            vertex: wgpu::VertexState { module: &sh_mon, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &sh_mon,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: color_fmt, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview: None,
            cache: None,
        });

        let sh_screen = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cockpit_screen_wgsl"),
            source: wgpu::ShaderSource::Wgsl(COCKPIT_SCREEN_WGSL.into()),
        });
        let screen_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cockpit_screen_pl"),
            bind_group_layouts: &[layouts.cockpit_screen()],
            push_constant_ranges: &[],
        });
        let cockpit_3d = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cockpit_screen_rp"),
            layout: Some(&screen_layout),
            vertex: wgpu::VertexState { module: &sh_screen, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: depth_opaque,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &sh_screen,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: color_fmt, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview: None,
            cache: None,
        });

        Self::new(strip, cockpit_3d)
    }

    pub const fn strip(&self) -> &wgpu::RenderPipeline { &self.strip }
    pub const fn cockpit_3d(&self) -> &wgpu::RenderPipeline { &self.cockpit_3d }
}
