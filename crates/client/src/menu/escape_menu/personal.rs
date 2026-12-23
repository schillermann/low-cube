use glam::Mat4;
use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::menu::black_box_panel::{BlackBoxDirective, BlackBoxPanel, BlackBoxSelection};
use crate::menu::clipboard::TextClipboard;
use crate::menu::settings::{ControlPanel, SavedControls, SettingsDirective};
use crate::menu::settings_panel::{SettingsPanel, SettingsSelection};
use crate::menu::studio::{SavedWardrobe, StudioDirective, WardrobePanel};
use crate::menu::view::MenuView;
use crate::menu::widget::ScreenPoint;
use crate::surface::{PlatformSurface, UiScale};
use super::phase::ModalPhase;
use super::settings_deck::SettingsDeck;

/// Encapsulated Character Wardrobe, Keybinding Settings, Flight Blackbox, and Settings tablet deck (`4` fields).
pub(super) struct PersonalPanels {
    studio: Box<dyn WardrobePanel>,
    settings: Box<dyn ControlPanel>,
    black_box: BlackBoxPanel,
    deck: SettingsDeck,
}

impl PersonalPanels {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn from_parts(
        studio: Box<dyn WardrobePanel>,
        settings: Box<dyn ControlPanel>,
        black_box: BlackBoxPanel,
        deck: SettingsDeck,
    ) -> Self {
        Self { studio, settings, black_box, deck }
    }

    pub(super) fn new(
        studio: Box<dyn WardrobePanel>,
        settings: Box<dyn ControlPanel>,
        black_box: BlackBoxPanel,
    ) -> Self {
        Self::from_parts(studio, settings, black_box, SettingsDeck::windowed())
    }

    pub(super) fn live(report_clipboard: Box<dyn TextClipboard>) -> Self {
        Self::new(
            Box::new(SavedWardrobe::live()),
            Box::new(SavedControls::live()),
            BlackBoxPanel::with_clipboard(report_clipboard),
        )
    }

    pub(super) fn sync_display(&mut self, fullscreen: bool, ui_scale: UiScale) {
        self.deck.sync_display(fullscreen, ui_scale);
    }

    pub(super) fn transition_phase(&mut self, from: ModalPhase, to: ModalPhase) {
        self.deck.transition_phase(from, to);
    }

    pub(super) fn cancel_rebind(&mut self) {
        self.settings.cancel_focus();
    }

    pub(super) fn release_grip(&mut self) {
        self.studio.release_grip();
    }

    pub(super) fn move_pointer(&mut self, phase: ModalPhase, point: ScreenPoint) {
        match phase {
            ModalPhase::CharacterWardrobe => self.studio.move_pointer(point),
            ModalPhase::ControlSettings => self.settings.move_pointer(point),
            ModalPhase::SettingsHub | ModalPhase::FlightBlackBox => self.deck.track_pointer(phase, point),
            _ => {}
        }
    }

    pub(super) fn focus_wardrobe(&mut self, point: ScreenPoint) {
        self.studio.move_pointer(point);
    }

    fn activate_settings(
        &mut self,
        selection: SettingsSelection,
        pointer: ScreenPoint,
        surface: &dyn PlatformSurface,
    ) -> ModalPhase {
        match selection {
            SettingsSelection::OpenKeybindings => {
                self.settings.move_pointer(pointer);
                ModalPhase::ControlSettings
            }
            SettingsSelection::ToggleFullscreen => {
                let next = surface.toggle_fullscreen();
                self.deck.set_fullscreen(next);
                ModalPhase::SettingsHub
            }
            SettingsSelection::CycleUiScale => {
                let next = surface.cycle_ui_scale();
                self.deck.set_ui_scale(next);
                ModalPhase::SettingsHub
            }
            SettingsSelection::OpenBlackBox => ModalPhase::FlightBlackBox,
            SettingsSelection::ReturnToPauseMenu => ModalPhase::EscapePause,
            SettingsSelection::Unmatched => ModalPhase::SettingsHub,
        }
    }

