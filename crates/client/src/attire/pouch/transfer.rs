use glam::Vec3;
use world::{ModuleSpec, PlanetaryWorld};
use super::super::relic::{HeldRelic, ToolNozzle};
use super::super::tray::SatchelTray;
use super::super::EvaAttire;
use super::palms::PalmStack;
use super::temper::SatchelTemper;

/// Focused contract resolving the active satchel item and `BlockMold` for a survivor (`SatchelSelection`).
trait SatchelSelection {
    fn selected(&self, attire: EvaAttire) -> Option<(HeldRelic, world::BlockMold)>;
}

/// Base `SatchelSelection` choosing the highlighted constructable block or the first stowed constructable block (`2` fields).
struct ConstructBlockSelection {
    palms: PalmStack,
    tray: SatchelTray,
}

impl ConstructBlockSelection {
    const fn new(palms: PalmStack, tray: SatchelTray) -> Self {
        Self { palms, tray }
    }
}

impl SatchelSelection for ConstructBlockSelection {
    fn selected(&self, _attire: EvaAttire) -> Option<(HeldRelic, world::BlockMold)> {
        let (chosen, _) = self.tray.selected_slot();
        if chosen.construct_block() {
            return Some((chosen, self.palms.mold_on(1.0).in_medium(chosen.block_medium())));
        }
        for relic in HeldRelic::TRAY_ORDER {
            if relic.construct_block() && self.tray.count(relic) > 0 {
                return Some((relic, self.palms.mold_on(1.0).in_medium(relic.block_medium())));
            }
        }
        None
    }
}

/// `SatchelSelection` decorator preferring any gripped inventory item for Multi-Tool hologram projection (`3` fields).
struct SelectedRelicSelection<O> {
    origin: O,
    palms: PalmStack,
    tray: SatchelTray,
}

impl<O> SelectedRelicSelection<O> {
    const fn new(origin: O, palms: PalmStack, tray: SatchelTray) -> Self {
        Self { origin, palms, tray }
    }
}

impl<O: SatchelSelection> SatchelSelection for SelectedRelicSelection<O> {
    fn selected(&self, attire: EvaAttire) -> Option<(HeldRelic, world::BlockMold)> {
        let (chosen, _) = self.tray.selected_slot();
        if chosen.gripped()
            && ToolNozzle::from_attachment(chosen).is_none()
            && chosen.pigment_coat().is_none()
            && chosen.suit_slot().is_none()
        {
            let mold = if chosen.construct_block() {
                self.palms.mold_on(1.0).in_medium(chosen.block_medium())
            } else {
                world::BlockMold::cube()
            };
            return Some((chosen, mold));
        }
        self.origin.selected(attire)
    }
}

/// Collaborator handling palm/tray slot swaps and scaled multi-cell module consumption (`3` fields).
pub(super) struct SatchelTransfer {
    palms: PalmStack,
    tray: SatchelTray,
    temper: SatchelTemper,
}

impl SatchelTransfer {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(palms: PalmStack, tray: SatchelTray, temper: SatchelTemper) -> Self {
        Self { palms, tray, temper }
    }

    pub(super) fn selected_construct_block(&self, attire: EvaAttire) -> Option<(HeldRelic, world::BlockMold)> {
        ConstructBlockSelection::new(self.palms, self.tray).selected(attire)
    }

    pub(super) fn selected_holo_relic(&self, attire: EvaAttire) -> Option<(HeldRelic, world::BlockMold)> {
        SelectedRelicSelection::new(
            ConstructBlockSelection::new(self.palms, self.tray),
            self.palms,
            self.tray,
        )
        .selected(attire)
    }

    fn tool_turnable(&self, attire: EvaAttire) -> bool {
        let (r, _) = attire.held_pair();
        r.right_hand_tool()
            && self.selected_construct_block(attire).is_some_and(|(relic, _)| relic.turnable_in_palm())
    }

    pub(super) fn turnable_for(&self, attire: EvaAttire) -> bool {
        let (r, l) = attire.held_pair();
        r.turnable_in_palm() || l.turnable_in_palm() || self.tool_turnable(attire)
    }

    pub(super) fn turn_mold(mut self, attire: EvaAttire) -> PalmStack {
        let (r, l) = attire.held_pair();
        let tool_turn = self.tool_turnable(attire);
        self.palms.map_sides(
            attire,
            r.turnable_in_palm() || tool_turn,
            l.turnable_in_palm(),
            world::BlockMold::turn_clockwise,
        );
        self.palms
    }

    pub(super) fn sync_tripod(
        mut self,
        world: &dyn PlanetaryWorld,
    ) -> (PalmStack, super::super::sight::TripodMount) {
        let turn = self.palms.mold_on(1.0).camera_turn();
        let tripod = world.placed_camera_tripod().map_or(
            super::super::sight::TripodMount::Unmounted,
            |(hub, base_fwd, up)| super::super::sight::TripodMount::Mounted { hub, base_fwd, up, turn },
        );
        self.palms.reset_mold(1.0);
        (self.palms, tripod)
    }

