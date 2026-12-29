use winit::keyboard::KeyCode;
use world::SatchelManifest;
use crate::attire::HeldRelic;
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::catalog::{SlateCatalog, SlateCategory};

/// Polymorphic visibility state of the frameless Expanse glass slate (no `Option` for half-born state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlateMode {
    Stowed,
    Open { category: SlateCategory, cursor: usize },
}

/// Result produced by interacting with the frameless Expanse Hand Terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlateOutcome {
    Ignored,
    Consumed,
    Fabricated(SatchelManifest),
}

/// Immutable state machine governing the frameless Expanse Hand Terminal (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct SlateConsole {
    mode: SlateMode,
    bindings: ActionBindings,
    spin_phase: f32,
}

impl SlateConsole {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(mode: SlateMode, bindings: ActionBindings, spin_phase: f32) -> Self {
        Self { mode, bindings, spin_phase }
    }

    /// Secondary constructor initializing a stowed glass slate with seeded bindings.
    pub const fn stowed(bindings: ActionBindings) -> Self {
        Self::new(SlateMode::Stowed, bindings, 0.0)
    }

    pub const fn open(&self) -> bool {
        matches!(self.mode, SlateMode::Open { .. })
    }

    pub const fn mode(&self) -> SlateMode {
        self.mode
    }

    pub const fn spin_phase(&self) -> f32 {
        self.spin_phase
    }

    pub const fn with_bindings(self, bindings: ActionBindings) -> Self {
        Self::new(self.mode, bindings, self.spin_phase)
    }

    pub fn matches_controls_legend(&self, trigger: InputTrigger) -> bool {
        self.bindings.matches(ControlAction::ControlsLegend, trigger)
    }

    pub const fn closed(self) -> Self {
        Self::new(SlateMode::Stowed, self.bindings, self.spin_phase)
    }

    pub fn advance_spin(self, dt: f32) -> Self {
        let next = (self.spin_phase + dt * 0.85) % std::f32::consts::TAU;
        Self::new(self.mode, self.bindings, next)
    }

    pub fn handle_trigger(
        self,
        trigger: InputTrigger,
        manifest: SatchelManifest,
        catalog: &dyn SlateCatalog,
    ) -> (Self, SlateOutcome) {
        if self.bindings.matches(ControlAction::GlassSlate, trigger) {
            let next_mode = match self.mode {
                SlateMode::Stowed => SlateMode::Open { category: SlateCategory::HullParts, cursor: 0 },
                SlateMode::Open { .. } => SlateMode::Stowed,
            };
            return (Self::new(next_mode, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        match self.mode {
            SlateMode::Stowed => (self, SlateOutcome::Ignored),
            SlateMode::Open { category, cursor } => {
                self.handle_open_trigger(trigger, category, cursor, manifest, catalog)
            }
        }
    }

    fn handle_open_trigger(
        self,
        trigger: InputTrigger,
        category: SlateCategory,
        cursor: usize,
        manifest: SatchelManifest,
        catalog: &dyn SlateCatalog,
    ) -> (Self, SlateOutcome) {
        if trigger == InputTrigger::Key(KeyCode::Escape) || self.bindings.matches(ControlAction::Satchel, trigger) {
            return (self.closed(), SlateOutcome::Consumed);
        }
        if self.bindings.matches(ControlAction::MoveLeft, trigger) {
            let next_mode = SlateMode::Open { category: category.prev(), cursor: 0 };
            return (Self::new(next_mode, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        if self.bindings.matches(ControlAction::MoveRight, trigger) {
            let next_mode = SlateMode::Open { category: category.next(), cursor: 0 };
            return (Self::new(next_mode, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        let mut entries = Vec::with_capacity(8);
        catalog.collect_category(category, &manifest, &mut entries);
        let len = entries.len().max(1);
        if self.bindings.matches(ControlAction::MoveForward, trigger)
            || self.bindings.matches(ControlAction::MoldLeft, trigger)
        {
            let next_mode = SlateMode::Open { category, cursor: (cursor + len - 1) % len };
            return (Self::new(next_mode, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        if self.bindings.matches(ControlAction::MoveBackward, trigger)
            || self.bindings.matches(ControlAction::MoldRight, trigger)
        {
            let next_mode = SlateMode::Open { category, cursor: (cursor + 1) % len };
            return (Self::new(next_mode, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        if matches!(trigger, InputTrigger::Key(KeyCode::Enter | KeyCode::NumpadEnter)) {
            return self.activate_highlighted(manifest, catalog);
        }
        (self, SlateOutcome::Consumed)
    }

    pub fn activate_highlighted(
        self,
        manifest: SatchelManifest,
        catalog: &dyn SlateCatalog,
    ) -> (Self, SlateOutcome) {
        let SlateMode::Open { category, cursor } = self.mode else {
            return (self, SlateOutcome::Ignored);
        };
        let mut entries = Vec::with_capacity(8);
        catalog.collect_category(category, &manifest, &mut entries);
        if entries.is_empty() {
            return (self, SlateOutcome::Consumed);
        }
        let entry = entries[cursor % entries.len()];
        let Some(mut updated) = entry.fabricate_into_satchel(manifest) else {
            return (self, SlateOutcome::Consumed);
        };
        if entry.product().placeable_block() {
            let (right, left) = updated.held_codes();
            let code = entry.product().code();
            if left == HeldRelic::EmptyPalm.code() {
                updated.reconcile_hands(right, code);
            }
        }
        (self, SlateOutcome::Fabricated(updated))
    }
}
