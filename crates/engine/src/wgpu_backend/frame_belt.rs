use crate::instanced_module::{ArchetypeSlice, ModuleArchetypeBank, ModuleInstance};
use crate::packed_quad::{FreeQuad, PackedQuad};
use crate::vram_ledger::VramAccount;
use super::layouts::SceneBindLayouts;
use super::uniforms::PatchFrameUniform;

pub(super) const MAX_PATCH_DRAWS: usize = 16_384;
pub(super) const STREAM_PACKED_CAP: usize = 32_768;
pub(super) const STREAM_FREE_CAP: usize = 16_384;
pub(super) const STREAM_MODULE_CAP: usize = 2_048;

/// Persistent per-frame storage-buffer patch transforms and dynamic quad/module streams (`4` private fields).
pub struct DynamicFrameBelt {
    patch_frames: wgpu::Buffer,
    packed_stream: (wgpu::Buffer, wgpu::BindGroup),
    free_stream: (wgpu::Buffer, wgpu::BindGroup),
    module_instances: wgpu::Buffer,
}

impl DynamicFrameBelt {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        patch_frames: wgpu::Buffer,
        packed_stream: (wgpu::Buffer, wgpu::BindGroup),
        free_stream: (wgpu::Buffer, wgpu::BindGroup),
        module_instances: wgpu::Buffer,
    ) -> Self {
        Self { patch_frames, packed_stream, free_stream, module_instances }
    }

    pub fn allocate(device: &wgpu::Device, layouts: &SceneBindLayouts, vram: &mut dyn VramAccount) -> Self {
        let pf_bytes = (MAX_PATCH_DRAWS * core::mem::size_of::<PatchFrameUniform>()) as u64;
        let pk_bytes = (STREAM_PACKED_CAP * core::mem::size_of::<PackedQuad>()) as u64;
        let fr_bytes = (STREAM_FREE_CAP * core::mem::size_of::<FreeQuad>()) as u64;
        let mi_bytes = (STREAM_MODULE_CAP * core::mem::size_of::<ModuleInstance>()) as u64;
        vram.credit_allocation(pf_bytes + pk_bytes + fr_bytes + mi_bytes);

        let patch_frames = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("patch_frame_storage_belt"),
            size: pf_bytes,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mk_stream = |label: &str, size: u64| {
            let buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: layouts.patch(),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: patch_frames.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: buf.as_entire_binding() },
                ],
            });
            (buf, bg)
        };
        let module_instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("module_instance_belt"),
            size: mi_bytes,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pk_stream = mk_stream("packed_stream", pk_bytes);
        let fr_stream = mk_stream("free_stream", fr_bytes);
        Self::new(patch_frames, pk_stream, fr_stream, module_instances)
    }

    pub const fn patch_frames(&self) -> &wgpu::Buffer { &self.patch_frames }
    pub const fn packed_stream(&self) -> &(wgpu::Buffer, wgpu::BindGroup) { &self.packed_stream }
    pub const fn free_stream(&self) -> &(wgpu::Buffer, wgpu::BindGroup) { &self.free_stream }
    pub const fn module_instances(&self) -> &wgpu::Buffer { &self.module_instances }
}

/// Shared GPU vertex/index bank for all `11` `< 150`-triangle `SpaceModule` archetypes (`3` private fields).
pub struct ModuleGpuBank {
    vertex_buf: wgpu::Buffer,
    index_buf: wgpu::Buffer,
    slices: [ArchetypeSlice; 11],
}

impl ModuleGpuBank {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(vertex_buf: wgpu::Buffer, index_buf: wgpu::Buffer, slices: [ArchetypeSlice; 11]) -> Self {
        Self { vertex_buf, index_buf, slices }
    }

    pub fn upload(device: &wgpu::Device, queue: &wgpu::Queue, vram: &mut dyn VramAccount) -> Self {
        let cpu = ModuleArchetypeBank::assembled();
        let vb_bytes = cpu.vertex_bytes();
        let ib_bytes = cpu.index_bytes();
        let ib_padded = (ib_bytes.len() + 3) & !3;
        vram.credit_allocation((vb_bytes.len() + ib_padded) as u64);

        let vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("module_archetype_vb"),
            size: vb_bytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vertex_buf, 0, vb_bytes);

        let mut ib_vec = ib_bytes.to_vec();
        ib_vec.resize(ib_padded, 0);
        let index_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("module_archetype_ib"),
            size: ib_padded as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&index_buf, 0, &ib_vec);

        let mut slices = [ArchetypeSlice::new(0, 0, 0); 11];
        for (i, slot) in slices.iter_mut().enumerate() {
            if let Some(m) = voxel_prism::SpaceModule::from_code((i as u8) + 1) {
                *slot = cpu.slice_for(m);
            }
        }
        Self::new(vertex_buf, index_buf, slices)
    }

    pub const fn vertex_buf(&self) -> &wgpu::Buffer { &self.vertex_buf }
    pub const fn index_buf(&self) -> &wgpu::Buffer { &self.index_buf }
    pub const fn slice_at(&self, code_minus_1: usize) -> ArchetypeSlice { self.slices[code_minus_1] }
}
