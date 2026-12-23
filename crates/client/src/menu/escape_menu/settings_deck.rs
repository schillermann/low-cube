use winit::keyboard::KeyCode;
use crate::menu::black_box_panel::{BlackBoxLayout, BlackBoxSelection};
use crate::menu::command_deck::CommandDeck;
use crate::menu::settings_panel::{SettingsPanel, SettingsSelection};
use crate::menu::widget::ScreenPoint;
use crate::surface::{DisplayProfile, UiScale};
use super::phase::ModalPhase;

/// Encapsulated display profile and keyboard focus across the Settings and Flight Log tablet pages (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct SettingsDeck {
    display: DisplayProfile,
    settings: CommandDeck,
    black_box: CommandDeck,
}

impl SettingsDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(display: DisplayProfile, settings: CommandDeck, black_box: CommandDeck) -> Self {
        Self { display, settings, black_box }
    }

    pub(super) const fn windowed() -> Self {
        Self::new(DisplayProfile::windowed(), CommandDeck::first(), CommandDeck::first())
    }

    pub(super) const fn display(self) -> DisplayProfile {
        self.display
    }

    pub(super) fn settings_focus(self) -> SettingsSelection {
        self.settings
            .focused_in(&SettingsSelection::ROWS)
            .unwrap_or(SettingsSelection::Unmatched)
    }

    pub(super) fn black_box_focus(self) -> BlackBoxSelection {
        self.black_box
            .focused_in(&BlackBoxSelection::ROWS)
            .unwrap_or(BlackBoxSelection::Unmatched)
    }

    pub(super) fn sync_display(&mut self, fullscreen: bool, ui_scale: UiScale) {
        self.display = DisplayProfile::from_flags(fullscreen, ui_scale);
    }

    pub(super) fn set_fullscreen(&mut self, fullscreen: bool) {
        self.display = DisplayProfile::from_flags(fullscreen, self.display.ui_scale());
    }

    pub(super) fn set_ui_scale(&mut self, ui_scale: UiScale) {
        self.display = self.display.with_scale(ui_scale);
    }

    pub(super) fn transition_phase(&mut self, from: ModalPhase, to: ModalPhase) {
        match to {
            ModalPhase::SettingsHub => {
                if matches!(from, ModalPhase::ControlSettings | ModalPhase::FlightBlackBox) {
                    self.settings.ensure_focused();
                } else {
                    self.settings.reset_first();
                }
            }
            ModalPhase::FlightBlackBox => self.black_box.reset_first(),
            _ => {}
        }
    }

    pub(super) fn track_pointer(&mut self, phase: ModalPhase, point: ScreenPoint) {
        match phase {
            ModalPhase::SettingsHub => {
                self.settings.track_choice(SettingsPanel::new().select(point), &SettingsSelection::ROWS);
            }
            ModalPhase::FlightBlackBox => {
                self.black_box.track_choice(BlackBoxLayout::new().select(point), &BlackBoxSelection::ROWS);
            }
            _ => {}
        }
    }

    pub(super) fn step_settings_key(&mut self, code: KeyCode) -> Option<SettingsSelection> {
        self.settings.step_key(code, &SettingsSelection::ROWS)
    }

    pub(super) fn step_black_box_key(&mut self, code: KeyCode) -> Option<BlackBoxSelection> {
        self.black_box.step_key(code, &BlackBoxSelection::ROWS)
    }
}
