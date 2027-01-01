use winit::keyboard::KeyCode;
use world::PlanetaryWorld;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::controls::InputTrigger;
use super::impulse::HandImpulse;
use super::nozzle_notice::ToolDeck;
use super::stance::GripManifest;

/// Result of confirming the highlighted inventory slot across the tool-belt confirmation pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConfirmOutcome {
    Ignored,
    Consumed,
    EquippedOffhand,
    Selected,
}

impl ConfirmOutcome {
    pub(super) const fn handled(self) -> bool {
        !matches!(self, Self::Ignored)
    }

    pub(super) const fn selected(self) -> bool {
        matches!(self, Self::Selected)
    }
}

/// Focused contract confirming the highlighted inventory slot on an EVA survivor's tool belt.
pub(super) trait SatchelConfirmation {
    fn confirm(&mut self, avatar: &mut dyn Avatar, deck: &mut ToolDeck) -> ConfirmOutcome;
}

/// Leaf `SatchelConfirmation` confirming the highlighted satchel slot via `Enter` (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct TrayEnterSelection;

impl TrayEnterSelection {
    /// Primary constructor doing nothing except returning the keyboard confirmation leaf.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl SatchelConfirmation for TrayEnterSelection {
    fn confirm(&mut self, avatar: &mut dyn Avatar, _deck: &mut ToolDeck) -> ConfirmOutcome {
        let handled = avatar.dispatch_trigger(InputTrigger::Key(KeyCode::Enter));
        if !handled {
            ConfirmOutcome::Ignored
        } else if avatar.satchel_open() {
            ConfirmOutcome::Consumed
        } else {
            ConfirmOutcome::Selected
        }
    }
}

/// Leaf `SatchelConfirmation` confirming the highlighted satchel slot via mouse click (`2` fields).
pub(super) struct TrayClickSelection<'w> {
    side: f32,
    world: &'w mut dyn PlanetaryWorld,
}

impl<'w> TrayClickSelection<'w> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(side: f32, world: &'w mut dyn PlanetaryWorld) -> Self {
        Self { side, world }
    }
}

impl SatchelConfirmation for TrayClickSelection<'_> {
    fn confirm(&mut self, avatar: &mut dyn Avatar, _deck: &mut ToolDeck) -> ConfirmOutcome {
        let _ = avatar.act_hand(self.side, self.world);
        if avatar.satchel_open() {
            ConfirmOutcome::Ignored
        } else {
            ConfirmOutcome::Selected
        }
    }
}

/// `SatchelConfirmation` decorator routing left-hand defensive gear strictly to the left hand (`1` field).
pub(super) struct OffhandDefenseConfirm<C> {
    origin: C,
}

impl<C> OffhandDefenseConfirm<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: C) -> Self {
        Self { origin }
    }
}

impl<C: SatchelConfirmation> SatchelConfirmation for OffhandDefenseConfirm<C> {
    fn confirm(&mut self, avatar: &mut dyn Avatar, deck: &mut ToolDeck) -> ConfirmOutcome {
        let outcome = self.origin.confirm(avatar, deck);
        if !outcome.selected() {
            return outcome;
        }
        let defense = avatar
            .selected_satchel_block()
            .filter(|(relic, _)| relic.offhand_defense())
            .map(|(relic, _)| relic.code());
        let Some(defense_code) = defense else {
            return outcome;
        };
        let bit = avatar.mounted_bit();
        let grip = GripManifest::new(avatar.snapshot_manifest());
        let (updated, changed) = grip.toggle_offhand_defense(defense_code);
        if changed {
            avatar.commit_manifest(updated);
            avatar.mount_bit(bit);
        }
        ConfirmOutcome::EquippedOffhand
    }
}

/// `SatchelConfirmation` decorator equipping confirmed belt tools, drill bits, or placeable blocks (`1` field).
pub(super) struct BeltItemConfirm<C> {
    origin: C,
}

impl<C> BeltItemConfirm<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: C) -> Self {
        Self { origin }
    }
}

impl<C: SatchelConfirmation> SatchelConfirmation for BeltItemConfirm<C> {
    fn confirm(&mut self, avatar: &mut dyn Avatar, deck: &mut ToolDeck) -> ConfirmOutcome {
        let prev_bit = avatar.mounted_bit();
        let outcome = self.origin.confirm(avatar, deck);
        if !outcome.selected() {
            return outcome;
        }
        let bit = avatar.mounted_bit();
        let manifest = avatar.snapshot_manifest();
        let grip = GripManifest::new(manifest);
        if bit != prev_bit {
            let (updated, drawn) = grip.draw_right_tool(HeldRelic::CoreDrill.code());
            if drawn {
                avatar.commit_manifest(updated);
                avatar.mount_bit(bit);
            }
            *deck = deck.without_stream();
            return outcome;
        }
        let Some((chosen, _)) = avatar.selected_satchel_block() else {
            return outcome;
        };
        let (updated, changed) = if chosen.right_hand_tool() || chosen.right_hand_weapon() {
            grip.draw_right_tool(chosen.code())
        } else if chosen.placeable_block() {
            grip.equip_placeable_block(chosen.code())
        } else {
            (manifest, false)
        };
        if changed {
            avatar.commit_manifest(updated);
            avatar.mount_bit(bit);
        }
        *deck = deck.without_stream().reconcile_coat(&updated);
        outcome
    }
}

/// Composed inventory confirmation pipeline unifying keyboard `Enter` and mouse clicks (`1` field).
pub(super) struct BeltSatchelConfirm<C> {
    pipeline: BeltItemConfirm<OffhandDefenseConfirm<C>>,
}

impl<C: SatchelConfirmation> BeltSatchelConfirm<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(pipeline: BeltItemConfirm<OffhandDefenseConfirm<C>>) -> Self {
        Self { pipeline }
    }

    /// Secondary constructor composing the decorator chain around the leaf confirmation source.
    pub(super) const fn around(leaf: C) -> Self {
        Self::new(BeltItemConfirm::new(OffhandDefenseConfirm::new(leaf)))
    }
}

impl<C: SatchelConfirmation> SatchelConfirmation for BeltSatchelConfirm<C> {
    fn confirm(&mut self, avatar: &mut dyn Avatar, deck: &mut ToolDeck) -> ConfirmOutcome {
        self.pipeline.confirm(avatar, deck)
    }
}

/// Pure-OOP `HandImpulse` decorator routing open-satchel mouse clicks through `BeltSatchelConfirm` (`1` field).
#[derive(Clone, Copy, Debug)]
pub(super) struct SatchelConfirmImpulse<I: HandImpulse> {
    inner: I,
}

impl<I: HandImpulse> SatchelConfirmImpulse<I> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: I) -> Self {
        Self { inner }
    }
}

impl<I: HandImpulse> HandImpulse for SatchelConfirmImpulse<I> {
    fn act(
        &self,
        side: f32,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
        world: &mut dyn PlanetaryWorld,
    ) -> bool {
        if origin.satchel_open() {
            *deck = deck.without_stream();
            let _ = BeltSatchelConfirm::around(TrayClickSelection::new(side, world))
                .confirm(origin, deck);
            return false;
        }
        self.inner.act(side, origin, deck, world)
    }
}
