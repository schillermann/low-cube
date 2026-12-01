use crate::vram_ledger::VramAccount;

/// Resolution (`240 × 160`) of each Round-Robin diegetic phosphor flight monitor tile.
pub const MONITOR_TILE_W: u32 = 240;
pub const MONITOR_TILE_H: u32 = 160;
pub const MONITOR_ATLAS_SLOTS: u32 = 8;

/// Offscreen `240 × 160` Round-Robin monitor tile + `(240 * 8) × 160` phosphor atlas (`3` private fields).
pub struct MonitorTarget {
    atlas: (wgpu::Texture, wgpu::TextureView),
    tile_color: (wgpu::Texture, wgpu::TextureView),
    tile_depth: (wgpu::Texture, wgpu::TextureView),
}

impl MonitorTarget {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        atlas: (wgpu::Texture, wgpu::TextureView),
        tile_color: (wgpu::Texture, wgpu::TextureView),
        tile_depth: (wgpu::Texture, wgpu::TextureView),
    ) -> Self {
        Self { atlas, tile_color, tile_depth }
    }

    pub fn allocate(
        device: &wgpu::Device,
        color_fmt: wgpu::TextureFormat,
        vram: &mut dyn VramAccount,
    ) -> Self {
        let aw = MONITOR_TILE_W * MONITOR_ATLAS_SLOTS;
        let ah = MONITOR_TILE_H;
        let bytes = ((aw * ah + MONITOR_TILE_W * MONITOR_TILE_H * 2) as u64) * 4;
        vram.credit_allocation(bytes);

        let atlas_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phosphor_monitor_atlas"),
            size: wgpu::Extent3d { width: aw, height: ah, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: color_fmt,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let tile_c = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phosphor_tile_color"),
            size: wgpu::Extent3d { width: MONITOR_TILE_W, height: MONITOR_TILE_H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: color_fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let tile_d = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phosphor_tile_depth"),
            size: wgpu::Extent3d { width: MONITOR_TILE_W, height: MONITOR_TILE_H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let av = atlas_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let cv = tile_c.create_view(&wgpu::TextureViewDescriptor::default());
        let dv = tile_d.create_view(&wgpu::TextureViewDescriptor::default());
        Self::new((atlas_tex, av), (tile_c, cv), (tile_d, dv))
    }

    pub const fn atlas_texture(&self) -> &wgpu::Texture { &self.atlas.0 }
    pub const fn atlas_view(&self) -> &wgpu::TextureView { &self.atlas.1 }
    pub const fn tile_color_texture(&self) -> &wgpu::Texture { &self.tile_color.0 }
    pub const fn tile_color_view(&self) -> &wgpu::TextureView { &self.tile_color.1 }
    pub const fn tile_depth_view(&self) -> &wgpu::TextureView { &self.tile_depth.1 }
    pub const fn tile_depth_texture(&self) -> &wgpu::Texture { &self.tile_depth.0 }
}
