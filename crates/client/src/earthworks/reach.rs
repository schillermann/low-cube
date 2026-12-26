use glam::Vec3;
use world::PlanetaryWorld;
use crate::attire::{BeltSatchel, EvaAttire, HeldRelic, StrideRhythm};
use crate::grip::DigGrip;
use super::beam::{
    BeamAdvance, ExcavationBeam, MultiToolBeam, NozzleGatedBeam, ResonantBeam, StratumHardnessBeam,
    ToolGatedBeam,
};
use super::debris::DigOperation;

struct StratumBeam {
    origin: ToolGatedBeam<StratumHardnessBeam<MultiToolBeam>>,
}

impl StratumBeam {
    const fn new(origin: ToolGatedBeam<StratumHardnessBeam<MultiToolBeam>>) -> Self {
        Self { origin }
    }

    const fn eva() -> Self {
        Self::new(ToolGatedBeam::new(StratumHardnessBeam::new(MultiToolBeam::eva_emitter())))
    }
}

impl ExcavationBeam for StratumBeam {
    fn required_ticks(&self, medium: world::BlockMedium) -> u32 {
        self.origin.required_ticks(medium)
    }

    fn advance_tick(&self, active: HeldRelic, medium: world::BlockMedium, elapsed_ticks: u32) -> BeamAdvance {
        self.origin.advance_tick(active, medium, elapsed_ticks)
    }
}

/// Encapsulated 3D eye-to-surface sightline for EVA hand contact operations (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct SurfaceReach {
    eye: Vec3,
    view_dir: Vec3,
    stance_origin: Vec3,
}

impl SurfaceReach {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(eye: Vec3, view_dir: Vec3, stance_origin: Vec3) -> Self {
        Self { eye, view_dir, stance_origin }
    }

    pub const fn eye(self) -> Vec3 { self.eye }
    pub const fn view_dir(self) -> Vec3 { self.view_dir }
    pub const fn stance_origin(self) -> Vec3 { self.stance_origin }

    pub fn swing_rhythm(attire: EvaAttire, rhythm: StrideRhythm, side: f32) -> StrideRhythm {
        let (right, left) = attire.held_pair();
        if right.free_palm() && left.free_palm() {
            return rhythm.trigger_right_strike().trigger_left_strike();
        }
        let (active, other) = if side > 0.0 { (right, left) } else { (left, right) };
        if active.gripped() || active.free_palm() {
            if side > 0.0 { rhythm.trigger_right_strike() } else { rhythm.trigger_left_strike() }
        } else if other.free_palm() {
            if side > 0.0 { rhythm.trigger_left_strike() } else { rhythm.trigger_right_strike() }
        } else {
            rhythm
        }
    }

