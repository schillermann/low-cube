use std::sync::mpsc;
use std::thread;
use glam::Vec3;
use crate::lighting::PointLightCluster;
use super::decorators::{DarkCavityField, OccludedLightField, SkyColumnField};
use super::{
    RadianceAnchor, RadianceField, VoxelOcclusion, RADIANCE_BYTES, RADIANCE_VOXELS,
};

/// Immutable snapshot of sky/vacuum properties passed to the background radiance thread (`2` fields).
#[derive(Clone, Copy)]
struct BakedMedium {
    sky_axis: Vec3,
    vacuum_ambient: bool,
}

impl BakedMedium {
    const fn new(sky_axis: Vec3, vacuum_ambient: bool) -> Self {
        Self { sky_axis, vacuum_ambient }
    }
}

impl VoxelOcclusion for BakedMedium {
    fn opaque_voxel(&self, _world_pos: Vec3) -> bool { false }
    fn sky_axis(&self) -> Vec3 { self.sky_axis }
    fn vacuum_ambient(&self) -> bool { self.vacuum_ambient }
}

/// Immutable radiance bake job dispatched from the main thread to `RadianceWorker` (`4` fields).
pub(super) struct RadianceBakeJob {
    anchor: RadianceAnchor,
    medium: BakedMedium,
    voxels: (Vec<bool>, Vec<bool>),
    payload: (PointLightCluster, u64, u64),
}

impl RadianceBakeJob {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        anchor: RadianceAnchor,
        sky_axis: Vec3,
        vacuum_ambient: bool,
        solid: Vec<bool>,
        overhead: Vec<bool>,
        lights: PointLightCluster,
        geometry_sig: u64,
        emitter_sig: u64,
    ) -> Self {
        Self {
            anchor,
            medium: BakedMedium::new(sky_axis, vacuum_ambient),
            voxels: (solid, overhead),
            payload: (lights, geometry_sig, emitter_sig),
        }
    }

    fn execute(self) -> RadianceBakeResult {
        let field = OccludedLightField::new(SkyColumnField::new(DarkCavityField::new()), &self.payload.0);
        let mut sky_alpha = vec![1u8; RADIANCE_VOXELS];
        field.bake_sky(&self.medium, &self.voxels.0, &self.voxels.1, &mut sky_alpha);
        let mut texels = vec![0u8; RADIANCE_BYTES];
        for (idx, &alpha) in sky_alpha.iter().enumerate() {
            texels[idx * 4 + 3] = alpha;
        }
        field.bake_emitters(self.anchor.origin(), &self.voxels.0, &mut texels);
        RadianceBakeResult::new(self.anchor, texels, self.payload.1, self.payload.2)
    }
}

/// Completed 3D radiance volume texel buffer returned asynchronously from `RadianceWorker` (`4` fields).
pub(super) struct RadianceBakeResult {
    anchor: RadianceAnchor,
    texels: Vec<u8>,
    geometry_sig: u64,
    emitter_sig: u64,
}

impl RadianceBakeResult {
    const fn new(anchor: RadianceAnchor, texels: Vec<u8>, geometry_sig: u64, emitter_sig: u64) -> Self {
        Self { anchor, texels, geometry_sig, emitter_sig }
    }

    pub(super) fn into_parts(self) -> (RadianceAnchor, Vec<u8>, u64, u64) {
        (self.anchor, self.texels, self.geometry_sig, self.emitter_sig)
    }
}

/// Stateless background thread executing `32³` radiance sky/emitter BFS off the main thread (`4` fields).
pub struct RadianceLoom {
    tx: mpsc::Sender<RadianceBakeJob>,
    rx: mpsc::Receiver<RadianceBakeResult>,
    in_flight: bool,
    last_world_rev: u64,
}

