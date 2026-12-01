use crate::patch_mesh::{SlotPair, UploadedPatchMesh};
use crate::quad_batch::QuadBatch;
use crate::upload_ring::{BufferSlot, PriorityUploadRing, StagingTarget, UploadRing};
use crate::vram_ledger::VramAccount;
use super::frame_belt::{DynamicFrameBelt, ModuleGpuBank};
use super::layouts::SceneBindLayouts;

/// Owned GPU storage slice paired with its bind group, VRAM size, and exact quad count (`4` private fields).
struct GpuSlice {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    byte_len: u64,
    quad_count: u32,
}

impl GpuSlice {
    fn allocate(
        device: &wgpu::Device,
        patch_frames: &wgpu::Buffer,
        layouts: &SceneBindLayouts,
        vram: &mut dyn VramAccount,
        byte_len: usize,
        quad_count: u32,
    ) -> Self {
        let size = (byte_len.max(16) as u64 + 15) & !15;
        vram.credit_allocation(size);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("quad_patch_ssbo"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("quad_patch_bg"),
            layout: layouts.patch(),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: patch_frames.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: buffer.as_entire_binding() },
            ],
        });
        Self { buffer, bind_group, byte_len: size, quad_count }
    }

    fn destroy(self, vram: &mut dyn VramAccount) {
        vram.debit_release(self.byte_len);
        self.buffer.destroy();
    }
}

/// Polymorphic slot lifecycle guaranteeing atomic double-buffered swaps without ever drawing zeroed buffers.
enum StorageSlotEntry {
    Vacant,
    Priming(GpuSlice),
    Resident(GpuSlice),
    Swapping { live: GpuSlice, staging: GpuSlice },
}

impl StorageSlotEntry {
    fn active_binding(&self) -> Option<(&wgpu::BindGroup, u32)> {
        match self {
            Self::Resident(slice) | Self::Swapping { live: slice, .. } => Some((&slice.bind_group, slice.quad_count)),
            Self::Vacant | Self::Priming(_) => None,
        }
    }

    fn staging_buffer(&self) -> Option<&wgpu::Buffer> {
        match self {
            Self::Priming(slice) | Self::Swapping { staging: slice, .. } => Some(&slice.buffer),
            Self::Vacant | Self::Resident(_) => None,
        }
    }

    fn seal(&mut self, vram: &mut dyn VramAccount) {
        let prev = core::mem::replace(self, Self::Vacant);
        *self = match prev {
            Self::Priming(slice) => Self::Resident(slice),
            Self::Swapping { live, staging } => {
                live.destroy(vram);
                Self::Resident(staging)
            }
            other => other,
        };
    }

    fn retire(self, vram: &mut dyn VramAccount) {
        match self {
            Self::Vacant => {}
            Self::Priming(s) | Self::Resident(s) => s.destroy(vram),
            Self::Swapping { live, staging } => {
                live.destroy(vram);
                staging.destroy(vram);
            }
        }
    }
}

/// Upload lane selector dispatching background streaming vs interactive live edits onto `PriorityUploadRing`.
#[derive(Clone, Copy)]
enum UploadLane {
    Background,
    Interactive,
}

impl UploadLane {
    fn dispatch(self, ring: &mut PriorityUploadRing, slot: BufferSlot, bytes: &[u8], staging: &mut dyn StagingTarget) {
        let _ = match self {
            Self::Background => ring.submit(slot, 0, bytes, staging),
            Self::Interactive => ring.submit_interactive(slot, bytes, staging),
        };
    }
}

/// Queue-backed `StagingTarget` executing throttled `<= 1.5 MB/Frame` writes and atomic slot promotion (`3` fields).
struct QueueStaging<'a> {
    queue: &'a wgpu::Queue,
    slots: &'a mut [StorageSlotEntry],
    vram: &'a mut dyn VramAccount,
}

impl StagingTarget for QueueStaging<'_> {
    fn write_chunk(&mut self, slot: BufferSlot, byte_offset: u64, payload: &[u8]) {
        if let Some(buf) = self.slots.get(slot.index()).and_then(StorageSlotEntry::staging_buffer) {
            self.queue.write_buffer(buf, byte_offset, payload);
        }
    }

    fn seal_slot(&mut self, slot: BufferSlot) {
        if let Some(entry) = self.slots.get_mut(slot.index()) {
            entry.seal(self.vram);
        }
    }
}

/// GPU storage-buffer arena enforcing `PriorityUploadRing` (`<= 1.5 MB/Frame`), atomic swaps, and `VramAccount` (`4` fields).
pub struct WgpuBufferArena {
    slots: Vec<StorageSlotEntry>,
    free_indices: Vec<u32>,
    upload_ring: PriorityUploadRing,
    belt_and_modules: (DynamicFrameBelt, ModuleGpuBank),
}

impl WgpuBufferArena {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(
        slots: Vec<StorageSlotEntry>,
        free_indices: Vec<u32>,
        upload_ring: PriorityUploadRing,
        belt_and_modules: (DynamicFrameBelt, ModuleGpuBank),
    ) -> Self {
        Self { slots, free_indices, upload_ring, belt_and_modules }
    }

    pub fn allocate(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layouts: &SceneBindLayouts,
        vram: &mut dyn VramAccount,
    ) -> Self {
        let mut slots = Vec::with_capacity(256);
        slots.push(StorageSlotEntry::Vacant);
        let belt = DynamicFrameBelt::allocate(device, layouts, vram);
        let bank = ModuleGpuBank::upload(device, queue, vram);
        Self::new(slots, Vec::new(), PriorityUploadRing::thinkpad(), (belt, bank))
    }

