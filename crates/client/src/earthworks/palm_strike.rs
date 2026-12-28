use world::PlanetaryWorld;
use crate::attire::{BeltSatchel, EvaAttire, HeldRelic, StrideRhythm};
use crate::grip::DigGrip;
use super::debris::DigOperation;
use super::reach::SurfaceReach;

pub(super) type StrikeOutcome = (BeltSatchel, EvaAttire, DigOperation, StrideRhythm, bool);

/// Focused contract executing a single hand-click strike against the world.
pub(super) trait PalmStrike {
    fn strike(
        &self,
        side: f32,
        satchel: BeltSatchel,
        attire: EvaAttire,
        rhythm: StrideRhythm,
        dig: DigOperation,
        world: &mut dyn PlanetaryWorld,
    ) -> StrikeOutcome;
}

/// Leaf `PalmStrike` handling occupied-hand tool beams, timber felling, and block placement (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct OccupiedPalmStrike {
    reach: SurfaceReach,
}

impl OccupiedPalmStrike {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(reach: SurfaceReach) -> Self {
        Self { reach }
    }
}

impl PalmStrike for OccupiedPalmStrike {
    fn strike(
        &self,
        side: f32,
        satchel: BeltSatchel,
        attire: EvaAttire,
        rhythm: StrideRhythm,
        dig: DigOperation,
        world: &mut dyn PlanetaryWorld,
    ) -> StrikeOutcome {
        let (active, _) = attire.hand_pair(side);
        if active.rig_tool() {
            let outcome = world.strike_timber(self.reach.eye(), self.reach.view_dir());
            if outcome.struck() {
                let (ns, na) = if outcome.felled() {
                    satchel.collect_felled_timber(-side, attire)
                } else {
                    (satchel, attire)
                };
                return (ns, na, dig.with_grip(DigGrip::with_dig_on(side)), rhythm, true);
            }
            return self.reach.advance_beam(side, satchel, attire, rhythm, dig, world);
        }
        if active.placeable_block()
            && !dig.grip().held_on(side)
            && !dig.grip().pending_place_any()
            && dig.untouched()
        {
            return (
                satchel,
                attire,
                dig.with_grip(DigGrip::with_pending_place(side)),
                rhythm.pulse_side(side),
                false,
            );
        }
        (satchel, attire, dig.with_grip(DigGrip::idle()), rhythm, false)
    }
}

/// `PalmStrike` decorator handling free-hand foraging, instant pickups, and crane desk/rig controls (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct FreePalmStrike<S> {
    origin: S,
    reach: SurfaceReach,
}

impl<S> FreePalmStrike<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: S, reach: SurfaceReach) -> Self {
        Self { origin, reach }
    }
}

impl<S: PalmStrike> PalmStrike for FreePalmStrike<S> {
    fn strike(
        &self,
        side: f32,
        satchel: BeltSatchel,
        attire: EvaAttire,
        rhythm: StrideRhythm,
        dig: DigOperation,
        world: &mut dyn PlanetaryWorld,
    ) -> StrikeOutcome {
        let (active, _) = attire.hand_pair(side);
        if !active.free_palm() {
            return self.origin.strike(side, satchel, attire, rhythm, dig, world);
        }
        let reach = self.reach;
        let find = world.forage_surface(reach.eye(), reach.view_dir());
        if find.gathered() {
            let (ns, na) = satchel.collect_foraged(side, HeldRelic::from_surface_find(find), attire);
            return (ns, na, dig.with_grip(DigGrip::idle()), rhythm, true);
        }
        if dig.untouched()
            && !dig.grip().any_held()
            && world
                .aimed_surface_integrity(reach.eye(), reach.view_dir())
                .is_some_and(world::HullIntegrity::frame)
        {
            if world.harvest_surface(reach.eye(), reach.view_dir()).is_some() {
                return (satchel, attire, dig.with_grip(DigGrip::idle()), rhythm, true);
            }
        }
        if dig.untouched()
            && !dig.grip().any_held()
            && world
                .aimed_surface_medium(reach.eye(), reach.view_dir())
                .is_some_and(|m| m.instant_pickup() && m != world::BlockMedium::FieldCamera)
        {
            if let Some(med) = world.harvest_surface(reach.eye(), reach.view_dir()) {
                let (ns, na) = satchel.collect_excavated_block(side, HeldRelic::from_medium(med), attire);
                return (ns, na, dig.with_grip(DigGrip::idle()), rhythm, true);
            }
        }
        if dig.untouched() && !dig.grip().any_held() {
            if let Some(cue) = world.aimed_rig_control(reach.eye(), reach.view_dir()) {
                let acted = if cue.joystick() {
                    world.adjust_rig(reach.eye(), reach.view_dir(), if side > 0.0 { 1 } else { -1 }, false)
                } else {
                    world.toggle_rig_clamp(reach.eye(), reach.view_dir()).altered()
                };
                let next_rhythm = if acted { SurfaceReach::swing_rhythm(attire, rhythm, side) } else { rhythm };
                return (satchel, attire, dig.with_grip(DigGrip::idle()), next_rhythm, acted);
            }
            if world.lower_rig(reach.eye(), reach.view_dir()) {
                return (satchel, attire, dig.with_grip(DigGrip::idle()), SurfaceReach::swing_rhythm(attire, rhythm, side), true);
            }
            if world.aimed_surface_medium(reach.eye(), reach.view_dir()) == Some(world::BlockMedium::CantileverRig)
                && world.adjust_rig(reach.eye(), reach.view_dir(), if side > 0.0 { 1 } else { -1 }, false)
            {
                return (satchel, attire, dig.with_grip(DigGrip::idle()), SurfaceReach::swing_rhythm(attire, rhythm, side), true);
            }
        }
        (satchel, attire, dig.with_grip(DigGrip::idle()), rhythm, false)
    }
}