    fn activate_black_box(
        &mut self,
        selection: BlackBoxSelection,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalPhase {
        match self.black_box.activate(selection, avatar) {
            BlackBoxDirective::StayInBlackBox => ModalPhase::FlightBlackBox,
            BlackBoxDirective::ReturnToSettings => ModalPhase::SettingsHub,
            BlackBoxDirective::ResumeWithPolaroid => {
                surface.capture_cursor();
                ModalPhase::Gameplay
            }
        }
    }

    pub(super) fn press_panel(
        &mut self,
        phase: ModalPhase,
        pointer: ScreenPoint,
        surface: &dyn PlatformSurface,
        mut avatar: &mut dyn Avatar,
    ) -> ModalPhase {
        match phase {
            ModalPhase::CharacterWardrobe => {
                if matches!(self.studio.press_pointer(&mut avatar), StudioDirective::ReturnToPauseMenu) {
                    ModalPhase::EscapePause
                } else {
                    phase
                }
            }
            ModalPhase::SettingsHub => {
                self.activate_settings(SettingsPanel::new().select(pointer), pointer, surface)
            }
            ModalPhase::ControlSettings => {
                if matches!(self.settings.press_pointer(&mut avatar), SettingsDirective::ReturnToSettings) {
                    ModalPhase::SettingsHub
                } else {
                    phase
                }
            }
            ModalPhase::FlightBlackBox => {
                match self.black_box.press_pointer(pointer, avatar) {
                    BlackBoxDirective::StayInBlackBox => phase,
                    BlackBoxDirective::ReturnToSettings => ModalPhase::SettingsHub,
                    BlackBoxDirective::ResumeWithPolaroid => {
                        surface.capture_cursor();
                        ModalPhase::Gameplay
                    }
                }
            }
            _ => phase,
        }
    }

    pub(super) fn handle_key(
        &mut self,
        phase: ModalPhase,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        mut avatar: &mut dyn Avatar,
    ) -> ModalPhase {
        match phase {
            ModalPhase::CharacterWardrobe => {
                let _ = self.studio.handle_key(code, &mut avatar);
                phase
            }
            ModalPhase::ControlSettings => {
                let _ = self.settings.handle_trigger(InputTrigger::Key(code), &mut avatar);
                phase
            }
            ModalPhase::SettingsHub if !ctrl_held => {
                if let Some(selection) = self.deck.step_settings_key(code) {
                    self.activate_settings(selection, ScreenPoint::center(), surface)
                } else {
                    phase
                }
            }
            ModalPhase::FlightBlackBox if !ctrl_held => {
                if let Some(selection) = self.deck.step_black_box_key(code) {
                    self.activate_black_box(selection, surface, avatar)
                } else {
                    phase
                }
            }
            _ => phase,
        }
    }

    pub(super) fn handle_trigger(&mut self, trigger: InputTrigger, mut avatar: &mut dyn Avatar) -> bool {
        self.settings.handle_trigger(trigger, &mut avatar)
    }

    pub(super) fn sync_controls(&self, mut controls: &mut dyn KeyboardControls) {
        self.settings.sync_controls(&mut controls);
    }

    pub(super) fn step_wardrobe(&mut self, dt: f32) {
        self.studio.step(dt);
    }

    pub(super) fn emit_stage(&self, target: &mut dyn MeshTarget) {
        self.studio.emit_stage(target);
    }

    pub(super) fn stage_projection(&self, aspect: f32) -> Mat4 {
        self.studio.stage_projection(aspect)
    }

    pub(super) fn emit_tablet_page(
        &self,
        phase: ModalPhase,
        avatar: &dyn Avatar,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        match phase {
            ModalPhase::SettingsHub => {
                SettingsPanel::new().emit_nostromo(
                    self.deck.settings_focus(),
                    avatar.black_box_active(),
                    self.deck.display(),
                    frame,
                    target,
                );
            }
            ModalPhase::FlightBlackBox => {
                self.black_box.emit_nostromo(self.deck.black_box_focus(), avatar, frame, target);
            }
            _ => {}
        }
    }

    pub(super) fn emit_ui(&self, phase: ModalPhase, _pointer: ScreenPoint, _avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        match phase {
            ModalPhase::CharacterWardrobe => (&*self.studio).emit(target),
            ModalPhase::ControlSettings => (&*self.settings).emit(target),
            _ => {}
        }
    }
}
