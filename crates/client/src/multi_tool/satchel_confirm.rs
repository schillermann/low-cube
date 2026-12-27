use winit::keyboard::KeyCode;
use world::PlanetaryWorld;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::controls::InputTrigger;
use super::impulse::HandImpulse;
use super::nozzle_notice::ToolDeck;
use super::stance::GripManifest;

/// Result of confirming the highlighted inventory slot across the Multi-Tool decorator pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConfirmOutcome {
    Ignored,
    EquippedOffhand,
    SelectedForTool,
}

impl ConfirmOutcome {
    pub(super) const fn handled(self) -> bool {
        !matches!(self, Self::Ignored)
    }

    pub(super) const fn for_right_tool(self) -> bool {
        matches!(self, Self::SelectedForTool)
    }
}

/// Focused contract confirming the highlighted inventory slot on an EVA survivor's Multi-Tool deck.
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
        if handled && !avatar.satchel_open() {
            ConfirmOutcome::SelectedForTool
        } else {
            ConfirmOutcome::Ignored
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
            ConfirmOutcome::SelectedForTool
        }
    }
}

/// `SatchelConfirmation` decorator routing left-hand defensive gear (e.g. shields) strictly to the left hand (`1` field).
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
        if !outcome.for_right_tool() {
            return outcome;
        }
        let defense = avatar
            .selected_satchel_block()
            .filter(|(relic, _)| relic.offhand_defense())
            .map(|(relic, _)| relic.code());
        let Some(defense_code) = defense else {
            return outcome;
        };
        let nozzle = avatar.mounted_nozzle();
        let grip = GripManifest::new(avatar.snapshot_manifest());
        let (updated, changed) = grip.toggle_offhand_defense(defense_code);
        if changed {
            avatar.commit_manifest(updated);
            avatar.mount_nozzle(nozzle);
        }
        ConfirmOutcome::EquippedOffhand
    }
}

/// `SatchelConfirmation` decorator auto-drawing the right-hand Multi-Tool when confirming from `HandsFree` (`1` field).
pub(super) struct RightToolDraw<C> {
    origin: C,
}

impl<C> RightToolDraw<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: C) -> Self {
        Self { origin }
    }
}

impl<C: SatchelConfirmation> SatchelConfirmation for RightToolDraw<C> {
    fn confirm(&mut self, avatar: &mut dyn Avatar, deck: &mut ToolDeck) -> ConfirmOutcome {
        let outcome = self.origin.confirm(avatar, deck);
        if !outcome.for_right_tool() {
            return outcome;
        }
        if avatar.tool_muzzle().is_none() {
            let nozzle = avatar.mounted_nozzle();
            let grip = GripManifest::new(avatar.snapshot_manifest());
            let (updated, drawn) = grip.draw_right_tool(HeldRelic::RigWrench.code());
            if drawn {
                avatar.commit_manifest(updated);
                avatar.mount_nozzle(nozzle);
            }
        }
        outcome
    }
}

/// `SatchelConfirmation` decorator switching the Multi-Tool into Construct mode (or Excavate on nozzle swap) (`1` field).
pub(super) struct ConstructStanceConfirm<C> {
    origin: C,
}

impl<C> ConstructStanceConfirm<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: C) -> Self {
        Self { origin }
    }
}

impl<C: SatchelConfirmation> SatchelConfirmation for ConstructStanceConfirm<C> {
    fn confirm(&mut self, avatar: &mut dyn Avatar, deck: &mut ToolDeck) -> ConfirmOutcome {
        let prev_nozzle = avatar.mounted_nozzle();
        let outcome = self.origin.confirm(avatar, deck);
        if !outcome.for_right_tool() {
            return outcome;
        }
        if avatar.tool_muzzle().is_some() {
            if avatar.mounted_nozzle() != prev_nozzle {
                let manifest = avatar.snapshot_manifest();
                *deck = deck.entering_excavate().reconcile_coat(&manifest);
            } else {
                avatar.mount_nozzle(avatar.mounted_nozzle().for_construct());
                *deck = deck.entering_construct();
            }
        }
        outcome
    }
}

/// Composed Multi-Tool inventory confirmation pipeline unifying keyboard `Enter` and mouse clicks (`1` field).
pub(super) struct HoloSatchelConfirm<C> {
    pipeline: ConstructStanceConfirm<RightToolDraw<OffhandDefenseConfirm<C>>>,
}

impl<C: SatchelConfirmation> HoloSatchelConfirm<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        pipeline: ConstructStanceConfirm<RightToolDraw<OffhandDefenseConfirm<C>>>,
    ) -> Self {
        Self { pipeline }
    }

    /// Secondary constructor composing the full decorator chain around the leaf confirmation source.
    pub(super) const fn around(leaf: C) -> Self {
        Self::new(ConstructStanceConfirm::new(RightToolDraw::new(
            OffhandDefenseConfirm::new(leaf),
        )))
    }
}

impl<C: SatchelConfirmation> SatchelConfirmation for HoloSatchelConfirm<C> {
    fn confirm(&mut self, avatar: &mut dyn Avatar, deck: &mut ToolDeck) -> ConfirmOutcome {
        self.pipeline.confirm(avatar, deck)
    }
}

/// Pure-OOP `HandImpulse` decorator routing open-satchel mouse clicks through `HoloSatchelConfirm` (`1` field).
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
            let _ = HoloSatchelConfirm::around(TrayClickSelection::new(side, world))
                .confirm(origin, deck);
            return false;
        }
        self.inner.act(side, origin, deck, world)
    }
}
