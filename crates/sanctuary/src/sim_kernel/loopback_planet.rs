use std::path::{Path, PathBuf};
use glam::Vec3;
use world::{
    Callsign, CelestialSystem, FactionOrigin, PilotCraft, PlanetaryWorld, SatchelManifest,
    SolarProportions,
};
use crate::admin_ward::SpawnBeacons;
use crate::chronicle_decorators::{CompactedChronicle, DiskVaultChronicle};
use crate::chronicle_log::ChronicleLog;
use crate::chronicled_planet::ChronicledPlanet;
use crate::seal::HandshakeIdentity;
use crate::snapshot_chronicle::SnapshottedChronicle;
use crate::survivor_ledger::{DiskVaultSurvivors, MemorySurvivors, ThrottledSurvivors};
use super::bus::{KernelBus, RingBus};
use super::clock::SimClock;
use super::ledger::{HostSurvivor, KernelLedger};
use super::SimKernel;

/// Zero-difference solitary `PlanetaryWorld` decorator routed through the unified `120 Hz` `SimKernel` + `RingBus` (`4` fields).
pub struct LoopbackPlanet {
    kernel: SimKernel,
    owner: HostSurvivor,
    piloted: PilotCraft,
    beacons: SpawnBeacons,
}

impl LoopbackPlanet {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        kernel: SimKernel,
        owner: HostSurvivor,
        piloted: PilotCraft,
        beacons: SpawnBeacons,
    ) -> Self {
        Self { kernel, owner, piloted, beacons }
    }

    /// Replays `<journal_path>` and `<journal_path>.survivors` onto a `120 Hz` `SimKernel` over a local zero-copy `RingBus`.
    pub fn open(
        journal_path: impl AsRef<Path>,
        callsign: Callsign,
        proportions: SolarProportions,
        starter_kit: SatchelManifest,
    ) -> std::io::Result<Self> {
        Self::open_for_faction(journal_path, callsign, proportions, starter_kit, FactionOrigin::Utn)
    }

    /// Replays `<journal_path>` anchored to `faction`'s immutable homeworld/station on a `120 Hz` `SimKernel`.
    pub fn open_for_faction(
        journal_path: impl AsRef<Path>,
        callsign: Callsign,
        proportions: SolarProportions,
        starter_kit: SatchelManifest,
        faction: FactionOrigin,
    ) -> std::io::Result<Self> {
        let journal = journal_path.as_ref().to_path_buf();
        if let Some(parent) = journal.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let host_key_path = PathBuf::from(format!("{}.host.key", journal.display()));
        let surv_path = PathBuf::from(format!("{}.survivors", journal.display()));
        let keys = HandshakeIdentity::load_or_create(&host_key_path);
        let bevel = (proportions.earth_half() * 0.125).clamp(0.5, 1.0);
        let mut world = CelestialSystem::heliosphere_for_faction(proportions, bevel, faction);
        let disk = DiskVaultChronicle::replay_and_open(
            &journal,
            CompactedChronicle::wrapping(ChronicleLog::empty()),
            world.as_mut(),
        )?;
        let chronicle = Box::new(SnapshottedChronicle::wrapping(disk));
        let survivors = Box::new(ThrottledSurvivors::wrapping(
            DiskVaultSurvivors::replay_and_open(surv_path, MemorySurvivors::with_starter(starter_kit))?,
        ));
        let mut ledger = KernelLedger::from_stores(chronicle, survivors);
        let welcome = ledger.admit_owner(keys.public_bytes());
        if let Some(rec) = welcome.restored_record() {
            world.anchor_to_frame(rec.frame(), rec.position());
        }
        let mut beacons = SpawnBeacons::empty();
        beacons.refresh_from(world.as_ref());
        let kernel = SimKernel::new(world, ledger, Box::new(RingBus::local_loopback()), SimClock::fixed_120hz());
        let owner = HostSurvivor::new(keys.public_bytes(), callsign, welcome);
        Ok(Self::new(kernel, owner, PilotCraft::Pedestrian, beacons))
    }

    /// Wraps an in-memory `PlanetaryWorld` in a `120 Hz` `SimKernel` over `bus` (used for ephemeral sessions & headless audits).
    pub fn over_bus(
        world: Box<dyn PlanetaryWorld>,
        callsign: Callsign,
        starter_kit: SatchelManifest,
        bus: Box<dyn KernelBus>,
    ) -> Self {
        let chronicle = Box::new(SnapshottedChronicle::wrapping(CompactedChronicle::wrapping(
            ChronicleLog::empty(),
        )));
        let survivors = Box::new(MemorySurvivors::with_starter(starter_kit));
        let mut ledger = KernelLedger::from_stores(chronicle, survivors);
        let pubkey = [0u8; 32];
        let welcome = ledger.admit_owner(pubkey);
        let mut beacons = SpawnBeacons::empty();
        beacons.refresh_from(world.as_ref());
        let kernel = SimKernel::new(world, ledger, bus, SimClock::fixed_120hz());
        let owner = HostSurvivor::new(pubkey, callsign, welcome);
        Self::new(kernel, owner, PilotCraft::Pedestrian, beacons)
    }

    /// Ephemeral solitary session routed through the exact same `120 Hz` `SimKernel` + zero-copy `RingBus`.
    pub fn ephemeral(
        world: Box<dyn PlanetaryWorld>,
        callsign: Callsign,
        starter_kit: SatchelManifest,
    ) -> Self {
        Self::over_bus(world, callsign, starter_kit, Box::new(RingBus::local_loopback()))
    }

    pub const fn ticks_elapsed(&self) -> u64 {
        self.kernel.ticks_elapsed()
    }

    pub(super) fn kernel(&self) -> &SimKernel {
        &self.kernel
    }

    pub fn kernel_mut(&mut self) -> &mut SimKernel {
        &mut self.kernel
    }

    pub(super) fn assigned_earth_beacon(&self) -> Option<Vec3> {
        self.beacons.primary_anchor()
    }

    pub(super) fn with_chronicled<R>(&mut self, op: impl FnOnce(&mut ChronicledPlanet<'_>) -> R) -> R {
        let out = self.kernel.enact_chronicled(op);
        self.beacons.refresh_from(self.kernel.world());
        out
    }

    pub(super) fn owner(&self) -> &HostSurvivor {
        &self.owner
    }

    pub(super) fn note_owner_checkpoint(&mut self, locus: world::SurvivorLocus, manifest: SatchelManifest) {
        self.owner.note_checkpoint(locus, manifest, self.kernel.ledger_mut().survivors_mut());
    }

    pub(super) fn seal_owner_checkpoint(&mut self, locus: world::SurvivorLocus, manifest: SatchelManifest) {
        self.owner.seal_checkpoint(locus, manifest, self.kernel.ledger_mut().survivors_mut());
    }

    pub(super) fn track_piloted(&mut self, craft: PilotCraft) {
        self.piloted = craft;
    }
}

impl Drop for LoopbackPlanet {
    fn drop(&mut self) {
        if let PilotCraft::Driving(driven) = self.piloted {
            let _ = self.kernel.park_registered_craft(driven.identity(), driven.pose());
        }
        self.owner.seal_latest(self.kernel.ledger_mut().survivors_mut());
        self.kernel.ledger_mut().survivors_mut().flush_tick();
        self.kernel.ledger_mut().flush_tick();
    }
}
