use crate::atmosphere_lut::{SKY_CUBE_FACES, SKY_CUBE_FACE_DIM};
use crate::glyph_atlas::{
    SdfMipChain, ATLAS_BYTES, ATLAS_CHANNELS, ATLAS_HEIGHT, ATLAS_MIP_LEVELS, ATLAS_WIDTH,
};
use crate::lighting::SUN_SHADOW_MAP_DIM;
use crate::radiance_volume::{RADIANCE_BYTES, RADIANCE_DIM};
use crate::vram_ledger::VramAccount;

pub use super::monitor_target::{
    MonitorTarget, MONITOR_ATLAS_SLOTS, MONITOR_TILE_H, MONITOR_TILE_W,
};
use super::scratch::ScissorClip;

/// Resizable `Depth32Float` attachment tracked in `VramAccount` (`4` private fields).
pub struct DepthAttachment {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    dimensions: (u32, u32),
    byte_footprint: u64,
}

impl DepthAttachment {
    pub const fn new(
        texture: wgpu::Texture,
        view: wgpu::TextureView,
        dimensions: (u32, u32),
        byte_footprint: u64,
    ) -> Self {
        Self { texture, view, dimensions, byte_footprint }
    }

    pub fn allocate(device: &wgpu::Device, width: u32, height: u32, vram: &mut dyn VramAccount) -> Self {
        let (w, h) = (width.max(1), height.max(1));
        let bytes = (w as u64) * (h as u64) * 4;
        vram.credit_allocation(bytes);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("main_depth32"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        Self::new(tex, view, (w, h), bytes)
    }

    pub fn resize_if_needed(&mut self, device: &wgpu::Device, width: u32, height: u32, vram: &mut dyn VramAccount) {
        let (w, h) = (width.max(1), height.max(1));
        if self.dimensions == (w, h) {
            return;
        }
        vram.debit_release(self.byte_footprint);
        self.texture.destroy();
        *self = Self::allocate(device, w, h, vram);
    }

    pub const fn view(&self) -> &wgpu::TextureView { &self.view }
    pub const fn scissor_clip(&self, viewport: Option<[u32; 4]>) -> ScissorClip {
        ScissorClip::for_target(viewport, self.dimensions)
    }
}

/// `1024²` Sun shadow map (`4 MB`) + `128 × 64` Sky-LUT (`32 KB`) + `32³` 3D Radiance Volume (`128 KB`, `3` private fields).
pub struct ShadowLutPair {
    shadow: (wgpu::Texture, wgpu::TextureView),
    lut: (wgpu::Texture, wgpu::TextureView),
    radiance: (wgpu::Texture, wgpu::TextureView),
    font_sdf: (wgpu::Texture, wgpu::TextureView),
}

impl ShadowLutPair {
    pub const fn new(
        shadow: (wgpu::Texture, wgpu::TextureView),
        lut: (wgpu::Texture, wgpu::TextureView),
        radiance: (wgpu::Texture, wgpu::TextureView),
        font_sdf: (wgpu::Texture, wgpu::TextureView),
    ) -> Self {
        Self { shadow, lut, radiance, font_sdf }
    }

    pub fn allocate(device: &wgpu::Device, vram: &mut dyn VramAccount) -> Self {
        let shadow_bytes = (SUN_SHADOW_MAP_DIM as u64) * (SUN_SHADOW_MAP_DIM as u64) * 4;
        let lut_bytes = (SKY_CUBE_FACE_DIM as u64)
            * (SKY_CUBE_FACE_DIM as u64)
            * (SKY_CUBE_FACES as u64)
            * 4;
        let font_bytes = (ATLAS_BYTES as u64) * 4 / 3;
        vram.credit_allocation(shadow_bytes + lut_bytes + (RADIANCE_BYTES as u64) + font_bytes);

        let shadow_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sun_shadow_1024"),
            size: wgpu::Extent3d { width: SUN_SHADOW_MAP_DIM, height: SUN_SHADOW_MAP_DIM, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_view = shadow_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let lut_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("atmo_sky_cube_32x32x6"),
            size: wgpu::Extent3d {
                width: SKY_CUBE_FACE_DIM,
                height: SKY_CUBE_FACE_DIM,
                depth_or_array_layers: SKY_CUBE_FACES,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let lut_view = lut_tex.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });

        let dim = RADIANCE_DIM as u32;
        let rad_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("radiance_volume_32"),
            size: wgpu::Extent3d { width: dim, height: dim, depth_or_array_layers: dim },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let rad_view = rad_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let font_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glyph_mtsdf_atlas_1024x512"),
            size: wgpu::Extent3d { width: ATLAS_WIDTH, height: ATLAS_HEIGHT, depth_or_array_layers: 1 },
            mip_level_count: ATLAS_MIP_LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let font_view = font_tex.create_view(&wgpu::TextureViewDescriptor::default());
        Self::new((shadow_tex, shadow_view), (lut_tex, lut_view), (rad_tex, rad_view), (font_tex, font_view))
    }

