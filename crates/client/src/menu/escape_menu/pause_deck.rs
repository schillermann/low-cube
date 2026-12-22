use world::MeshTarget;
use crate::attire::TabletPresentation;
use crate::menu::pause_panel::{PausePanel, PauseSelection};
use crate::menu::widget::ScreenPoint;

const TABLET_LIFT_ORIGIN: f32 = 0.45;

/// Encapsulated Main Menu glass-tablet lift state and W/S keyboard button focus (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct PauseDeck {
    lift: TabletPresentation,
    focus: PauseSelection,
}

impl PauseDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(lift: TabletPresentation, focus: PauseSelection) -> Self {
        Self { lift, focus }
    }

    pub(super) const fn stowed() -> Self {
        Self::new(TabletPresentation::stowed(), PauseSelection::Resume)
    }

    pub(super) fn open(&mut self) {
        self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        self.focus = PauseSelection::Resume;
    }

    pub(super) fn return_from_subpanel(&mut self) {
        if !self.lift.right_hand_stowed() {
            self.lift = TabletPresentation::new(TABLET_LIFT_ORIGIN);
        }
        if matches!(self.focus, PauseSelection::Unmatched) {
            self.focus = PauseSelection::Resume;
        }
    }

    pub(super) fn stow(&mut self) {
        self.lift = TabletPresentation::stowed();
    }

    pub(super) fn step(&mut self, dt: f32) {
        self.lift = self.lift.step_toward(true, dt);
    }

    pub(super) fn track_pointer(&mut self, pointer: ScreenPoint) {
        self.focus = PausePanel::new().select(pointer);
    }

    pub(super) fn step_up(&mut self) {
        self.focus = self.focus.step_up();
    }

    pub(super) fn step_down(&mut self) {
        self.focus = self.focus.step_down();
    }

    pub(super) const fn focused(&self) -> PauseSelection {
        self.focus
    }

    pub(super) fn emit(&self, hosted: bool, target: &mut dyn MeshTarget) {
        PausePanel::new()
            .focused_tablet(self.focus, hosted, self.lift)
            .emit(target);
    }
}
