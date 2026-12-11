use winit::keyboard::KeyCode;
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::nozzle_notice::ToolDeck;
use super::stance::GripManifest;

/// Focused contract dispatching keyboard and wheel triggers through composable Multi-Tool decorators.
pub(super) trait ToolTrigger {
    fn dispatch(&self, trigger: InputTrigger, origin: &mut dyn Avatar, deck: &mut ToolDeck) -> bool;
}

/// Base `ToolTrigger` forwarding unhandled triggers directly to the wrapped `Avatar` (`0` fields).
pub(super) struct OriginTrigger;

impl OriginTrigger {
    /// Primary constructor doing nothing except returning the unit trigger leaf.
    pub(super) const fn new() -> Self {
        Self
    }
}

impl ToolTrigger for OriginTrigger {
    fn dispatch(&self, trigger: InputTrigger, origin: &mut dyn Avatar, _deck: &mut ToolDeck) -> bool {
        origin.dispatch_trigger(trigger)
    }
}

/// `ToolTrigger` decorator handling Multi-Tool holster (`SatchelRight`) and mode toggle (`SatchelLeft`) (`2` fields).
pub(super) struct ToolStanceTrigger<T> {
    origin: T,
    bindings: ActionBindings,
}

impl<T> ToolStanceTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T, bindings: ActionBindings) -> Self {
        Self { origin, bindings }
    }
}

impl<T: ToolTrigger> ToolTrigger for ToolStanceTrigger<T> {
    fn dispatch(&self, trigger: InputTrigger, origin: &mut dyn Avatar, deck: &mut ToolDeck) -> bool {
        if self.bindings.matches(ControlAction::SatchelRight, trigger) {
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
        if self.bindings.matches(ControlAction::SatchelLeft, trigger) {
            if origin.tool_muzzle().is_none() {
                return false;
            }
            *deck = deck.toggled_mode();
            return true;
        }
        if origin.mounted_nozzle().coating_nozzle()
            && deck.stance(origin.tool_muzzle().is_some()).excavating_mode()
        {
            match trigger {
                InputTrigger::WheelUp => {
                    *deck = deck.cycled_coat(-1);
                    return true;
                }
                InputTrigger::WheelDown => {
                    *deck = deck.cycled_coat(1);
                    return true;
                }
                _ => {}
            }
        }
        self.origin.dispatch(trigger, origin, deck)
    }
}

/// `ToolTrigger` decorator intercepting open-inventory triggers to block hand-equip keys and confirm Multi-Tool holograms (`2` fields).
pub(super) struct SatchelHoloTrigger<T> {
    origin: T,
    bindings: ActionBindings,
}

impl<T> SatchelHoloTrigger<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(origin: T, bindings: ActionBindings) -> Self {
        Self { origin, bindings }
    }
}

impl<T: ToolTrigger> ToolTrigger for SatchelHoloTrigger<T> {
    fn dispatch(&self, trigger: InputTrigger, origin: &mut dyn Avatar, deck: &mut ToolDeck) -> bool {
        if !origin.satchel_open() {
            return self.origin.dispatch(trigger, origin, deck);
        }
        if self.bindings.matches(ControlAction::SatchelLeft, trigger)
            || self.bindings.matches(ControlAction::SatchelRight, trigger)
        {
            return false;
        }
        let handled = origin.dispatch_trigger(trigger);
        if handled && trigger == InputTrigger::Key(KeyCode::Enter) && origin.tool_muzzle().is_some() {
            *deck = deck.entering_construct();
        }
        handled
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
    fn dispatch(&self, trigger: InputTrigger, origin: &mut dyn Avatar, deck: &mut ToolDeck) -> bool {
        if origin.typing_text() || origin.helm_occupied() {
            return origin.dispatch_trigger(trigger);
        }
        self.origin.dispatch(trigger, origin, deck)
    }
}
