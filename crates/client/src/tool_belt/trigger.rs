use winit::keyboard::KeyCode;
use crate::avatar::Avatar;
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::nozzle_notice::ToolDeck;
use super::satchel_confirm::{BeltSatchelConfirm, SatchelConfirmation, TrayEnterSelection};
use super::stance::GripManifest;

/// Focused contract dispatching keyboard and wheel triggers through composable tool-belt decorators.
pub(super) trait ToolTrigger {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool;
}

/// Origin `ToolTrigger` forwarding unhandled triggers directly to the wrapped `Avatar` (`0` fields).
pub(super) struct OriginTrigger;

impl OriginTrigger {
    /// Primary constructor doing nothing except returning the unit trigger leaf.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl ToolTrigger for OriginTrigger {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        _bindings: ActionBindings,
        origin: &mut dyn Avatar,
        _deck: &mut ToolDeck,
    ) -> bool {
        origin.dispatch_trigger(trigger)
    }
}

/// `ToolTrigger` decorator cycling owned `CoreDrill` bits on `ControlAction::BitCycle` (`1` field).
pub(super) struct BitCycleTrigger<T> {
    origin: T,
}

impl<T> BitCycleTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for BitCycleTrigger<T> {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        if bindings.matches(ControlAction::BitCycle, trigger) {
            let manifest = origin.snapshot_manifest();
            if !GripManifest::new(manifest).active_belt_tool().drilling() {
                return false;
            }
            let next = origin.mounted_bit().next_owned(&manifest);
            origin.mount_bit(next);
            *deck = deck.without_stream();
            return true;
        }
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// `ToolTrigger` decorator cycling owned pigment canisters on mouse wheel when `CoatGun` is held (`1` field).
pub(super) struct CoatWheelTrigger<T> {
    origin: T,
}

impl<T> CoatWheelTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for CoatWheelTrigger<T> {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        let manifest = origin.snapshot_manifest();
        if GripManifest::new(manifest).active_belt_tool().coating() {
            if bindings.matches(ControlAction::MoldLeft, trigger) || trigger == InputTrigger::WheelUp {
                *deck = deck.cycled_owned_coat(-1, &manifest);
                return true;
            }
            if bindings.matches(ControlAction::MoldRight, trigger) || trigger == InputTrigger::WheelDown {
                *deck = deck.cycled_owned_coat(1, &manifest);
                return true;
            }
        }
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// `ToolTrigger` decorator cycling owned belt tools on `E` (`MultiTool`) and toggling `CoatGun` strip mode (`1` field).
pub(super) struct BeltCycleTrigger<T> {
    origin: T,
}

impl<T> BeltCycleTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for BeltCycleTrigger<T> {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        if bindings.matches(ControlAction::BeltTool, trigger) {
            let bit = origin.mounted_bit();
            let manifest = origin.snapshot_manifest();
            let (updated, changed) = GripManifest::new(manifest).cycle_belt_tool();
            *deck = deck.without_stream().reconcile_coat(&updated);
            if changed {
                origin.commit_manifest(updated);
                origin.mount_bit(bit);
            }
            return true;
        }
        if bindings.matches(ControlAction::ToolMode, trigger) {
            let manifest = origin.snapshot_manifest();
            if GripManifest::new(manifest).active_belt_tool().coating() {
                *deck = deck.toggled_coat_action().reconcile_coat(&manifest);
                return true;
            }
            return false;
        }
        if trigger == InputTrigger::Key(KeyCode::KeyQ) {
            return false;
        }
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// `ToolTrigger` decorator intercepting open-inventory triggers to confirm belt tools and blocks (`1` field).
pub(super) struct SatchelBeltTrigger<T> {
    origin: T,
}

impl<T> SatchelBeltTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for SatchelBeltTrigger<T> {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        if !origin.satchel_open() {
            return self.origin.dispatch(trigger, bindings, origin, deck);
        }
        if bindings.matches(ControlAction::ToolMode, trigger)
            || bindings.matches(ControlAction::BeltTool, trigger)
            || trigger == InputTrigger::Key(KeyCode::KeyQ)
        {
            return false;
        }
        if matches!(trigger, InputTrigger::Key(KeyCode::Enter | KeyCode::NumpadEnter)) {
            return BeltSatchelConfirm::around(TrayEnterSelection::new())
                .confirm(origin, deck)
                .handled();
        }
        origin.dispatch_trigger(trigger)
    }
}

/// `ToolTrigger` decorator bypassing tool-belt trigger handling while chat input or ship helm is active (`1` field).
pub(super) struct ModalBypassTrigger<T> {
    origin: T,
}

impl<T> ModalBypassTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for ModalBypassTrigger<T> {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        if origin.typing_text() || origin.helm_occupied() {
            return origin.dispatch_trigger(trigger);
        }
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// Domain envelope concealing the coat-wheel and belt-cycle trigger pair (`1` field).
struct ActiveBeltTriggers {
    origin: CoatWheelTrigger<BeltCycleTrigger<OriginTrigger>>,
}

impl ActiveBeltTriggers {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: CoatWheelTrigger<BeltCycleTrigger<OriginTrigger>>) -> Self {
        Self { origin }
    }

    const fn assembled() -> Self {
        Self::new(CoatWheelTrigger::new(BeltCycleTrigger::new(OriginTrigger::new())))
    }
}

impl ToolTrigger for ActiveBeltTriggers {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// Domain envelope concealing the bit-cycle and active belt trigger stack (`1` field).
pub(super) struct BeltTriggers {
    origin: BitCycleTrigger<ActiveBeltTriggers>,
}

impl BeltTriggers {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: BitCycleTrigger<ActiveBeltTriggers>) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling the bit, coat-wheel, and belt-cycle triggers.
    pub(super) const fn assembled() -> Self {
        Self::new(BitCycleTrigger::new(ActiveBeltTriggers::assembled()))
    }
}

impl ToolTrigger for BeltTriggers {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}
