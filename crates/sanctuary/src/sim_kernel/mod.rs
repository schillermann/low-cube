mod blackbox;
mod bus;
mod clock;
mod facets;
mod ledger;
mod loopback_planet;

use world::{PlanetaryWorld, WorldFact};
use crate::chronicled_planet::{ChronicledPlanet, FactJournal as _};
use crate::envelope::SanctuaryEnvelope;

pub use self::blackbox::{BlackboxBus, BlackboxTape};
pub use self::bus::{KernelBus, RingBus};
pub use self::clock::{SimClock, SIM_KERNEL_DT, SIM_KERNEL_HZ};
pub(crate) use self::ledger::KernelLedger;
pub use self::loopback_planet::LoopbackPlanet;

/// Windowless `120 Hz` authoritative simulation kernel processing `SanctuaryEnvelope` streams over any `KernelBus` (`4` fields).
pub struct SimKernel {
    world: Box<dyn PlanetaryWorld>,
    ledger: KernelLedger,
    bus: Box<dyn KernelBus>,
    clock: SimClock,
}

impl SimKernel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        world: Box<dyn PlanetaryWorld>,
        ledger: KernelLedger,
        bus: Box<dyn KernelBus>,
        clock: SimClock,
    ) -> Self {
        Self { world, ledger, bus, clock }
    }

    pub fn world(&self) -> &dyn PlanetaryWorld {
        self.world.as_ref()
    }

    pub fn world_mut(&mut self) -> &mut dyn PlanetaryWorld {
        self.world.as_mut()
    }

    pub(super) fn ledger_mut(&mut self) -> &mut KernelLedger {
        &mut self.ledger
    }

    pub const fn ticks_elapsed(&self) -> u64 {
        self.clock.ticks_elapsed()
    }

    pub fn chronicle_total(&self) -> u32 {
        self.ledger.chronicle_total()
    }

    /// Enqueues an inbound `SanctuaryEnvelope` onto the `KernelBus` (zero-copy for local `RingBus`).
    pub fn submit(&mut self, envelope: SanctuaryEnvelope) {
        self.bus.push_inbound(envelope);
    }

    /// Drains outbound `SanctuaryEnvelope`s emitted by the kernel (`HostChronicle`, `HostPulse`).
    pub fn drain_outbound(&mut self, out: &mut Vec<SanctuaryEnvelope>) {
        self.bus.drain_outbound(out);
    }

    /// Processes all pending inbound envelopes immediately, enacting petitions onto the authoritative world.
    pub fn drain_inbound_now(&mut self) -> bool {
        if self.bus.pending_inbound() == 0 {
            return false;
        }
        let mut inbox = Vec::with_capacity(self.bus.pending_inbound());
        self.bus.drain_inbound(&mut inbox);
        let mut changed = false;
        let base_seq = self.ledger.chronicle_total();
        let mut enacted_facts = Vec::new();
        for envelope in inbox {
            if let SanctuaryEnvelope::GuestPetition { fact } = envelope {
                let mut decorated = ChronicledPlanet::new(self.world.as_mut(), &mut self.ledger);
                if fact.enact_on(&mut decorated) {
                    changed = true;
                    enacted_facts.push(fact);
                }
            }
        }
        self.ledger.flush_disclosures(self.world.as_mut());
        if !enacted_facts.is_empty() {
            self.bus.push_outbound(SanctuaryEnvelope::HostChronicle {
                base_seq,
                facts: enacted_facts,
            });
            self.ledger.flush_tick();
        }
        changed
    }

    /// Executes an interactive earthworks operation through `ChronicledPlanet` and mirrors new facts onto `KernelBus`.
    pub fn enact_chronicled<R>(&mut self, op: impl FnOnce(&mut ChronicledPlanet<'_>) -> R) -> R {
        let _ = self.drain_inbound_now();
        let before = self.ledger.chronicle_total();
        let out = {
            let mut decorated = ChronicledPlanet::new(self.world.as_mut(), &mut self.ledger);
            op(&mut decorated)
        };
        self.ledger.flush_disclosures(self.world.as_mut());
        let after = self.ledger.chronicle_total();
        if after > before {
            let mut facts = Vec::with_capacity((after - before) as usize);
            for seq in before..after {
                if let Some(fact) = self.ledger.fact_at(seq as usize) {
                    facts.push(fact.clone());
                }
            }
            if !facts.is_empty() {
                self.bus.push_outbound(SanctuaryEnvelope::HostChronicle {
                    base_seq: before,
                    facts,
                });
            }
            self.ledger.flush_tick();
        }
        out
    }

    /// Parks a registered vehicle by identity and records the resulting `HelmReleased` fact.
    pub fn park_registered_craft(&mut self, id: world::CraftIdentity, pose: world::CraftPose) -> bool {
        if self.ledger.park_by_id(id, pose, self.world.as_mut()) {
            let scoped = WorldFact::HelmReleased { craft: id, pose }
                .scoped_to(self.world.offworld_frame(pose.origin()));
            self.ledger.inscribe_fact(scoped);
            self.ledger.flush_tick();
            true
        } else {
            false
        }
    }

    /// Submits a `WorldFact` as a `SanctuaryEnvelope::GuestPetition` and immediately pumps the `KernelBus`.
    pub fn enact_fact(&mut self, fact: WorldFact) -> bool {
        self.bus.push_inbound(SanctuaryEnvelope::GuestPetition { fact });
        self.drain_inbound_now()
    }

    /// Advances the authoritative simulation in deterministic `120 Hz` fixed steps, draining `KernelBus` each tick.
    pub fn step(&mut self, dt: f32) -> bool {
        let mut changed = self.drain_inbound_now();
        let world = self.world.as_mut();
        let bus = self.bus.as_mut();
        let mut next_tick = self.clock.ticks_elapsed();
        let ran = self.clock.advance(dt, |fixed_dt| {
            next_tick = next_tick.wrapping_add(1);
            bus.advance_tick(next_tick);
            if world.step_surface(fixed_dt) {
                changed = true;
            }
        });
        if ran > 0 {
            self.ledger.flush_disclosures(self.world.as_mut());
            self.ledger.flush_tick();
        }
        changed || self.world.pending_slices()
    }

    /// Steps only the specified Earth climate zones and offworld bodies at `120 Hz`.
    pub fn step_zones(&mut self, dt: f32, earth_zone_mask: u8, active_bodies: &[world::BodyId]) -> bool {
        let mut changed = self.drain_inbound_now();
        let world = self.world.as_mut();
        let bus = self.bus.as_mut();
        let mut next_tick = self.clock.ticks_elapsed();
        let ran = self.clock.advance(dt, |fixed_dt| {
            next_tick = next_tick.wrapping_add(1);
            bus.advance_tick(next_tick);
            if world.step_active_zones(fixed_dt, earth_zone_mask, active_bodies) {
                changed = true;
            }
        });
        if ran > 0 {
            self.ledger.flush_disclosures(self.world.as_mut());
            self.ledger.flush_tick();
        }
        changed || self.world.pending_slices()
    }
}
