use glam::Vec3;
use world::{
    Callsign, CosmicFrame, CraftBlueprint, CraftIdentity, CraftPose, PlanetaryWorld,
    SatchelManifest, SurvivorRecord, SurvivorWelcome, WorldFact,
};
use crate::chronicle_log::ChronicleStore;
use crate::chronicled_planet::FactJournal;
use crate::fleet_ledger::FleetLedger;
use crate::survivor_ledger::SurvivorStore;

/// Polymorphic local checkpoint state eliminating nullable `Option<(CosmicFrame, Vec3, SatchelManifest)>`.
#[derive(Clone, Copy, Debug)]
pub enum SurvivorDraft {
    Settled,
    Pending {
        frame: CosmicFrame,
        position: Vec3,
        manifest: SatchelManifest,
    },
}

/// Authoritative host survivor checkpoint persisted through `SurvivorStore` (`4` fields).
pub struct HostSurvivor {
    pubkey: [u8; 32],
    callsign: Callsign,
    welcome: SurvivorWelcome,
    draft: SurvivorDraft,
}

impl HostSurvivor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        pubkey: [u8; 32],
        callsign: Callsign,
        welcome: SurvivorWelcome,
        draft: SurvivorDraft,
    ) -> Self {
        Self { pubkey, callsign, welcome, draft }
    }

    pub const fn welcome(&self) -> SurvivorWelcome {
        self.welcome
    }

    pub fn stage(&mut self, frame: CosmicFrame, position: Vec3, manifest: SatchelManifest) {
        self.draft = SurvivorDraft::Pending { frame, position, manifest };
    }

    pub fn commit(&mut self, survivors: &mut dyn SurvivorStore, final_checkpoint: bool) {
        if let SurvivorDraft::Pending { frame, position, manifest } = self.draft {
            let record = SurvivorRecord::with_callsign(frame, position, manifest, self.callsign);
            survivors.commit(self.pubkey, record, final_checkpoint);
            self.welcome = SurvivorWelcome::Restored(record);
            self.draft = SurvivorDraft::Settled;
        }
    }
}

/// Authoritative persistence ledger owned by `SimKernel` (`3` fields).
pub struct KernelLedger {
    chronicle: Box<dyn ChronicleStore>,
    survivors: Box<dyn SurvivorStore>,
    fleet: FleetLedger,
}

impl KernelLedger {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        chronicle: Box<dyn ChronicleStore>,
        survivors: Box<dyn SurvivorStore>,
        fleet: FleetLedger,
    ) -> Self {
        Self { chronicle, survivors, fleet }
    }

    pub fn from_stores(
        chronicle: Box<dyn ChronicleStore>,
        survivors: Box<dyn SurvivorStore>,
    ) -> Self {
        let mut fleet = FleetLedger::empty();
        for idx in 0..(chronicle.total() as usize) {
            if let Some(WorldFact::CraftCommissioned { blueprint }) = chronicle.fact_at(idx) {
                let _ = fleet.register_blueprint(blueprint.clone());
            }
        }
        Self::new(chronicle, survivors, fleet)
    }

    pub fn admit_owner(&mut self, pubkey: [u8; 32]) -> SurvivorWelcome {
        self.survivors.admit_or_restore(pubkey)
    }

    pub fn chronicle_total(&self) -> u32 {
        self.chronicle.total()
    }

    pub fn fact_at(&self, index: usize) -> Option<&WorldFact> {
        self.chronicle.fact_at(index)
    }

    pub fn survivors_mut(&mut self) -> &mut dyn SurvivorStore {
        self.survivors.as_mut()
    }

    pub fn flush_disclosures(&mut self, world: &mut dyn PlanetaryWorld) {
        let mut disclosures = Vec::new();
        world.drain_disclosures(&mut disclosures);
        for (face, stratum) in disclosures {
            let fact = WorldFact::StratumDisclosed { face, stratum };
            self.chronicle.record(fact);
        }
    }

    pub fn flush_tick(&mut self) {
        self.chronicle.flush_tick();
    }

    pub fn park_by_id(&mut self, id: CraftIdentity, pose: CraftPose, world: &mut dyn PlanetaryWorld) -> bool {
        self.fleet.park_by_id(id, pose, world)
    }
}

impl FactJournal for KernelLedger {
    fn inscribe_fact(&mut self, fact: WorldFact) {
        self.chronicle.record(fact);
    }

    fn register_local_blueprint(&mut self, blueprint: CraftBlueprint) -> bool {
        self.fleet.register_blueprint(blueprint)
    }

    fn claim_local_helm(&mut self, craft: CraftIdentity, pilot_slot: u32) -> bool {
        self.fleet.claim_helm(craft, pilot_slot)
    }

    fn release_local_helm(&mut self, craft: CraftIdentity) {
        self.fleet.force_release(craft);
    }
}
