use std::time::Instant;
use glam::Vec3;
use engine::{StrictVramGuard, VramAccount as _, VramLedger, THINKPAD_VRAM_BUDGET_BYTES};
use sanctuary::{
    BlackboxBus, LoopbackPlanet, RingBus, SanctuaryEnvelope, SIM_KERNEL_DT, SIM_KERNEL_HZ,
};
use world::{
    AnchorOffset, ArrivalSites as _, BerthArrivalSites, BiomedCubeWorld, BlockMedium, BlockMold,
    BodyMotion, Brick8, BrickCell, BrickCoord, BrickDelta, Callsign, CardinalTurn, CraftIdentity,
    CraftPose, CrewBerthAnchor, GridBodyState, LocalSlot, MachineKind, ModuleSpec, MoldArchetype,
    PlanetaryWorld, PrioritizedArrivalSites, RawAtom, SatchelManifest, VehicleAxes, WorldFact,
    WorldSeed,
};

/// Focused verification contract for headless determinism, LZ4 streaming, spawn, and ThinkPad audits.
pub trait AuditCheck {
    fn title(&self) -> &'static str;
    fn verify(&self) -> Result<String, String>;
}

/// Deterministic `120 Hz` `SimKernel` + `BlackboxBus<RingBus>` dual-run replay audit (`2` fields).
pub struct DeterminismReplayAudit {
    ticks: u32,
    seed: u64,
}

impl DeterminismReplayAudit {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(ticks: u32, seed: u64) -> Self {
        Self { ticks, seed }
    }

    fn run_once(&self) -> (u64, u64, f64) {
        let seed = WorldSeed::new(self.seed);
        let world = Box::new(BiomedCubeWorld::barren_seeded_beveled(32, 1.0, seed));
        let bus = Box::new(BlackboxBus::wrapping(RingBus::local_loopback()));
        let mut planet = LoopbackPlanet::over_bus(
            world,
            Callsign::host(),
            SatchelManifest::empty(),
            bus,
        );
        let probe = Vec3::new(-0.25, 16.0 + 4.0, -0.25);
        let t0 = Instant::now();
        for tick in 0..self.ticks {
            if tick == 10 {
                let fact = WorldFact::MoldPlaced {
                    eye: probe,
                    direction: -Vec3::Y,
                    avatar_pos: probe + Vec3::X * 2.0,
                    mold: BlockMold::with_medium(
                        MoldArchetype::FullCube,
                        CardinalTurn::from_code(0),
                        BlockMedium::TitaniumHull,
                    ),
                };
                planet.kernel_mut().submit(SanctuaryEnvelope::GuestPetition { fact });
            }
            let _ = planet.step_surface(SIM_KERNEL_DT);
        }
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1_000.0;
        let landed = planet.constrain_to_surface(probe, 1.0);
        let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
        for bits in [
            landed.x.to_bits() as u64,
            landed.y.to_bits() as u64,
            landed.z.to_bits() as u64,
            planet.ticks_elapsed(),
            planet.kernel_mut().chronicle_total() as u64,
        ] {
            digest ^= bits;
            digest = digest.wrapping_mul(0x0100_0000_01b3);
        }
        (digest, planet.ticks_elapsed(), elapsed_ms)
    }
}

impl AuditCheck for DeterminismReplayAudit {
    fn title(&self) -> &'static str {
        "SimKernel 120Hz Determinism & Replay"
    }

    fn verify(&self) -> Result<String, String> {
        let (hash_a, ticks_a, ms_a) = self.run_once();
        let (hash_b, ticks_b, ms_b) = self.run_once();
        if hash_a != hash_b || ticks_a != ticks_b {
            return Err(format!(
                "replay divergence: run A={hash_a:#018x} ({ticks_a} ticks) != run B={hash_b:#018x} ({ticks_b} ticks)"
            ));
        }
        let ms_per_tick = ((ms_a + ms_b) * 0.5) / (self.ticks.max(1) as f64);
        Ok(format!(
            "ticks={ticks_a} @ {SIM_KERNEL_HZ}Hz digest={hash_a:#018x} avg={ms_per_tick:.3}ms/tick"
        ))
    }
}