    fn advance_beam(
        self,
        side: f32,
        satchel: BeltSatchel,
        attire: EvaAttire,
        rhythm: StrideRhythm,
        dig: DigOperation,
        world: &mut dyn PlanetaryWorld,
    ) -> (BeltSatchel, EvaAttire, DigOperation, StrideRhythm, bool) {
        let (active, other) = attire.hand_pair(side);
        let next_grip = DigGrip::with_dig_on(side);
        if !active.rig_tool() {
            let cleared = dig.clear_cracks(self.eye, self.view_dir, world);
            return (satchel, attire, dig.halted(), rhythm, cleared);
        }
        let Some(medium) = world.aimed_surface_medium(self.eye, self.view_dir) else {
            let cleared = dig.clear_cracks(self.eye, self.view_dir, world);
            return (satchel, attire, dig.with_grip(next_grip), rhythm, cleared);
        };
        let nozzle = satchel.mounted_nozzle();
        if !world.surface_yields_to(self.eye, self.view_dir, nozzle.mining_edge()) {
            let cleared = dig.clear_cracks(self.eye, self.view_dir, world);
            return (satchel, attire, dig.with_grip(next_grip), rhythm, cleared);
        }
        let beam = ResonantBeam::new(NozzleGatedBeam::new(StratumBeam::eva(), nozzle), dig.cadence());
        let site = dig.resolve_site(self.eye, self.view_dir, world);
        match beam.advance_tick(active, medium, dig.elapsed_ticks()) {
            BeamAdvance::Blocked => {
                let cleared = dig.clear_cracks(self.eye, self.view_dir, world);
                (satchel, attire, dig.halted(), rhythm, cleared)
            }
            BeamAdvance::Cleaved => {
                let recipient = if other.free_palm() || other.placeable_block() { -side } else { side };
                if let Some(med) = world.harvest_surface(self.eye, self.view_dir) {
                    let (ns, na) = satchel.collect_excavated_block(recipient, HeldRelic::from_medium(med), attire);
                    let (ns, na) = ns.strain_hand(side, HeldRelic::harvest_strain(med), na, world);
                    return (ns, na, dig.cleaved_tick(next_grip, site, med), rhythm, true);
                }
                (satchel, attire, dig.with_grip(next_grip), rhythm, false)
            }
            BeamAdvance::Warming { ticks, stage, stage_crossed } => {
                if stage_crossed {
                    if let Some(med) = world.loosen_surface(self.eye, self.view_dir, stage) {
                        if med.instant_pickup() && world.harvest_surface(self.eye, self.view_dir) == Some(med) {
                            let (ns, na) = satchel.collect_excavated_block(side, HeldRelic::from_medium(med), attire);
                            return (ns, na, dig.with_grip(DigGrip::idle()), rhythm, true);
                        }
                        let next_dig = dig.warming_tick(ticks, true, next_grip, site, med);
                        return (satchel, attire, next_dig, rhythm, false);
                    }
                    return (satchel, attire, dig.with_grip(next_grip), rhythm, false);
                }
                let next_dig = dig.warming_tick(ticks, false, next_grip, site, medium);
                (satchel, attire, next_dig, rhythm, false)
            }
        }
    }

    pub fn release(
        self, satchel: BeltSatchel, attire: EvaAttire, dig: DigOperation, world: &mut dyn PlanetaryWorld,
    ) -> (BeltSatchel, EvaAttire, DigOperation, bool) {
        if dig.ready_to_place() {
            dig.clear_cracks(self.eye, self.view_dir, world);
            let (ns, na, placed) = satchel.place_from_hand(
                dig.grip().pending_place_side(),
                attire,
                self.eye,
                self.view_dir,
                self.stance_origin,
                world,
            );
            return (ns, na, dig.with_grip(DigGrip::idle()), placed);
        }
        let cleared = dig.clear_cracks(self.eye, self.view_dir, world);
        (satchel, attire, dig.halted(), cleared)
    }

    pub fn sustain(
        self, satchel: BeltSatchel, attire: EvaAttire, rhythm: StrideRhythm, dig: DigOperation, world: &mut dyn PlanetaryWorld,
    ) -> (BeltSatchel, EvaAttire, DigOperation, StrideRhythm, bool) {
        if !dig.grip().any_held() {
            return (satchel, attire, dig, rhythm, false);
        }
        let side = dig.grip().active_side();
        if dig.grip().pending_place_on(side) {
            return (satchel, attire, dig, rhythm, false);
        }
        let active = attire.hand_pair(side).0;
        if !active.rig_tool() {
            return (satchel, attire, dig, rhythm, false);
        }
        self.advance_beam(side, satchel.reconcile_attire(attire), attire, rhythm, dig, world)
    }

    pub fn strike(
        self, side: f32, satchel: BeltSatchel, attire: EvaAttire, rhythm: StrideRhythm, dig: DigOperation, world: &mut dyn PlanetaryWorld,
    ) -> (BeltSatchel, EvaAttire, DigOperation, StrideRhythm, bool) {
        let reconciled = satchel.reconcile_attire(attire);
        FreePalmStrike::new(OccupiedPalmStrike::new(self), self)
            .strike(side, reconciled, attire, rhythm, dig, world)
    }
}

type StrikeOutcome = (BeltSatchel, EvaAttire, DigOperation, StrideRhythm, bool);

/// Focused contract executing a single hand-click strike against the world.
trait PalmStrike {
    fn strike(
        &self, side: f32, satchel: BeltSatchel, attire: EvaAttire, rhythm: StrideRhythm, dig: DigOperation, world: &mut dyn PlanetaryWorld,
    ) -> StrikeOutcome;
}

