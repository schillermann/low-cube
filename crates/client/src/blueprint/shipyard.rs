use acoustics::{AcousticWave, MagClampClonk, WeldArcCrackle};
use glam::Vec3;
use world::{
    BlockMedium, CraneDockOrder, CraneDockQueryOrder, CraneDockQueryReply, CraneDockResult,
    MeshTarget, PlanetaryWorld, Quad, SatchelManifest,
};
use crate::attire::{BeltSatchel, EvaAttire, HeldRelic};
use crate::menu::{CargoAnchor, CargoLedger};
use super::SavedBlueprint;

const POD_LINK_RADIUS: f32 = 14.0;
const LAYER_WELD_INTERVAL: f32 = 0.16;

/// Polymorphic crane blueprint build mode (`AutoWeld` consumes 100% materials & welds layer-by-layer; `HangSkeleton` hangs bare `Frame`s for manual `WeldTorch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigBuildMode {
    AutoWeld,
    HangSkeleton,
}

impl RigBuildMode {
    pub const fn toggled(self) -> Self {
        match self {
            Self::AutoWeld => Self::HangSkeleton,
            Self::HangSkeleton => Self::AutoWeld,
        }
    }

    pub const fn caption(self) -> &'static str {
        match self {
            Self::AutoWeld => "AUTO-WELD ARM",
            Self::HangSkeleton => "HANG SKELETON",
        }
    }
}

/// Strict shipyard material verifier & consumer uniting player satchel + nearby `CargoPod` bays without exception (`1` field).
pub struct ShipyardStock<'a> {
    ledger: &'a mut dyn CargoLedger,
}

impl<'a> ShipyardStock<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(ledger: &'a mut dyn CargoLedger) -> Self {
        Self { ledger }
    }

    fn nearby_pods(world: &dyn PlanetaryWorld, probe: Vec3) -> Vec<CargoAnchor> {
        let mut sites = Vec::new();
        world.collect_medium_sites(BlockMedium::CargoPod, &mut sites);
        let r_sq = POD_LINK_RADIUS * POD_LINK_RADIUS;
        sites
            .into_iter()
            .filter_map(|(pos, _)| ((pos - probe).length_squared() <= r_sq).then(|| CargoAnchor::from_world_point(pos)))
            .collect()
    }

    /// Computes total available quantity of `relic` across player satchel plus all `CargoPod` bays within shipyard reach.
    pub fn combined_count(
        &self,
        relic: HeldRelic,
        satchel: &BeltSatchel,
        attire: EvaAttire,
        world: &dyn PlanetaryWorld,
        probe: Vec3,
    ) -> u32 {
        let mut total = satchel.resource_tally(relic, attire);
        for anchor in Self::nearby_pods(world, probe) {
            total = total.saturating_add(self.ledger.load_pod(anchor).count_of(relic.code()));
        }
        total
    }

    /// Strict material check without exception: every required part must exist in player satchel or nearby `CargoPod`s.
    pub fn can_fund(
        &self,
        entry: &SavedBlueprint,
        satchel: &BeltSatchel,
        attire: EvaAttire,
        world: &dyn PlanetaryWorld,
        probe: Vec3,
    ) -> bool {
        entry.blueprint().drivable()
            && entry
                .manifest()
                .into_iter()
                .all(|(relic, needed)| self.combined_count(relic, satchel, attire, world, probe) >= needed)
    }

    /// Strictly deducts 100% of `entry`'s blueprint manifest from player satchel first, then nearby `CargoPod`s.
    pub fn consume_strict(
        &mut self,
        entry: &SavedBlueprint,
        satchel: BeltSatchel,
        attire: EvaAttire,
        world: &dyn PlanetaryWorld,
        probe: Vec3,
    ) -> Option<(BeltSatchel, EvaAttire)> {
        if !self.can_fund(entry, &satchel, attire, world, probe) {
            return None;
        }
        let pods = Self::nearby_pods(world, probe);
        let mut pod_stocks: Vec<(CargoAnchor, SatchelManifest)> =
            pods.into_iter().map(|a| (a, self.ledger.load_pod(a))).collect();
        let mut cur_sat = satchel;
        let mut cur_att = attire;
        for (relic, needed) in entry.manifest() {
            let have_sat = cur_sat.resource_tally(relic, cur_att);
            let from_sat = have_sat.min(needed);
            if from_sat > 0 {
                let (ns, na) = cur_sat.consume_manifest(&[(relic, from_sat)], cur_att)?;
                cur_sat = ns;
                cur_att = na;
            }
            let mut rem = needed.saturating_sub(from_sat);
            for (_, stock) in &mut pod_stocks {
                if rem == 0 {
                    break;
                }
                let avail = stock.count_of(relic.code());
                let take = avail.min(rem);
                if take > 0 {
                    stock.deduct_code_if_present(relic.code(), take);
                    rem -= take;
                }
            }
            if rem > 0 {
                return None;
            }
        }
        for (anchor, stock) in pod_stocks {
            self.ledger.save_pod(anchor, &stock);
        }
        Some((cur_sat, cur_att))
    }
}