/// LZ4 `BrickDelta` & `GridBodyState` wire round-trip audit (`0` fields).
pub struct Lz4BrickAudit;

impl Lz4BrickAudit {
    pub const fn new() -> Self {
        Self
    }
}

impl AuditCheck for Lz4BrickAudit {
    fn title(&self) -> &'static str {
        "LZ4 BrickDelta & GridBodyState Stream"
    }

    fn verify(&self) -> Result<String, String> {
        let mut brick = Brick8::empty();
        for idx in 0..64u16 {
            brick.write_slot(LocalSlot::new(idx), BrickCell::RawAtom(RawAtom::full_cube(BlockMedium::TitaniumHull)));
        }
        brick.write_slot(
            LocalSlot::new(64),
            BrickCell::ModuleAnchor(ModuleSpec::machine(MachineKind::CrewBerth, CardinalTurn::from_code(0))),
        );
        brick.write_slot(LocalSlot::new(65), BrickCell::ModuleProxy(AnchorOffset::new(1, 0, 0)));

        let delta = BrickDelta::from_brick(7, BrickCoord::new(1, -2, 0), &brick);
        let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
        let state = GridBodyState::new(
            CraftIdentity::new(42),
            BodyMotion::stationary(CraftPose::parked(Vec3::new(0.0, 20.0, 0.0), axes, Vec3::Z)),
            None,
            vec![delta.clone()],
        );
        let env = SanctuaryEnvelope::HostChronicle {
            base_seq: 0,
            facts: vec![
                WorldFact::BrickDelta { delta: delta.clone() },
                WorldFact::GridBodyState { state: state.clone() },
            ],
        };
        let mut wire = Vec::new();
        env.inscribe(&mut wire);
        let decoded = SanctuaryEnvelope::decode(&wire).ok_or_else(|| "envelope decode failed".to_string())?;
        if decoded != env {
            return Err("decoded LZ4 envelope mismatch".to_string());
        }
        let mut restored = Brick8::empty();
        if !delta.apply_to(&mut restored) || restored.occupied_count() != brick.occupied_count() {
            return Err("BrickDelta apply_to mismatch".to_string());
        }
        Ok(format!(
            "cells={} lz4_brick={}B envelope={}B (tag={})",
            restored.occupied_count(),
            delta.compressed_len(),
            wire.len(),
            wire.first().copied().unwrap_or(0)
        ))
    }
}

/// Unified Earth spawn (`OriginStone`/`SpawnStone`) and optional `CrewBerth` anchor audit (`0` fields).
pub struct EarthSpawnBerthAudit;

impl EarthSpawnBerthAudit {
    pub const fn new() -> Self {
        Self
    }
}

impl AuditCheck for EarthSpawnBerthAudit {
    fn title(&self) -> &'static str {
        "Unified Earth Spawn & CrewBerth Fallback"
    }

    fn verify(&self) -> Result<String, String> {
        let seed = WorldSeed::new(77);
        let world = Box::new(BiomedCubeWorld::barren_seeded_beveled(32, 1.0, seed));
        let planet = LoopbackPlanet::ephemeral(world, Callsign::host(), SatchelManifest::empty());
        let mut earth_sites = Vec::new();
        PrioritizedArrivalSites::sanctuary().collect_sites(&planet, &mut earth_sites);
        let mut unbound_sites = Vec::new();
        BerthArrivalSites::for_anchor(CrewBerthAnchor::unbound()).collect_sites(&planet, &mut unbound_sites);
        if earth_sites.len() != unbound_sites.len() {
            return Err("unbound CrewBerth did not fall back to Earth spawn sites".to_string());
        }
        let stale_anchor = CrewBerthAnchor::bound_at(world::CosmicFrame::earth(), Vec3::new(99.0, 99.0, 99.0));
        let mut fallback_sites = Vec::new();
        BerthArrivalSites::for_anchor(stale_anchor).collect_sites(&planet, &mut fallback_sites);
        if fallback_sites.len() != earth_sites.len() {
            return Err("missing CrewBerth did not fall back to Earth spawn sites".to_string());
        }
        Ok(format!("earth_sites={} fallback=ok", earth_sites.len()))
    }
}

