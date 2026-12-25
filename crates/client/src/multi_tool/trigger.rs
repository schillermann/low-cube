use winit::keyboard::KeyCode;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::nozzle_notice::ToolDeck;
use super::satchel_confirm::{HoloSatchelConfirm, SatchelConfirmation, TrayEnterSelection};
use super::stance::GripManifest;

/// Focused contract dispatching keyboard and wheel triggers through composable Multi-Tool decorators.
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

/// `ToolTrigger` decorator cycling owned Multi-Tool barrel attachments on `ControlAction::NozzleCycle` (`1` field).
pub(super) struct NozzleCycleTrigger<T> {
    origin: T,
}

impl<T> NozzleCycleTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for NozzleCycleTrigger<T> {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        if bindings.matches(ControlAction::NozzleCycle, trigger) {
            if origin.tool_muzzle().is_none() {
                return false;
            }
            let manifest = origin.snapshot_manifest();
            let next = origin.mounted_nozzle().next_owned(&manifest);
            origin.mount_nozzle(next);
            *deck = deck.entering_excavate().reconcile_coat(&manifest);
            return true;
        }
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// `ToolTrigger` decorator cycling owned pigment canisters on mouse wheel when `COAT NOZZLE` is mounted (`1` field).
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
        if origin.mounted_nozzle().coating_nozzle() && origin.tool_muzzle().is_some() {
            if bindings.matches(ControlAction::MoldLeft, trigger) || trigger == InputTrigger::WheelUp {
                let manifest = origin.snapshot_manifest();
                *deck = deck.cycled_owned_coat(-1, &manifest);
                return true;
            }
            if bindings.matches(ControlAction::MoldRight, trigger) || trigger == InputTrigger::WheelDown {
                let manifest = origin.snapshot_manifest();
                *deck = deck.cycled_owned_coat(1, &manifest);
                return true;
            }
        }
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// `ToolTrigger` decorator handling Multi-Tool holster (`MultiTool`) and mode toggle (`ToolMode`) (`1` field).
pub(super) struct ToolStanceTrigger<T> {
    origin: T,
}

impl<T> ToolStanceTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for ToolStanceTrigger<T> {
    fn dispatch(
        &self,
        trigger: InputTrigger,
        bindings: ActionBindings,
        origin: &mut dyn Avatar,
        deck: &mut ToolDeck,
    ) -> bool {
        if bindings.matches(ControlAction::MultiTool, trigger) {
            let nozzle = origin.mounted_nozzle();
            let grip = GripManifest::new(origin.snapshot_manifest());
            let (updated, next_deck, changed) = deck.toggled_holster(grip, HeldRelic::RigWrench.code());
            *deck = next_deck;
            if changed {
                origin.commit_manifest(updated);
                origin.mount_nozzle(nozzle);
            }
            return true;
        }
        if bindings.matches(ControlAction::ToolMode, trigger) {
            if origin.tool_muzzle().is_none() {
                return false;
            }
            if origin.mounted_nozzle().coating_nozzle() {
                let manifest = origin.snapshot_manifest();
                *deck = deck.toggled_coat_action().reconcile_coat(&manifest);
            } else {
                *deck = deck.toggled_mode();
            }
            return true;
        }
        if trigger == InputTrigger::Key(KeyCode::KeyQ) {
            return false;
        }
        self.origin.dispatch(trigger, bindings, origin, deck)
    }
}

/// `ToolTrigger` decorator intercepting open-inventory triggers to block hand-equip keys and confirm Multi-Tool holograms (`1` field).
pub(super) struct SatchelHoloTrigger<T> {
    origin: T,
}

impl<T> SatchelHoloTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: ToolTrigger> ToolTrigger for SatchelHoloTrigger<T> {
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
            || bindings.matches(ControlAction::MultiTool, trigger)
            || trigger == InputTrigger::Key(KeyCode::KeyQ)
        {
            return false;
        }
        if matches!(trigger, InputTrigger::Key(KeyCode::Enter | KeyCode::NumpadEnter)) {
            return HoloSatchelConfirm::around(TrayEnterSelection::new())
                .confirm(origin, deck)
                .handled();
        }
        origin.dispatch_trigger(trigger)
    }
}

/// `ToolTrigger` decorator bypassing Multi-Tool trigger handling while chat input or ship helm is active (`1` field).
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

/// Domain envelope concealing the nozzle-cycle, coat-wheel, and tool-stance trigger stack (`1` field).
pub(super) struct NozzleTriggers {
    origin: NozzleCycleTrigger<CoatWheelTrigger<ToolStanceTrigger<OriginTrigger>>>,
}

impl NozzleTriggers {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        origin: NozzleCycleTrigger<CoatWheelTrigger<ToolStanceTrigger<OriginTrigger>>>,
    ) -> Self {
        Self { origin }
    }

    /// Secondary constructor assembling the barrel and stance triggers without duplicating `ActionBindings`.
    pub(super) const fn assembled() -> Self {
        let stance = ToolStanceTrigger::new(OriginTrigger::new());
        let wheel = CoatWheelTrigger::new(stance);
        Self::new(NozzleCycleTrigger::new(wheel))
    }
}

impl ToolTrigger for NozzleTriggers {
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
