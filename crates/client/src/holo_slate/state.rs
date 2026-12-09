use winit::keyboard::KeyCode;
use world::{BlockMold, SatchelManifest};
use crate::attire::ToolNozzle;
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use super::catalog::{BlueprintEntry, SlateCatalog, SlateCategory};

/// Polymorphic visibility state of the frameless Expanse glass slate (no `Option` for half-born state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlateMode {
    Stowed,
    Open { category: SlateCategory, cursor: usize },
}

/// Polymorphic Multi-Tool holographic print selection armed from the glass slate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoloBlueprint {
    Unselected,
    Selected { entry: BlueprintEntry, mold: BlockMold },
}

impl HoloBlueprint {
    pub const fn selected_entry(self) -> Option<(BlueprintEntry, BlockMold)> {
        match self {
            Self::Unselected => None,
            Self::Selected { entry, mold } => Some((entry, mold)),
        }
    }

    pub fn turned_clockwise(self) -> Self {
        match self {
            Self::Unselected => Self::Unselected,
            Self::Selected { entry, mold } => Self::Selected { entry, mold: mold.turn_clockwise() },
        }
    }

    pub fn next_form(self) -> Self {
        match self {
            Self::Unselected => Self::Unselected,
            Self::Selected { entry, mold } => Self::Selected { entry, mold: mold.next_form() },
        }
    }

    pub fn prev_form(self) -> Self {
        match self {
            Self::Unselected => Self::Unselected,
            Self::Selected { entry, mold } => Self::Selected { entry, mold: mold.prev_form() },
        }
    }
}

/// Result produced by interacting with the frameless glass slate console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlateOutcome {
    Ignored,
    Consumed,
    Fabricated(SatchelManifest),
    MountedNozzle(ToolNozzle),
    FabricatedAndMounted(SatchelManifest, ToolNozzle),
    ArmedWorldPrint,
}

/// Immutable state machine governing the frameless Expanse glass slate and armed Multi-Tool blueprint (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct SlateConsole {
    mode: SlateMode,
    blueprint: HoloBlueprint,
    bindings: ActionBindings,
    spin_phase: f32,
}

