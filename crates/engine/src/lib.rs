use glam::{Mat4, Vec3, Vec4};

mod atmosphere_lut;
mod camera_relative;
mod composite_mesh;
mod exposure;
mod glyph_atlas;
mod greedy_brick;
mod instanced_module;
mod lighting;
mod packed_quad;
mod patch_mesh;
mod power_profile;
mod quad_batch;
mod radiance_volume;
mod sector_mesh;
mod shadow_cast;
mod streaming_mesh;
mod upload_ring;
mod vram_ledger;
mod wgpu_backend;
mod wgsl;

#[cfg(test)]
mod hologram_tests;
#[cfg(test)]
mod tests;

pub use self::atmosphere_lut::{
    CubeFaceRay, CubemapAtlas, FrustumRayBasis, PacedCubemap, SkyCubeAtlas, SkyCubeCadence,
    SkyLutMedium, SkySightBasis, SKY_CUBE_FACES, SKY_CUBE_FACE_DIM, SKY_LUT_INTERVAL_SECS,
};
pub use self::camera_relative::{CameraAnchor, CameraRelativePass};
pub use self::composite_mesh::{CoarseMesh, CompositeMesh, PlanetaryMesh};
pub use self::exposure::{
    AdaptedVisor, BeamPhotometry, CavityPhotometry, ExposureAperture, GlowPhotometry,
    InstantAperture, OpticPhotometry, ReliefGlarePhotometry, ScenePhotometry, SolarPhotometry,
    VisorExposure,
};
pub use self::glyph_atlas::{
    GlyphAtlas, KerningAtlas, TrueTypeSdfAtlas, ATLAS_BYTES, SDF_BOX_EM_SPAN, SDF_GLOW_BASE,
};
pub use self::greedy_brick::{ArenaNeighbors, BrickNeighborhood, GreedyBrickQuads, VacantNeighbors};
pub use self::instanced_module::{
    ArchetypeSlice, InstancedModuleStage, ModuleArchetypeBank, ModuleInstance, ModuleVertex,
    MAX_ARCHETYPE_TRIANGLES,
};
pub use self::lighting::{
    HoloAuraTarget, LuminanceHarvestTarget, PointLightCluster, PointLightEntry, SpotlightBeam,
    SunShadowCascade, MAX_POINT_LIGHTS, SUN_SHADOW_MAP_DIM,
};
pub use self::packed_quad::{FreeQuad, PackedQuad, Rgb565Swatch};
pub use self::patch_mesh::{SlotPair, UploadedPatchMesh};
pub use self::power_profile::GpuPowerProfile;
pub use self::quad_batch::{AxisQuadPack, DistinctCornerPack, QuadBatch, QuadPacking};
pub use self::radiance_volume::{
    AirNeighborhoodProbe, DarkCavityField, OccludedLightField, RadianceAnchor, RadianceField,
    RadianceLoom, RadianceProbe, RadianceVolume, SkyColumnField, VoxelOcclusion, VoxelProbe,
    RADIANCE_BYTES,
    RADIANCE_DIM, RADIANCE_SPAN, RADIANCE_STEP,
};
pub use self::sector_mesh::SectorGridMesh;
pub use self::shadow_cast::{NocturnalLampCast, ShadowCast, ShadowDispatch, SunShadowCast};
pub use self::streaming_mesh::StreamingMesh;
pub use self::upload_ring::{
    BufferSlot, PriorityUploadRing, StagingTarget, UploadBudgetRing, UploadRing,
    INTERACTIVE_URGENT_CAP_BYTES, PCIE_FRAME_UPLOAD_CAP_BYTES,
};
pub use self::vram_ledger::{
    StrictVramGuard, VramAccount, VramLedger, THINKPAD_VRAM_BUDGET_BYTES,
};
pub use self::wgpu_backend::{
    FirmamentUniform, PassDraft, WgpuStage, MONITOR_TILE_H, MONITOR_TILE_W,
};
pub use self::wgsl::{
    EmbeddedWgsl, FlatGlowWgsl, RadianceOpticsWgsl, WgslProgram, FIRMAMENT_LUT_WGSL,
    FREE_QUAD_WGSL, MODULE_INSTANCE_WGSL, MONITOR_BLIT_WGSL, PACKED_QUAD_WGSL,
    RADIANCE_OPTICS_WGSL,
};

/// Alpha & depth state selector for `FramePass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendPassMode {
    OpaqueDepth,
    TranslucentPlume,
    OverlayHud,
}

/// Polymorphic render-pass scissor mask eliminating nullable `Option<[u32; 4]>` clip states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScissorMask {
    Unrestricted,
    Bounded([u32; 4]),
}

impl ScissorMask {
    pub const fn bounded(self) -> bool {
        matches!(self, Self::Bounded(_))
    }
}

/// Focused contract reclaiming released GPU storage-buffer slots.
pub trait SlotReclamation {
    fn reclaim_slot(&mut self, slot: BufferSlot);
}

/// Focused contract atomically double-buffer-swapping existing GPU patch slots without exposing raw buffers.
pub trait SlotExchange {
    fn swap_slots(&mut self, prior: (BufferSlot, BufferSlot)) -> Box<dyn Mesh>;
}

/// Pure-OOP command target for `wgpu` and headless rendering passes (`0` raw driver handles exposed).
pub trait FramePass {
    fn clear_sky(&mut self, sky_rgba: Vec4);
    fn clear_depth_layer(&mut self);
    fn bind_camera(&mut self, view_proj: Mat4, light_dir: Vec3);
    fn apply_model(&mut self, model: Mat4);
    fn select_blend(&mut self, mode: BlendPassMode);
    fn restrict_scissor(&mut self, _mask: ScissorMask) {}
    fn upload_sky_lut(&mut self, rgba8_texels: &[u8]);
    fn draw_sky_lut(&mut self, uniform: FirmamentUniform);
    fn draw_packed_quads(&mut self, slot: BufferSlot, quad_count: u32, patch_origin: [f32; 4]);
    fn draw_free_quads(&mut self, slot: BufferSlot, quad_count: u32);
    fn stream_quads(&mut self, batch: &QuadBatch);
    fn draw_module_instances(&mut self, instances: &[ModuleInstance]);
}

/// Interface for GPU-renderable mesh objects (`8-Byte` `PackedQuad`s, `ModuleInstance`s, sectors, and streams).
pub trait Mesh {
    fn draw(&self, pass: &mut dyn FramePass);
    fn release(&self, _reclaim: &mut dyn SlotReclamation) {}
    fn replace_with(&self, _exchange: &mut dyn SlotExchange) -> Option<Box<dyn Mesh>> {
        None
    }
    fn patch_at(&self, _slot: usize) -> Option<&dyn Mesh> {
        None
    }
    fn store_patch(&mut self, _slot: usize, _patch: Box<dyn Mesh>) {}
}

/// Interface for scene rendering pipelines (`32×32×6` Paced Sky-Cubemap + `1024²` Sun Shadow + `8-Byte` Quads).
pub trait GraphicPipeline {
    fn sync_ephemeris(
        &self,
        _planet_cubes: &[[f32; 4]; 8],
        _eclipse_occluder: [f32; 4],
        _atmo_shell: [[f32; 4]; 4],
    ) {
    }

    fn render(&self, pass: &mut dyn FramePass, mesh: &dyn Mesh, view_proj: &Mat4);

    fn render_monitor(&self, pass: &mut dyn FramePass, mesh: &dyn Mesh, view_proj: &Mat4) {
        self.render(pass, mesh, view_proj);
    }
}