/// Leaf `PalmStrike` handling occupied-hand tool beams, timber felling, and block placement (`1` field).
#[derive(Clone, Copy, Debug)]
struct OccupiedPalmStrike {
    reach: SurfaceReach,
}

impl OccupiedPalmStrike {
    const fn new(reach: SurfaceReach) -> Self { Self { reach } }
}

impl PalmStrike for OccupiedPalmStrike {
    fn strike(
        &self, side: f32, satchel: BeltSatchel, attire: EvaAttire, rhythm: StrideRhythm, dig: DigOperation, world: &mut dyn PlanetaryWorld,
    ) -> StrikeOutcome {
        let (active, _) = attire.hand_pair(side);
        if active.rig_tool() {
            let outcome = world.strike_timber(self.reach.eye, self.reach.view_dir);
            if outcome.struck() {
                let (ns, na) = if outcome.felled() { satchel.collect_felled_timber(-side, attire) } else { (satchel, attire) };
                return (ns, na, dig.with_grip(DigGrip::with_dig_on(side)), rhythm, true);
            }
            return self.reach.advance_beam(side, satchel, attire, rhythm, dig, world);
        }
        if active.placeable_block() && !dig.grip().held_on(side) && !dig.grip().pending_place_any() && dig.untouched() {
            return (satchel, attire, dig.with_grip(DigGrip::with_pending_place(side)), rhythm.pulse_side(side), false);
        }
        (satchel, attire, dig.with_grip(DigGrip::idle()), rhythm, false)
    }
}

/// `PalmStrike` decorator handling free-hand foraging, instant pickups, and rig lowering (`2` fields).
#[derive(Clone, Copy, Debug)]
struct FreePalmStrike<S> {
    origin: S,
    reach: SurfaceReach,
}

impl<S> FreePalmStrike<S> {
    const fn new(origin: S, reach: SurfaceReach) -> Self { Self { origin, reach } }
}

impl<S: PalmStrike> PalmStrike for FreePalmStrike<S> {
    fn strike(
        &self, side: f32, satchel: BeltSatchel, attire: EvaAttire, rhythm: StrideRhythm, dig: DigOperation, world: &mut dyn PlanetaryWorld,
    ) -> StrikeOutcome {
        let (active, _) = attire.hand_pair(side);
        if !active.free_palm() {
            return self.origin.strike(side, satchel, attire, rhythm, dig, world);
        }
        let reach = self.reach;
        let find = world.forage_surface(reach.eye, reach.view_dir);
        if find.gathered() {
            let (ns, na) = satchel.collect_foraged(side, HeldRelic::from_surface_find(find), attire);
            return (ns, na, dig.with_grip(DigGrip::idle()), rhythm, true);
        }
        if dig.untouched()
            && !dig.grip().any_held()
            && world
                .aimed_surface_medium(reach.eye, reach.view_dir)
                .is_some_and(|m| m.instant_pickup() && m != world::BlockMedium::FieldCamera)
        {
            if let Some(med) = world.harvest_surface(reach.eye, reach.view_dir) {
                let (ns, na) = satchel.collect_excavated_block(side, HeldRelic::from_medium(med), attire);
                return (ns, na, dig.with_grip(DigGrip::idle()), rhythm, true);
            }
        }
        if dig.untouched() && !dig.grip().any_held() {
            if world.toggle_rig_clamp(reach.eye, reach.view_dir).altered() {
                return (satchel, attire, dig.with_grip(DigGrip::idle()), SurfaceReach::swing_rhythm(attire, rhythm, side), true);
            }
            if world.lower_rig(reach.eye, reach.view_dir) {
                return (satchel, attire, dig.with_grip(DigGrip::idle()), SurfaceReach::swing_rhythm(attire, rhythm, side), true);
            }
            if world.aimed_surface_medium(reach.eye, reach.view_dir) == Some(world::BlockMedium::CantileverRig)
                && world.adjust_rig(reach.eye, reach.view_dir, if side > 0.0 { 1 } else { -1 }, false)
            {
                return (satchel, attire, dig.with_grip(DigGrip::idle()), SurfaceReach::swing_rhythm(attire, rhythm, side), true);
            }
        }
        (satchel, attire, dig.with_grip(DigGrip::idle()), rhythm, false)
    }
}