    pub const fn shadow_view(&self) -> &wgpu::TextureView { &self.shadow.1 }
    pub const fn lut_texture(&self) -> &wgpu::Texture { &self.lut.0 }
    pub const fn lut_view(&self) -> &wgpu::TextureView { &self.lut.1 }
    pub const fn radiance_texture(&self) -> &wgpu::Texture { &self.radiance.0 }
    pub const fn radiance_view(&self) -> &wgpu::TextureView { &self.radiance.1 }
    pub const fn font_sdf_view(&self) -> &wgpu::TextureView { &self.font_sdf.1 }

    pub fn upload_font_sdf(&self, queue: &wgpu::Queue, bytes: &[u8]) {
        SdfMipChain::from_atlas(bytes).visit_levels(ATLAS_MIP_LEVELS, |mip, w, h, texels| {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.font_sdf.0,
                    mip_level: mip,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                texels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * ATLAS_CHANNELS),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
        });
    }

    pub fn upload_lut(&self, queue: &wgpu::Queue, bytes: &[u8]) {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.lut.0,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(SKY_CUBE_FACE_DIM * 4),
                rows_per_image: Some(SKY_CUBE_FACE_DIM),
            },
            wgpu::Extent3d {
                width: SKY_CUBE_FACE_DIM,
                height: SKY_CUBE_FACE_DIM,
                depth_or_array_layers: SKY_CUBE_FACES,
            },
        );
    }

    pub fn upload_radiance(&self, queue: &wgpu::Queue, bytes: &[u8]) {
        let dim = RADIANCE_DIM as u32;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.radiance.0,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(dim * 4), rows_per_image: Some(dim) },
            wgpu::Extent3d { width: dim, height: dim, depth_or_array_layers: dim },
        );
    }
}

/// Aggregated GPU render targets and samplers (`4` private fields).
pub struct WgpuTargets {
    main_depth: DepthAttachment,
    shadow_lut: ShadowLutPair,
    monitors: MonitorTarget,
    samplers: (wgpu::Sampler, wgpu::Sampler, wgpu::Sampler),
}

impl WgpuTargets {
    pub const fn new(
        main_depth: DepthAttachment,
        shadow_lut: ShadowLutPair,
        monitors: MonitorTarget,
        samplers: (wgpu::Sampler, wgpu::Sampler, wgpu::Sampler),
    ) -> Self {
        Self { main_depth, shadow_lut, monitors, samplers }
    }

    pub fn allocate(
        device: &wgpu::Device,
        (width, height): (u32, u32),
        color_fmt: wgpu::TextureFormat,
        vram: &mut dyn VramAccount,
    ) -> Self {
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow_cmp_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let linear_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lut_linear_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let radiance_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("radiance_3d_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shadow_lut = ShadowLutPair::allocate(device, vram);
        let _ = &shadow_lut.shadow.0;
        Self::new(
            DepthAttachment::allocate(device, width, height, vram),
            shadow_lut,
            MonitorTarget::allocate(device, color_fmt, vram),
            (shadow_sampler, linear_sampler, radiance_sampler),
        )
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32, vram: &mut dyn VramAccount) {
        self.main_depth.resize_if_needed(device, width, height, vram);
        let _ = self.monitors.tile_depth_texture();
    }

    pub const fn main_depth(&self) -> &wgpu::TextureView { self.main_depth.view() }
    pub const fn main_scissor(&self, viewport: Option<[u32; 4]>) -> ScissorClip {
        self.main_depth.scissor_clip(viewport)
    }
    pub const fn shadow_lut(&self) -> &ShadowLutPair { &self.shadow_lut }
    pub const fn monitors(&self) -> &MonitorTarget { &self.monitors }
    pub const fn shadow_sampler(&self) -> &wgpu::Sampler { &self.samplers.0 }
    pub const fn linear_sampler(&self) -> &wgpu::Sampler { &self.samplers.1 }
    pub const fn radiance_sampler(&self) -> &wgpu::Sampler { &self.samplers.2 }
}
