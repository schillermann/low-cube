use super::super::relic::HeldRelic;
use super::super::tray::SatchelTray;
use super::super::EvaAttire;
use super::palms::PalmStack;
use super::temper::SatchelTemper;

/// Encapsulated harvest, salvage, timber-cutting, and blueprint intake across palms, tray, and tool state (`3` fields).
pub(super) struct SatchelIntake {
    palms: PalmStack,
    tray: SatchelTray,
    temper: SatchelTemper,
}

impl SatchelIntake {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(palms: PalmStack, tray: SatchelTray, temper: SatchelTemper) -> Self {
        Self { palms, tray, temper }
    }

    fn resource_tally(&self, relic: HeldRelic, attire: EvaAttire) -> u32 {
        let (r, l) = attire.held_pair();
        u32::from(r == relic) + u32::from(l == relic) + self.tray.count(relic)
    }

    pub(super) fn from_manifest(
        mut self,
        manifest: world::SatchelManifest,
        attire: EvaAttire,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire) {
        let clean = manifest.sanitized();
        let (rc, lc) = clean.held_codes();
        let (raw_r, raw_l) = (HeldRelic::from_code(rc), HeldRelic::from_code(lc));
        let right = if raw_r.right_hand_tool() {
            raw_r
        } else if raw_l.right_hand_tool() {
            raw_l
        } else {
            HeldRelic::EmptyPalm
        };
        let left = if raw_l.offhand_defense() || raw_l.stowed_block() {
            raw_l
        } else {
            HeldRelic::EmptyPalm
        };
        let next_attire = attire.with_suit_rig(clean.suit_rig()).with_relics(right, left);
        self.tray = self.tray.with_suit_rig(clean.suit_rig());
        for code in 1..(HeldRelic::COUNT as u8) {
            let held = u32::from(right.code() == code) + u32::from(left.code() == code);
            let stowed = clean.count_of(code).saturating_sub(held);
            if stowed > 0 {
                self.tray = self.tray.stowed_with(HeldRelic::from_code(code), stowed);
            }
        }
        self.palms.reconcile_attire(next_attire);
        self.temper.reconcile_attire(next_attire);
        (self.palms, self.tray, self.temper, next_attire)
    }

    pub(super) fn apply_manifest(
        self,
        manifest: world::SatchelManifest,
        attire: EvaAttire,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire) {
        let (selected, _) = self.tray.selected_slot();
        let previous = self.temper.mounted_nozzle();
        let spin = self.temper.nozzle_spin();
        let fresh = Self::new(
            PalmStack::new(0, 0, self.palms.palm_molds()),
            self.tray.cleared_closed(),
            SatchelTemper::empty(),
        );
        let (p, t, tm, next_attire) = fresh.from_manifest(manifest, attire);
        let nozzle = if previous.owned_in(&manifest) {
            previous
        } else {
            super::super::relic::ToolNozzle::RegolithNozzle
        };
        (p, t.selecting_relic(selected), tm.with_nozzle(nozzle).with_nozzle_spin(spin), next_attire)
    }

    pub(super) fn to_manifest(&self, attire: EvaAttire) -> world::SatchelManifest {
        let (r, l) = attire.held_pair();
        let mut totals = [0u32; world::RELIC_SLOT_COUNT];
        for code in 1..(HeldRelic::COUNT as u8) {
            let relic = HeldRelic::from_code(code);
            let right_qty = if r == relic {
                if r.placeable_block() { self.palms.blocks_on(1.0).max(1) } else { 1 }
            } else {
                0
            };
            let left_qty = if l == relic {
                if l.placeable_block() { self.palms.blocks_on(-1.0).max(1) } else { 1 }
            } else {
                0
            };
            totals[code as usize] = right_qty + left_qty + self.tray.count(relic);
        }
        world::SatchelManifest::with_rig(totals, (r.code(), l.code()), self.tray.suit_rig()).sanitized()
    }

    pub(super) fn excavated_block(
        mut self,
        side: f32,
        relic: HeldRelic,
        attire: EvaAttire,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire) {
        if !relic.handheld_tool() {
            return (self.palms, self.tray.focused_on(side).stowed_with(relic, 1), self.temper, attire);
        }
        let target = if relic.right_hand_tool() { 1.0 } else { -1.0 };
        let (hand, _) = attire.hand_pair(target);
        if hand.free_palm() {
            self.palms.reset_mold(target);
            self.palms.assign_blocks(target, 0);
            self.temper.assign_palm_wear(target, 0);
            return (self.palms, self.tray.focused_on(target), self.temper, attire.with_hand_relic(target, relic));
        }
        (self.palms, self.tray.focused_on(target).stowed_with(relic, 1), self.temper, attire)
    }

