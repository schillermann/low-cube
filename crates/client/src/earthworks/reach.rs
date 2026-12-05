use glam::Vec3;
use world::PlanetaryWorld;
use crate::attire::{BeltSatchel, EvaAttire, HeldRelic, StrideRhythm};
use crate::grip::DigGrip;
use super::beam::{
    BeamAdvance, ExcavationBeam, MultiToolBeam, NozzleGatedBeam, ResonantBeam, StratumHardnessBeam,
    ToolGatedBeam,
};
use super::debris::DigOperation;

/// Encapsulated 3D eye-to-surface sightline and stance eligibility for EVA hand contact operations (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct SurfaceReach {
    eye: Vec3,
    view_dir: Vec3,
    stance_origin: Vec3,
    perch_eligible: bool,
}

impl SurfaceReach {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(eye: Vec3, view_dir: Vec3, stance_origin: Vec3, perch_eligible: bool) -> Self {
        Self { eye, view_dir, stance_origin, perch_eligible }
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
        let beam = ResonantBeam::new(
            NozzleGatedBeam::new(
                ToolGatedBeam::new(StratumHardnessBeam::new(MultiToolBeam::eva_emitter())),
                nozzle,
            ),
            dig.cadence(),
        );
        let site = dig.resolve_site(self.eye, self.view_dir, world);
        match beam.advance_tick(active, medium, dig.elapsed_ticks()) {
            BeamAdvance::Blocked => {
                let cleared = dig.clear_cracks(self.eye, self.view_dir, world);
                (satchel, attire, dig.halted(), rhythm, cleared)
            }
            BeamAdvance::Cleaved => {
                let recipient = if other.free_palm() || other.placeable_block() { -side } else { side };
                let pulsed = rhythm.pulse_side(side);
                if let Some(med) = world.harvest_surface(self.eye, self.view_dir) {
                    let (ns, na) = satchel.collect_excavated_block(recipient, HeldRelic::from_medium(med), attire);
                    let (ns, na) = ns.strain_hand(side, HeldRelic::harvest_strain(med), na, world);
                    return (ns, na, dig.cleaved_tick(next_grip, site, med), pulsed, true);
                }
                (satchel, attire, dig.with_grip(next_grip), pulsed, false)
            }
            BeamAdvance::Warming { ticks, stage, stage_crossed } => {
                if stage_crossed {
                    if let Some(med) = world.loosen_surface(self.eye, self.view_dir, stage) {
                        if med.instant_pickup() && world.harvest_surface(self.eye, self.view_dir) == Some(med) {
                            let (ns, na) = satchel.collect_excavated_block(side, HeldRelic::from_medium(med), attire);
                            return (ns, na, dig.with_grip(DigGrip::idle()), rhythm.pulse_side(side), true);
                        }
                        let next_dig = dig.warming_tick(ticks, true, next_grip, site, med);
                        return (satchel, attire, next_dig, rhythm.pulse_side(side), false);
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
    ) -> (BeltSatchel, EvaAttire, DigOperation, bool, bool) {
        if dig.ready_to_perch() {
            dig.clear_cracks(self.eye, self.view_dir, world);
            return (satchel, attire, dig.with_grip(DigGrip::idle()), true, false);
        }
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
            return (ns, na, dig.with_grip(DigGrip::idle()), false, placed);
        }
        let cleared = dig.clear_cracks(self.eye, self.view_dir, world);
        (satchel, attire, dig.halted(), false, cleared)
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
        if dig.grip().pending_perch_on(side) && dig.untouched() {
            if rhythm.cleave_surge(side) > 0.0 && rhythm.cleave_arc(side) < 0.0 {
                return (satchel, attire, dig, rhythm, false);
            }
            let promoted = dig.promoted(dig.grip().promoted_to_dig(side));
            return self.advance_beam(side, satchel.reconcile_attire(attire), attire, rhythm, promoted, world);
        }
        self.advance_beam(side, satchel.reconcile_attire(attire), attire, rhythm, dig, world)
    }

    pub fn strike(
        self, side: f32, satchel: BeltSatchel, attire: EvaAttire, rhythm: StrideRhythm, dig: DigOperation, world: &mut dyn PlanetaryWorld,
    ) -> (BeltSatchel, EvaAttire, DigOperation, StrideRhythm, bool) {
        let (reconciled, find) = (satchel.reconcile_attire(attire), world.forage_surface(self.eye, self.view_dir));
        if find.gathered() {
            let (ns, na) = reconciled.collect_foraged(side, HeldRelic::from_surface_find(find), attire);
            return (ns, na, dig.with_grip(DigGrip::idle()), rhythm, true);
        }
        let (active, _) = attire.hand_pair(side);
        if dig.untouched()
            && !dig.grip().any_held()
            && world.aimed_surface_medium(self.eye, self.view_dir).is_some_and(world::BlockMedium::instant_pickup)
        {
            if let Some(med) = world.harvest_surface(self.eye, self.view_dir) {
                let (ns, na) = reconciled.collect_excavated_block(side, HeldRelic::from_medium(med), attire);
                return (ns, na, dig.with_grip(DigGrip::idle()), rhythm, true);
            }
        }
        if dig.untouched()
            && !dig.grip().any_held()
            && !active.placeable_block()
            && world.lower_rig(self.eye, self.view_dir)
        {
            return (reconciled, attire, dig.with_grip(DigGrip::idle()), Self::swing_rhythm(attire, rhythm, side), true);
        }
        if self.perch_eligible
            && !active.blocks_perch()
            && !dig.grip().held_on(side)
            && !dig.grip().pending_click_any()
            && dig.untouched()
            && (world.board_vehicle(self.eye, self.view_dir, false).is_some()
                || world.board_passenger_seat(self.eye, self.view_dir).is_some())
        {
            return (reconciled, attire, dig.with_grip(DigGrip::with_pending_perch(side)), rhythm.pulse_side(side), false);
        }
        if active.placeable_block() && !dig.grip().held_on(side) && !dig.grip().pending_click_any() && dig.untouched() {
            return (reconciled, attire, dig.with_grip(DigGrip::with_pending_place(side)), rhythm.pulse_side(side), false);
        }
        if active.rig_tool() {
            let outcome = world.strike_timber(self.eye, self.view_dir);
            if outcome.struck() {
                let (ns, na) = if outcome.felled() { reconciled.collect_felled_timber(-side, attire) } else { (reconciled, attire) };
                return (ns, na, dig.with_grip(DigGrip::with_dig_on(side)), Self::swing_rhythm(attire, rhythm, side), true);
            }
            return self.advance_beam(side, reconciled, attire, rhythm, dig, world);
        }
        (reconciled, attire, dig.with_grip(DigGrip::idle()), rhythm, false)
    }
}
