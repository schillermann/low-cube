use std::collections::HashSet;
use std::sync::mpsc;
use std::thread;
use engine::QuadBatch;
use world::{CraftBlueprint, CraftIdentity};
use super::vessel_stage::HullSignature;

const ASYNC_PART_THRESHOLD: usize = 256;

/// Immutable hull-meshing job dispatched to the background worker thread (`3` fields).
struct HullMeshJob {
    id: CraftIdentity,
    sig: HullSignature,
    blueprint: CraftBlueprint,
}

impl HullMeshJob {
    const fn new(id: CraftIdentity, sig: HullSignature, blueprint: CraftBlueprint) -> Self {
        Self { id, sig, blueprint }
    }

    fn execute(self) -> HullMeshDone {
        let mut batch = QuadBatch::with_quad_capacity(self.blueprint.part_count() * 8);
        if self.sig.stationary() {
            self.blueprint.emit_stationary_hull(&mut batch);
        } else {
            self.blueprint.emit_local_hull(&mut batch);
        }
        HullMeshDone::new(self.id, self.sig, batch)
    }
}

/// Completed local-space hull `QuadBatch` returned from `HullMeshWorker` (`3` fields).
pub(super) struct HullMeshDone {
    id: CraftIdentity,
    sig: HullSignature,
    batch: QuadBatch,
}

impl HullMeshDone {
    const fn new(id: CraftIdentity, sig: HullSignature, batch: QuadBatch) -> Self {
        Self { id, sig, batch }
    }

    pub(super) fn into_parts(self) -> (CraftIdentity, HullSignature, QuadBatch) {
        (self.id, self.sig, self.batch)
    }
}

/// Stateless background thread offloading large station/ship hull meshing off the main thread (`3` fields).
pub(super) struct HullFoundry {
    tx: mpsc::Sender<HullMeshJob>,
    rx: mpsc::Receiver<HullMeshDone>,
    in_flight: HashSet<(CraftIdentity, HullSignature)>,
}

impl HullFoundry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        tx: mpsc::Sender<HullMeshJob>,
        rx: mpsc::Receiver<HullMeshDone>,
        in_flight: HashSet<(CraftIdentity, HullSignature)>,
    ) -> Self {
        Self { tx, rx, in_flight }
    }

    pub(super) fn spawned() -> Self {
        let (job_tx, job_rx) = mpsc::channel::<HullMeshJob>();
        let (res_tx, res_rx) = mpsc::channel::<HullMeshDone>();
        let _ = thread::Builder::new()
            .name(String::from("hull-mesh"))
            .spawn(move || {
                while let Ok(job) = job_rx.recv() {
                    if res_tx.send(job.execute()).is_err() {
                        break;
                    }
                }
            });
        Self::new(job_tx, res_rx, HashSet::new())
    }

    pub(super) fn drain_completed(&mut self, mut apply: impl FnMut(HullMeshDone)) {
        while let Ok(done) = self.rx.try_recv() {
            self.in_flight.remove(&(done.id, done.sig));
            apply(done);
        }
    }

    pub(super) fn dispatch(&mut self, id: CraftIdentity, sig: HullSignature, blueprint: &CraftBlueprint) {
        if self.in_flight.insert((id, sig)) {
            let _ = self.tx.send(HullMeshJob::new(id, sig, blueprint.clone()));
        }
    }
}

/// Hybrid synchronous/async hull mesh deck keeping `VesselStage` within 4 fields (`2` fields).
pub(super) struct HullMeshDeck {
    scratch: QuadBatch,
    foundry: HullFoundry,
}

impl HullMeshDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(scratch: QuadBatch, foundry: HullFoundry) -> Self {
        Self { scratch, foundry }
    }

    pub(super) fn spawned() -> Self {
        Self::new(QuadBatch::with_quad_capacity(1_024), HullFoundry::spawned())
    }

    pub(super) fn drain_completed(&mut self, apply: impl FnMut(HullMeshDone)) {
        self.foundry.drain_completed(apply);
    }

    pub(super) fn should_async(blueprint: &CraftBlueprint, already_cached: bool) -> bool {
        already_cached && blueprint.part_count() > ASYNC_PART_THRESHOLD
    }

    pub(super) fn dispatch_async(
        &mut self,
        id: CraftIdentity,
        sig: HullSignature,
        blueprint: &CraftBlueprint,
    ) {
        self.foundry.dispatch(id, sig, blueprint);
    }

    pub(super) fn build_sync(&mut self, sig: HullSignature, blueprint: &CraftBlueprint) -> &QuadBatch {
        self.scratch.clear();
        if sig.stationary() {
            blueprint.emit_stationary_hull(&mut self.scratch);
        } else {
            blueprint.emit_local_hull(&mut self.scratch);
        }
        &self.scratch
    }
}