    pub(super) fn foraged(
        mut self,
        side: f32,
        relic: HeldRelic,
        attire: EvaAttire,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire) {
        self.tray = self.tray.focused_on(side);
        if !relic.handheld_tool() {
            self.tray = self.tray.stowed_with(relic, 1);
            return (self.palms, self.tray, self.temper, attire);
        }
        let target = if relic.right_hand_tool() { 1.0 } else { -1.0 };
        let (hand, _) = attire.hand_pair(target);
        let next_attire = if hand.free_palm() {
            self.palms.reset_mold(target);
            self.temper.assign_palm_wear(target, 0);
            attire.with_hand_relic(target, relic)
        } else {
            self.tray = self.tray.stowed_with(relic, 1);
            attire
        };
        self.palms.reconcile_attire(next_attire);
        (self.palms, self.tray, self.temper, next_attire)
    }

    pub(super) fn felled_timber(
        mut self,
        side: f32,
        attire: EvaAttire,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire) {
        self.tray = self.tray.stowed_with(HeldRelic::TimberBlock, 3);
        self.palms.reconcile_attire(attire);
        (self.palms, self.tray.focused_on(side), self.temper, attire)
    }

    #[cfg(test)]
    pub(super) fn crafted_batch(
        mut self,
        ingredients: [(HeldRelic, u32); 2],
        product: HeldRelic,
        batch_yield: u32,
        side: f32,
        mut attire: EvaAttire,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire) {
        for (ing, mut rem) in ingredients {
            while rem > 0 {
                let (r, l) = attire.held_pair();
                let (next_tray, taken) = self.tray.taken_stowed(ing);
                self.tray = next_tray;
                if taken {
                    let _ = self.temper.take_stowed_wear(ing, 0);
                } else if r == ing {
                    self.palms.assign_blocks(1.0, 0);
                    self.temper.assign_palm_wear(1.0, 0);
                    attire = attire.with_relics(HeldRelic::EmptyPalm, l);
                } else if l == ing {
                    self.palms.assign_blocks(-1.0, 0);
                    self.temper.assign_palm_wear(-1.0, 0);
                    attire = attire.with_relics(r, HeldRelic::EmptyPalm);
                }
                rem -= 1;
            }
        }
        let (hand, other) = attire.hand_pair(side);
        if product.handheld_tool() && hand.gripped() && !other.free_palm() {
            self.temper.push_stowed_wear(hand, self.temper.palm_wear(side));
            self.temper.assign_palm_wear(side, 0);
            self.tray = self.tray.stowed_with(hand, self.palms.blocks_on(side));
            self.palms.assign_blocks(side, 0);
            attire = attire.with_hand_relic(side, HeldRelic::EmptyPalm);
        }
        let (mut palms, mut tray, temper, next_attire) = self.foraged(side, product, attire);
        if batch_yield > 1 {
            tray = tray.stowed_with(product, batch_yield - 1);
        }
        palms.reconcile_attire(next_attire);
        (palms, tray, temper, next_attire)
    }

    pub(super) fn consume_manifest(
        mut self,
        manifest: &[(HeldRelic, u32)],
        mut attire: EvaAttire,
    ) -> Option<(PalmStack, SatchelTray, SatchelTemper, EvaAttire)> {
        if !manifest.iter().all(|&(relic, needed)| needed == 0 || self.resource_tally(relic, attire) >= needed) {
            return None;
        }
        for &(ing, mut rem) in manifest {
            while rem > 0 {
                let (r, l) = attire.held_pair();
                let (next_tray, taken) = self.tray.taken_stowed(ing);
                self.tray = next_tray;
                if taken {
                    let _ = self.temper.take_stowed_wear(ing, 0);
                } else if r == ing {
                    self.palms.assign_blocks(1.0, 0);
                    self.temper.assign_palm_wear(1.0, 0);
                    attire = attire.with_relics(HeldRelic::EmptyPalm, l);
                } else if l == ing {
                    self.palms.assign_blocks(-1.0, 0);
                    self.temper.assign_palm_wear(-1.0, 0);
                    attire = attire.with_relics(r, HeldRelic::EmptyPalm);
                }
                rem -= 1;
            }
        }
        self.palms.reconcile_attire(attire);
        Some((self.palms, self.tray, self.temper, attire))
    }
}

#[cfg(test)]
mod tests {
    use crate::attire::{BeltSatchel, EvaAttire, HeldRelic};

    #[test]
    fn excavating_cantilever_crane_never_grants_free_vehicle_parts() {
        let attire = EvaAttire::astronaut();
        let (satchel, next) = BeltSatchel::empty().collect_excavated_block(1.0, HeldRelic::CantileverCrane, attire);
        assert_eq!(satchel.resource_tally(HeldRelic::CantileverCrane, next), 1);
        for part in [
            HeldRelic::FieldCamera,
            HeldRelic::VehicleBlueprint,
            HeldRelic::FlightConsole,
            HeldRelic::RocketNozzle,
            HeldRelic::RocketCamera,
            HeldRelic::AircraftEngine,
            HeldRelic::SteeringWheel,
            HeldRelic::CarWheel,
            HeldRelic::PedalCluster,
        ] {
            assert_eq!(
                satchel.resource_tally(part, next),
                0,
                "Picking up a CantileverCrane must never gift free {part:?}"
            );
        }
    }
}