    pub fn begin_frame(&mut self, queue: &wgpu::Queue, vram: &mut dyn VramAccount) {
        let mut staging = QueueStaging { queue, slots: &mut self.slots, vram };
        let _ = self.upload_ring.begin_frame(&mut staging);
    }

    pub fn upload_patch(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layouts: &SceneBindLayouts,
        vram: &mut dyn VramAccount,
        batch: &QuadBatch,
    ) -> UploadedPatchMesh {
        let pk_count = batch.packed_slice().len() as u32;
        let fr_count = batch.free_slice().len() as u32;
        let pk_slot = if pk_count > 0 {
            self.allocate_priming_slot((device, queue, layouts), vram, (batch.packed_bytes(), pk_count), UploadLane::Background)
        } else {
            BufferSlot::new(0)
        };
        let fr_slot = if fr_count > 0 {
            self.allocate_priming_slot((device, queue, layouts), vram, (batch.free_bytes(), fr_count), UploadLane::Background)
        } else {
            BufferSlot::new(0)
        };
        UploadedPatchMesh::new(SlotPair::new((pk_slot, pk_count), (fr_slot, fr_count)), batch.patch_origin())
    }

    /// Atomically double-buffer-swaps `prior` slots so live geometry stays visible until the new bytes finish uploading.
    pub fn swap_patch(
        &mut self,
        prior: (BufferSlot, BufferSlot),
        gpu: (&wgpu::Device, &wgpu::Queue, &SceneBindLayouts),
        vram: &mut dyn VramAccount,
        batch: &QuadBatch,
    ) -> UploadedPatchMesh {
        let pk_count = batch.packed_slice().len() as u32;
        let fr_count = batch.free_slice().len() as u32;
        let pk_slot = self.swap_single_slot(prior.0, gpu, vram, (batch.packed_bytes(), pk_count));
        let fr_slot = self.swap_single_slot(prior.1, gpu, vram, (batch.free_bytes(), fr_count));
        UploadedPatchMesh::new(SlotPair::new((pk_slot, pk_count), (fr_slot, fr_count)), batch.patch_origin())
    }

    fn swap_single_slot(
        &mut self,
        prior: BufferSlot,
        (device, queue, layouts): (&wgpu::Device, &wgpu::Queue, &SceneBindLayouts),
        vram: &mut dyn VramAccount,
        (bytes, quad_count): (&[u8], u32),
    ) -> BufferSlot {
        if quad_count == 0 {
            self.reclaim(prior, vram);
            return BufferSlot::new(0);
        }
        let idx = prior.index();
        if idx == 0 || idx >= self.slots.len() || matches!(self.slots[idx], StorageSlotEntry::Vacant) {
            return self.allocate_priming_slot((device, queue, layouts), vram, (bytes, quad_count), UploadLane::Interactive);
        }
        self.upload_ring.cancel_slot(prior);
        let next_slice = GpuSlice::allocate(device, self.belt_and_modules.0.patch_frames(), layouts, vram, bytes.len(), quad_count);
        let old = core::mem::replace(&mut self.slots[idx], StorageSlotEntry::Vacant);
        self.slots[idx] = match old {
            StorageSlotEntry::Resident(live) => StorageSlotEntry::Swapping { live, staging: next_slice },
            StorageSlotEntry::Swapping { live, staging } => {
                staging.destroy(vram);
                StorageSlotEntry::Swapping { live, staging: next_slice }
            }
            StorageSlotEntry::Priming(old_priming) => {
                old_priming.destroy(vram);
                StorageSlotEntry::Priming(next_slice)
            }
            StorageSlotEntry::Vacant => StorageSlotEntry::Priming(next_slice),
        };
        let mut staging = QueueStaging { queue, slots: &mut self.slots, vram };
        UploadLane::Interactive.dispatch(&mut self.upload_ring, prior, bytes, &mut staging);
        prior
    }

    fn allocate_priming_slot(
        &mut self,
        (device, queue, layouts): (&wgpu::Device, &wgpu::Queue, &SceneBindLayouts),
        vram: &mut dyn VramAccount,
        (bytes, quad_count): (&[u8], u32),
        lane: UploadLane,
    ) -> BufferSlot {
        let slice = GpuSlice::allocate(device, self.belt_and_modules.0.patch_frames(), layouts, vram, bytes.len(), quad_count);
        let slot = self.insert_priming(slice);
        let mut staging = QueueStaging { queue, slots: &mut self.slots, vram };
        lane.dispatch(&mut self.upload_ring, slot, bytes, &mut staging);
        slot
    }

    fn insert_priming(&mut self, slice: GpuSlice) -> BufferSlot {
        if let Some(idx) = self.free_indices.pop() {
            self.slots[idx as usize] = StorageSlotEntry::Priming(slice);
            BufferSlot::new(idx)
        } else {
            let idx = self.slots.len() as u32;
            self.slots.push(StorageSlotEntry::Priming(slice));
            BufferSlot::new(idx)
        }
    }

    pub fn reclaim(&mut self, slot: BufferSlot, vram: &mut dyn VramAccount) {
        let idx = slot.index();
        if idx == 0 || idx >= self.slots.len() {
            return;
        }
        self.upload_ring.cancel_slot(slot);
        let prior = core::mem::replace(&mut self.slots[idx], StorageSlotEntry::Vacant);
        if !matches!(prior, StorageSlotEntry::Vacant) {
            prior.retire(vram);
            self.free_indices.push(idx as u32);
        }
    }

    pub fn active_binding(&self, slot: BufferSlot) -> Option<(&wgpu::BindGroup, u32)> {
        self.slots.get(slot.index()).and_then(StorageSlotEntry::active_binding)
    }

    pub const fn belt(&self) -> &DynamicFrameBelt { &self.belt_and_modules.0 }
    pub const fn modules(&self) -> &ModuleGpuBank { &self.belt_and_modules.1 }
}