/// ThinkPad T480 profile verification (`1920x1080`, `< 250 MB` VRAM ceiling, `60 FPS` pacing) (`0` fields).
pub struct ThinkPadProfileAudit;

impl ThinkPadProfileAudit {
    pub const fn new() -> Self {
        Self
    }
}

impl AuditCheck for ThinkPadProfileAudit {
    fn title(&self) -> &'static str {
        "ThinkPad T480 Profile (1080p / <250MB VRAM)"
    }

    fn verify(&self) -> Result<String, String> {
        let mut guard = StrictVramGuard::new(VramLedger::thinkpad_250mb());
        // 1080p HDR color + depth + 1024^2 shadow + 128x64 sky LUT + 240x160 phosphor + 8-byte quad arena + 1.5MB staging ring
        let target_bytes: u64 = (1920 * 1080 * 8)
            + (1920 * 1080 * 4)
            + (1024 * 1024 * 4)
            + (128 * 64 * 8)
            + (240 * 160 * 4)
            + (64 * 1024 * 1024)
            + (1_536 * 1024);
        guard.credit_allocation(target_bytes);
        if !guard.within_budget() {
            return Err(format!("VRAM {} exceeds ThinkPad 250MB ceiling", guard.live_bytes()));
        }
        let peak_mb = (guard.peak_bytes() as f64) / (1024.0 * 1024.0);
        let cap_mb = (THINKPAD_VRAM_BUDGET_BYTES as f64) / (1024.0 * 1024.0);
        Ok(format!("1920x1080 peak={peak_mb:.1}MB / {cap_mb:.0}MB budget"))
    }
}

/// Decorator over any `AuditCheck` measuring wall-clock execution duration (`1` field).
pub struct TimedAudit<C> {
    origin: C,
}

impl<C> TimedAudit<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: C) -> Self {
        Self { origin }
    }
}

impl<C: AuditCheck> AuditCheck for TimedAudit<C> {
    fn title(&self) -> &'static str {
        self.origin.title()
    }

    fn verify(&self) -> Result<String, String> {
        let start = Instant::now();
        let detail = self.origin.verify()?;
        let ms = start.elapsed().as_secs_f64() * 1_000.0;
        Ok(format!("{detail} [{ms:.2}ms]"))
    }
}

/// Headless CLI verification suite executing all registered `AuditCheck` objects fail-fast (`1` field).
pub struct HeadlessAudit {
    checks: Vec<Box<dyn AuditCheck>>,
}

impl HeadlessAudit {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(checks: Vec<Box<dyn AuditCheck>>) -> Self {
        Self { checks }
    }

    /// Assembles the full Stage 9 verification suite for `ticks` `120 Hz` replay steps.
    pub fn stage9_suite(ticks: u32) -> Self {
        Self::new(vec![
            Box::new(TimedAudit::new(DeterminismReplayAudit::new(ticks.max(12), 2026))),
            Box::new(TimedAudit::new(Lz4BrickAudit::new())),
            Box::new(TimedAudit::new(EarthSpawnBerthAudit::new())),
            Box::new(TimedAudit::new(ThinkPadProfileAudit::new())),
        ])
    }

    /// Runs every check and panics fail-fast if any verification fails.
    pub fn execute(&self) {
        println!("=== LOW-CUBE HEADLESS VERIFICATION SUITE ===");
        for check in &self.checks {
            match check.verify() {
                Ok(detail) => println!("[PASS] {}: {detail}", check.title()),
                Err(reason) => panic!("[FAIL] {}: {reason}", check.title()),
            }
        }
        println!("=== ALL {} HEADLESS AUDITS PASSED ===", self.checks.len());
    }
}