impl RadianceLoom {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        tx: mpsc::Sender<RadianceBakeJob>,
        rx: mpsc::Receiver<RadianceBakeResult>,
        in_flight: bool,
        last_world_rev: u64,
    ) -> Self {
        Self { tx, rx, in_flight, last_world_rev }
    }

    /// Secondary constructor spawning a single low-overhead daemon thread for radiance bakes.
    pub fn spawned() -> Self {
        let (job_tx, job_rx) = mpsc::channel::<RadianceBakeJob>();
        let (res_tx, res_rx) = mpsc::channel::<RadianceBakeResult>();
        let _ = thread::Builder::new()
            .name(String::from("radiance-bake"))
            .spawn(move || {
                while let Ok(mut job) = job_rx.recv() {
                    while let Ok(newer) = job_rx.try_recv() {
                        job = newer;
                    }
                    if res_tx.send(job.execute()).is_err() {
                        break;
                    }
                }
            });
        Self::new(job_tx, res_rx, false, 0)
    }

    pub(super) const fn busy(&self) -> bool {
        self.in_flight
    }

    pub(super) const fn world_rev_matches(&self, rev: u64) -> bool {
        self.last_world_rev == rev
    }

    pub(super) fn note_world_rev(&mut self, rev: u64) {
        self.last_world_rev = rev;
    }

    pub(super) fn poll_completed(&mut self) -> Option<RadianceBakeResult> {
        let mut latest = None;
        while let Ok(done) = self.rx.try_recv() {
            latest = Some(done);
            self.in_flight = false;
        }
        latest
    }

    pub(super) fn dispatch(&mut self, job: RadianceBakeJob) {
        if self.tx.send(job).is_ok() {
            self.in_flight = true;
        }
    }
}

impl super::RadianceVolume {
    pub(super) fn signatures_for(
        &self,
        viewer: Vec3,
        world_edit_rev: u64,
        occlusion: &dyn VoxelOcclusion,
        field: &dyn RadianceField,
    ) -> (RadianceAnchor, u64, u64) {
        let next_anchor = if self.anchor.within_deadzone(viewer) {
            self.anchor
        } else {
            RadianceAnchor::snapped(viewer)
        };
        let axis = occlusion.sky_axis();
        let axis_bits = ((axis.x * 4.0).round() as i64 as u64)
            ^ (((axis.y * 4.0).round() as i64 as u64).rotate_left(16))
            ^ (((axis.z * 4.0).round() as i64 as u64).rotate_left(32));
        let next_geo_sig = next_anchor
            .grid_hash()
            .wrapping_mul(0x517C_C1B7_2722_0A95)
            ^ world_edit_rev.rotate_left(7)
            ^ axis_bits
            ^ u64::from(occlusion.vacuum_ambient());
        (next_anchor, next_geo_sig, field.fingerprint())
    }

    /// Non-blocking radiance update offloading sky & emitter 3D BFS to `worker` during live flight.
    pub fn refresh_async(
        &mut self,
        viewer: Vec3,
        world_edit_rev: u64,
        occlusion: &dyn VoxelOcclusion,
        lights: &PointLightCluster,
        loom: &mut RadianceLoom,
    ) {
        if let Some(done) = loom.poll_completed() {
            let (anchor, texels, geo_sig, emit_sig) = done.into_parts();
            self.anchor = anchor;
            self.texels = texels;
            self.stamp.geometry_sig = geo_sig;
            self.stamp.emitter_sig = emit_sig;
            self.stamp.revision = self.stamp.revision.wrapping_add(1);
        }
        let field = OccludedLightField::new(SkyColumnField::new(DarkCavityField::new()), lights);
        let (next_anchor, next_geo_sig, next_emitter_sig) =
            self.signatures_for(viewer, world_edit_rev, occlusion, &field);
        let active = self.anchor.active();
        let geo_dirty = !active || next_geo_sig != self.stamp.geometry_sig;
        let emitter_dirty = geo_dirty || next_emitter_sig != self.stamp.emitter_sig;
        if !emitter_dirty {
            return;
        }
        if occlusion.vacuum_ambient() && lights.active_count() == 0 {
            loom.note_world_rev(world_edit_rev);
            self.anchor = next_anchor;
            for chunk in self.texels.chunks_exact_mut(4) {
                chunk[0] = 0;
                chunk[1] = 0;
                chunk[2] = 0;
                chunk[3] = 255;
            }
            self.stamp.geometry_sig = next_geo_sig;
            self.stamp.emitter_sig = next_emitter_sig;
            self.stamp.revision = self.stamp.revision.wrapping_add(1);
            return;
        }
        if !active || !loom.world_rev_matches(world_edit_rev) {
            loom.note_world_rev(world_edit_rev);
            self.refresh(viewer, world_edit_rev, occlusion, &field);
            return;
        }
        if loom.busy() {
            return;
        }
        if geo_dirty {
            self.scan.capture(next_anchor.origin(), world_edit_rev, occlusion);
        }
        loom.dispatch(RadianceBakeJob::new(
            next_anchor,
            occlusion.sky_axis(),
            occlusion.vacuum_ambient(),
            self.scan.solid().to_vec(),
            self.scan.overhead_clear().to_vec(),
            lights.clone(),
            next_geo_sig,
            next_emitter_sig,
        ));
    }
}
