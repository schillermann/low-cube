use crate::vram_ledger::VramAccount;

/// Resolution (`240 × 160`) of each Round-Robin diegetic phosphor flight monitor tile.
pub const MONITOR_TILE_W: u32 = 240;
pub const MONITOR_TILE_H: u32 = 160;
pub const MONITOR_ATLAS_SLOTS: u32 = 8;

/// High-clarity `16:9` landscape offscreen resolution (`480 × 270`) of the 3D cockpit flatscreen.
pub const COCKPIT_SCREEN_W: u32 = 480;
pub const COCKPIT_SCREEN_H: u32 = 270;

/// Dedicated `512 × 512` color + depth offscreen target for the 3D cockpit flatscreen (`2` private fields).
pub struct CockpitScreenTarget {
    color: (wgpu::Texture, wgpu::TextureView),
    depth: (wgpu::Texture, wgpu::TextureView),
}

impl CockpitScreenTarget {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        color: (wgpu::Texture, wgpu::TextureView),
        depth: (wgpu::Texture, wgpu::TextureView),
    ) -> Self {
        Self { color, depth }
    }

    pub fn allocate(
        device: &wgpu::Device,
        color_fmt: wgpu::TextureFormat,
        vram: &mut dyn VramAccount,
    ) -> Self {
        let bytes = (COCKPIT_SCREEN_W as u64) * (COCKPIT_SCREEN_H as u64) * 8;
        vram.credit_allocation(bytes);
        let col_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cockpit_flatscreen_color"),
            size: wgpu::Extent3d { width: COCKPIT_SCREEN_W, height: COCKPIT_SCREEN_H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: color_fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let dep_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cockpit_flatscreen_depth"),
            size: wgpu::Extent3d { width: COCKPIT_SCREEN_W, height: COCKPIT_SCREEN_H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let cv = col_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let dv = dep_tex.create_view(&wgpu::TextureViewDescriptor::default());
        Self::new((col_tex, cv), (dep_tex, dv))
    }

    pub const fn color_view(&self) -> &wgpu::TextureView { &self.color.1 }
    pub const fn depth_view(&self) -> &wgpu::TextureView { &self.depth.1 }
}

/// Offscreen `240 × 160` Round-Robin monitor atlas + `512 × 512` 3D cockpit flatscreen target (`4` private fields).
pub struct MonitorTarget {
    atlas: (wgpu::Texture, wgpu::TextureView),
    tile_color: (wgpu::Texture, wgpu::TextureView),
    tile_depth: (wgpu::Texture, wgpu::TextureView),
    cockpit: CockpitScreenTarget,
}

impl MonitorTarget {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        atlas: (wgpu::Texture, wgpu::TextureView),
        tile_color: (wgpu::Texture, wgpu::TextureView),
        tile_depth: (wgpu::Texture, wgpu::TextureView),
        cockpit: CockpitScreenTarget,
    ) -> Self {
        Self { atlas, tile_color, tile_depth, cockpit }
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
        let cockpit = CockpitScreenTarget::allocate(device, color_fmt, vram);
        Self::new((atlas_tex, av), (tile_c, cv), (tile_d, dv), cockpit)
    }

    pub const fn atlas_texture(&self) -> &wgpu::Texture { &self.atlas.0 }
    pub const fn atlas_view(&self) -> &wgpu::TextureView { &self.atlas.1 }
    pub const fn tile_color_texture(&self) -> &wgpu::Texture { &self.tile_color.0 }
    pub const fn tile_color_view(&self) -> &wgpu::TextureView { &self.tile_color.1 }
    pub const fn tile_depth_view(&self) -> &wgpu::TextureView { &self.tile_depth.1 }
    pub const fn tile_depth_texture(&self) -> &wgpu::Texture { &self.tile_depth.0 }
    pub const fn cockpit(&self) -> &CockpitScreenTarget { &self.cockpit }
}