    pub(super) fn confirm_open(self, attire: EvaAttire) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire, bool) {
        if self.tray.eva_suit_tab() {
            let (next_tray, _) = self.tray.toggle_selected_suit_slot();
            return (self.palms, next_tray, self.temper, attire.with_suit_rig(next_tray.suit_rig()), true);
        }
        let (chosen, _) = self.tray.selected_slot();
        if chosen.suit_slot().is_some() {
            let (next_tray, equipped) = self.tray.equip_suit_relic(chosen);
            if equipped {
                return (self.palms, next_tray, self.temper, attire.with_suit_rig(next_tray.suit_rig()), true);
            }
        }
        let next_temper = match ToolNozzle::from_attachment(chosen) {
            Some(nozzle) if self.temper.mounted_nozzle() == nozzle => {
                self.temper.with_nozzle(ToolNozzle::RegolithNozzle)
            }
            Some(nozzle) => self.temper.with_nozzle(nozzle),
            None => self.temper,
        };
        (self.palms, self.tray.closed(), next_temper, attire, true)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_from_hand(
        mut self,
        side: f32,
        attire: EvaAttire,
        eye: Vec3,
        view_dir: Vec3,
        avatar_pos: Vec3,
        mut tripod: super::super::sight::TripodMount,
        world: &mut dyn PlanetaryWorld,
    ) -> (PalmStack, SatchelTray, super::super::sight::TripodMount, SatchelTemper, EvaAttire, bool) {
        let (hand, _) = attire.hand_pair(side);
        let placed_mold = self.palms.mold_on(side).in_medium(hand.block_medium());
        let Some(planned) = world.plan_molded_block(eye, view_dir, avatar_pos, placed_mold) else {
            return (self.palms, self.tray, tripod, self.temper, attire, false);
        };
        if !planned.mount_into(world) {
            return (self.palms, self.tray, tripod, self.temper, attire, false);
        }
        if hand.field_camera() {
            tripod = world.placed_camera_tripod().map_or(
                super::super::sight::TripodMount::Unmounted,
                |(hub, base_fwd, up)| super::super::sight::TripodMount::Mounted {
                    hub, base_fwd, up, turn: placed_mold.camera_turn(),
                },
            );
            self.palms.reset_mold(side);
        } else {
            self.palms.assign_mold(side, placed_mold);
        }
        let focused = self.tray.closed().focused_on(side);
        let (next_tray, refilled) = if hand.field_camera() { (focused, false) } else { focused.taken_stowed(hand) };
        let next_hand = if refilled { hand } else { HeldRelic::EmptyPalm };
        self.palms.assign_blocks(side, u32::from(refilled));
        (self.palms, next_tray, tripod, self.temper, attire.with_hand_relic(side, next_hand), true)
    }

    pub(super) fn transfer_hand(
        mut self,
        side: f32,
        attire: EvaAttire,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire, bool) {
        self.palms.reconcile_attire(attire);
        self.temper.reconcile_attire(attire);
        let (hand, other) = attire.hand_pair(side);
        if self.tray.open() {
            let (chosen, chosen_rank) = self.tray.selected_slot();
            if chosen.gripped() {
                if !chosen.fits_hand(side) {
                    return (self.palms, self.tray.focused_on(side).closed(), self.temper, attire, true);
                }
                let drawn_wear = self.temper.take_stowed_wear(chosen, chosen_rank);
                let (mut next_tray, _) = self.tray.taken_stowed(chosen);
                if hand.gripped() {
                    self.temper.push_stowed_wear(hand, self.temper.palm_wear(side));
                    next_tray = next_tray.stowed_with(hand, self.palms.blocks_on(side));
                }
                self.temper.assign_palm_wear(side, drawn_wear);
                if chosen.placeable_block()
                    && other.placeable_block()
                    && !chosen.independent_palm_mold()
                    && !other.independent_palm_mold()
                {
                    self.palms.sync_mold_from_opposite(side);
                } else if !chosen.placeable_block() || chosen.independent_palm_mold() {
                    self.palms.reset_mold(side);
                }
                self.palms.assign_blocks(side, u32::from(chosen.placeable_block()));
                let closed = next_tray.focused_on(side).closed();
                return (self.palms, closed, self.temper, attire.with_hand_relic(side, chosen), true);
            }
        }
        if hand.gripped() {
            self.temper.push_stowed_wear(hand, self.temper.palm_wear(side));
            self.temper.assign_palm_wear(side, 0);
            let stowed = self.tray.closed().stowed_with(hand, self.palms.blocks_on(side)).focused_on(side);
            self.palms.assign_blocks(side, 0);
            if hand.independent_palm_mold() {
                self.palms.reset_mold(side);
            }
            (self.palms, stowed, self.temper, attire.with_hand_relic(side, HeldRelic::EmptyPalm), true)
        } else if self.tray.open() {
            (self.palms, self.tray.closed(), self.temper, attire, true)
        } else {
            let (next_tray, opened) = self.tray.opened_if_populated(side);
            (self.palms, next_tray, self.temper, attire, opened)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_scaled(
        mut self,
        side: f32,
        attire: EvaAttire,
        eye: Vec3,
        view_dir: Vec3,
        avatar_pos: Vec3,
        spec: ModuleSpec,
        world: &mut dyn PlanetaryWorld,
    ) -> (PalmStack, SatchelTray, SatchelTemper, EvaAttire, bool) {
        let (hand, _) = attire.hand_pair(side);
        if !world.place_scaled_surface_module(eye, view_dir, avatar_pos, spec) {
            return (self.palms, self.tray, self.temper, attire, false);
        }
        let focused = self.tray.closed().focused_on(side);
        let (next_tray, refilled) = focused.taken_stowed(hand);
        let next_hand = if refilled { hand } else { HeldRelic::EmptyPalm };
        self.palms.assign_blocks(side, u32::from(refilled));
        (self.palms, next_tray, self.temper, attire.with_hand_relic(side, next_hand), true)
    }
}