impl SlateConsole {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        mode: SlateMode,
        blueprint: HoloBlueprint,
        bindings: ActionBindings,
        spin_phase: f32,
    ) -> Self {
        Self { mode, blueprint, bindings, spin_phase }
    }

    /// Secondary constructor initializing a stowed glass slate with seeded bindings.
    pub const fn stowed(bindings: ActionBindings) -> Self {
        Self::new(SlateMode::Stowed, HoloBlueprint::Unselected, bindings, 0.0)
    }

    pub const fn open(&self) -> bool {
        matches!(self.mode, SlateMode::Open { .. })
    }

    pub const fn mode(&self) -> SlateMode {
        self.mode
    }

    pub const fn blueprint(&self) -> HoloBlueprint {
        self.blueprint
    }

    pub const fn spin_phase(&self) -> f32 {
        self.spin_phase
    }

    pub const fn with_bindings(self, bindings: ActionBindings) -> Self {
        Self::new(self.mode, self.blueprint, bindings, self.spin_phase)
    }

    pub fn matches_controls_legend(&self, trigger: InputTrigger) -> bool {
        self.bindings.matches(ControlAction::ControlsLegend, trigger)
    }

    pub const fn closed(self) -> Self {
        Self::new(SlateMode::Stowed, self.blueprint, self.bindings, self.spin_phase)
    }

    pub const fn disarmed(self) -> Self {
        Self::new(self.mode, HoloBlueprint::Unselected, self.bindings, self.spin_phase)
    }

    pub fn advance_spin(self, dt: f32) -> Self {
        let next = (self.spin_phase + dt * 0.85) % std::f32::consts::TAU;
        Self::new(self.mode, self.blueprint, self.bindings, next)
    }

    pub fn handle_trigger(
        self,
        trigger: InputTrigger,
        multi_tool_held: bool,
        manifest: SatchelManifest,
        catalog: &dyn SlateCatalog,
    ) -> (Self, SlateOutcome) {
        if self.bindings.matches(ControlAction::GlassSlate, trigger) {
            let next_mode = match self.mode {
                SlateMode::Stowed => SlateMode::Open { category: SlateCategory::HullParts, cursor: 0 },
                SlateMode::Open { .. } => SlateMode::Stowed,
            };
            return (Self::new(next_mode, self.blueprint, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        match self.mode {
            SlateMode::Stowed => self.handle_stowed_trigger(trigger, multi_tool_held),
            SlateMode::Open { category, cursor } => {
                self.handle_open_trigger(trigger, category, cursor, manifest, catalog)
            }
        }
    }

    fn handle_stowed_trigger(self, trigger: InputTrigger, multi_tool_held: bool) -> (Self, SlateOutcome) {
        if !multi_tool_held || matches!(self.blueprint, HoloBlueprint::Unselected) {
            return (self, SlateOutcome::Ignored);
        }
        if self.bindings.matches(ControlAction::MoldForm, trigger) {
            let next = Self::new(self.mode, self.blueprint.turned_clockwise(), self.bindings, self.spin_phase);
            return (next, SlateOutcome::Consumed);
        }
        if self.bindings.matches(ControlAction::MoldRight, trigger) {
            let next = Self::new(self.mode, self.blueprint.next_form(), self.bindings, self.spin_phase);
            return (next, SlateOutcome::Consumed);
        }
        if self.bindings.matches(ControlAction::MoldLeft, trigger) {
            let next = Self::new(self.mode, self.blueprint.prev_form(), self.bindings, self.spin_phase);
            return (next, SlateOutcome::Consumed);
        }
        (self, SlateOutcome::Ignored)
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
            return (Self::new(next_mode, self.blueprint, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        if self.bindings.matches(ControlAction::MoveRight, trigger) {
            let next_mode = SlateMode::Open { category: category.next(), cursor: 0 };
            return (Self::new(next_mode, self.blueprint, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        let mut entries = Vec::with_capacity(8);
        catalog.collect_category(category, &manifest, &mut entries);
        let len = entries.len().max(1);
        if self.bindings.matches(ControlAction::MoveForward, trigger)
            || self.bindings.matches(ControlAction::MoldLeft, trigger)
        {
            let next_mode = SlateMode::Open { category, cursor: (cursor + len - 1) % len };
            return (Self::new(next_mode, self.blueprint, self.bindings, self.spin_phase), SlateOutcome::Consumed);
        }
        if self.bindings.matches(ControlAction::MoveBackward, trigger)
            || self.bindings.matches(ControlAction::MoldRight, trigger)
        {
            let next_mode = SlateMode::Open { category, cursor: (cursor + 1) % len };
            return (Self::new(next_mode, self.blueprint, self.bindings, self.spin_phase), SlateOutcome::Consumed);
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
        if let Some(nozzle) = entry.nozzle_extension() {
            if nozzle.owned_in(&manifest) {
                return (self, SlateOutcome::MountedNozzle(nozzle));
            }
            if let Some(updated) = entry.fabricate_into_satchel(manifest) {
                return (self, SlateOutcome::FabricatedAndMounted(updated, nozzle));
            }
            return (self, SlateOutcome::Consumed);
        }
        if entry.world_printable() {
            let armed = HoloBlueprint::Selected { entry, mold: entry.print_mold(BlockMold::cube()) };
            return (
                Self::new(SlateMode::Stowed, armed, self.bindings, self.spin_phase),
                SlateOutcome::ArmedWorldPrint,
            );
        }
        if let Some(updated) = entry.fabricate_into_satchel(manifest) {
            return (self, SlateOutcome::Fabricated(updated));
        }
        (self, SlateOutcome::Consumed)
    }
}
