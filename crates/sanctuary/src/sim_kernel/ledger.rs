use world::{
    Callsign, CraftBlueprint, CraftIdentity, CraftPose, PlanetaryWorld, SatchelManifest,
    SurvivorLocus, SurvivorRecord, SurvivorWelcome, WorldFact,
};
use crate::chronicle_log::ChronicleStore;
use crate::chronicled_planet::FactJournal;
use crate::fleet_ledger::FleetLedger;
use crate::survivor_ledger::SurvivorStore;

/// Authoritative host survivor checkpoint persisted through `SurvivorStore` (`3` fields).
pub struct HostSurvivor {
    pubkey: [u8; 32],
    callsign: Callsign,
    welcome: SurvivorWelcome,
}

impl HostSurvivor {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pubkey: [u8; 32], callsign: Callsign, welcome: SurvivorWelcome) -> Self {
        Self { pubkey, callsign, welcome }
    }

    pub const fn welcome(&self) -> SurvivorWelcome {
        self.welcome
    }

    pub fn note_checkpoint(
        &mut self,
        locus: SurvivorLocus,
        manifest: SatchelManifest,
        survivors: &mut dyn SurvivorStore,
    ) {
        let record = SurvivorRecord::at_locus(locus, manifest, self.callsign);
        survivors.note(self.pubkey, record);
        self.welcome = SurvivorWelcome::Restored(record);
    }

    pub fn seal_checkpoint(
        &mut self,
        locus: SurvivorLocus,
        manifest: SatchelManifest,
        survivors: &mut dyn SurvivorStore,
    ) {
        let record = SurvivorRecord::at_locus(locus, manifest, self.callsign);
        survivors.seal(self.pubkey, record);
        self.welcome = SurvivorWelcome::Restored(record);
    }

    pub fn seal_latest(&mut self, survivors: &mut dyn SurvivorStore) {
        if let SurvivorWelcome::Restored(record) = self.welcome {
            survivors.seal(self.pubkey, record);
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