/// Polymorphic automated layer-by-layer shipyard crane welding arm (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum CraneWeldSweep {
    Idle,
    Active {
        mast_world: Vec3,
        layer_world: Vec3,
        timer: f32,
        remaining_frames: u32,
    },
}

impl CraneWeldSweep {
    pub const fn idle() -> Self { Self::Idle }
    pub const fn active(self) -> bool { !matches!(self, Self::Idle) }

    /// Starts an automated bottom-to-top welding sweep on an occupied crane near `probe`.
    pub fn engage_near(probe: Vec3, world: &dyn PlanetaryWorld) -> Self {
        match world.query_crane_mooring(CraneDockQueryOrder::NearbyOccupied(probe)) {
            CraneDockQueryReply::OccupiedRig { mast_world, frame_parts, .. } if frame_parts > 0 => {
                WeldArcCrackle::torch().thump();
                Self::Active {
                    mast_world,
                    layer_world: mast_world + Vec3::Y * 1.0,
                    timer: 0.0,
                    remaining_frames: frame_parts,
                }
            }
            _ => Self::Idle,
        }
    }

    /// Advances the crane welding arm, welding one horizontal hull layer every `0.16 s` until complete.
    pub fn step(self, dt: f32, world: &mut dyn PlanetaryWorld) -> Self {
        let Self::Active { mast_world, layer_world, timer, remaining_frames } = self else {
            return Self::Idle;
        };
        let next_t = timer + dt.max(0.0);
        if next_t < LAYER_WELD_INTERVAL {
            return Self::Active { mast_world, layer_world, timer: next_t, remaining_frames };
        }
        match world.enact_crane_mooring(CraneDockOrder::WeldNextLayer(mast_world)) {
            CraneDockResult::LayerWelded { remaining_frames: rem, layer_world: next_layer, .. } => {
                if rem == 0 {
                    MagClampClonk::hull_lock().thump();
                    Self::Idle
                } else {
                    WeldArcCrackle::torch().thump();
                    Self::Active {
                        mast_world,
                        layer_world: next_layer,
                        timer: 0.0,
                        remaining_frames: rem,
                    }
                }
            }
            _ => Self::Idle,
        }
    }

    /// Emits a visible hot orange-white welding arc band from the crane mast to the active hull layer.
    pub fn emit_arc(self, target: &mut dyn MeshTarget) {
        let Self::Active { mast_world, layer_world, .. } = self else { return };
        let origin = mast_world + Vec3::Y * ((layer_world.y - mast_world.y).max(0.8));
        let hot = Vec3::new(1.0, 0.72, 0.24);
        let core = Vec3::new(1.0, 0.96, 0.86);
        let dir = (layer_world - origin).normalize_or_zero();
        let side = dir.cross(Vec3::Y).normalize_or_zero();
        let side = if side.length_squared() < 0.01 { Vec3::X } else { side };
        let up = Vec3::Y * 0.035;
        let lat = side * 0.035;
        target.push_quad(Quad::glowing(origin - up, layer_world - up, layer_world + up, origin + up, side, hot, 1.85));
        target.push_quad(Quad::glowing(origin - lat, layer_world - lat, layer_world + lat, origin + lat, Vec3::Y, core, 1.95));
    }
}

/// Collaborator enacting a crane blueprint order with strict satchel + nearby `CargoPod` material accounting (`1` field).
pub(super) struct CraneBuildOrder<'a> {
    ledger: &'a mut dyn CargoLedger,
}

impl<'a> CraneBuildOrder<'a> {
    pub(super) fn new(ledger: &'a mut dyn CargoLedger) -> Self { Self { ledger } }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn enact(
        self,
        selected: &SavedBlueprint,
        aim: (Vec3, Vec3),
        mode: RigBuildMode,
        satchel: BeltSatchel,
        attire: EvaAttire,
        world: &mut dyn PlanetaryWorld,
    ) -> Option<(BeltSatchel, EvaAttire, CraneWeldSweep)> {
        let skeleton = selected.blueprint().as_skeleton();
        match mode {
            RigBuildMode::HangSkeleton => {
                world.build_rig_blueprint(aim.0, aim.1, &skeleton).then_some((satchel, attire, CraneWeldSweep::idle()))
            }
            RigBuildMode::AutoWeld => {
                let mut stock = ShipyardStock::new(self.ledger);
                if !stock.can_fund(selected, &satchel, attire, world, aim.0) {
                    return None;
                }
                if !world.build_rig_blueprint(aim.0, aim.1, &skeleton) {
                    return None;
                }
                let (ns, na) = stock.consume_strict(selected, satchel, attire, world, aim.0)?;
                let sweep = CraneWeldSweep::engage_near(aim.0, world);
                Some((ns, na, sweep))
            }
        }
    }
}
