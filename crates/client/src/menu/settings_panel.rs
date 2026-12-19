use glam::Vec3;
use world::MeshTarget;
use crate::surface::{DisplayProfile, UiScale};
use super::view::{MenuView, TitledCard};
use super::widget::{ScreenBounds, ScreenPoint};

/// Selection resolved from a mouse click on the Settings submenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsSelection {
    Unmatched,
    OpenKeybindings,
    ToggleFullscreen,
    CycleUiScale,
    OpenBlackBox,
    ReturnToPauseMenu,
}

/// Button content of the Settings submenu decorated by `TitledCard` (`3` private fields).
pub struct SettingsBody {
    pointer: ScreenPoint,
    log_active: bool,
    display: DisplayProfile,
}

impl SettingsBody {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pointer: ScreenPoint, log_active: bool, display: DisplayProfile) -> Self {
        Self { pointer, log_active, display }
    }
}

impl MenuView for SettingsBody {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let layout = SettingsPanel::new();
        let display_col = if self.display.fullscreen() {
            Vec3::new(0.18, 0.48, 0.30)
        } else {
            Vec3::new(0.20, 0.34, 0.48)
        };
        let scale_active = self.display.ui_scale() != UiScale::Nominal;
        let scale_col = if scale_active {
            Vec3::new(0.20, 0.44, 0.46)
        } else {
            Vec3::new(0.20, 0.34, 0.48)
        };
        let log_col = if self.log_active {
            Vec3::new(0.50, 0.34, 0.14)
        } else {
            Vec3::new(0.26, 0.28, 0.34)
        };
        layout
            .keybindings_button()
            .emit_button("KEYBINDINGS", self.pointer, Vec3::new(0.28, 0.26, 0.48), false, target);
        layout
            .display_button()
            .emit_button(self.display.display_button_label(), self.pointer, display_col, self.display.fullscreen(), target);
        layout
            .ui_scale_button()
            .emit_button(self.display.scale_button_label(), self.pointer, scale_col, scale_active, target);
        layout
            .log_button()
            .emit_button("LOG", self.pointer, log_col, self.log_active, target);
        layout
            .back_button()
            .emit_button("BACK", self.pointer, Vec3::new(0.24, 0.28, 0.38), false, target);
    }
}

/// Encapsulated Settings submenu layout, hit-testing, and decorated `MenuView` assembly.
pub struct SettingsPanel;

impl SettingsPanel {
    /// Primary constructor initializing the settings submenu layout.
    pub const fn new() -> Self {
        Self
    }

    pub fn keybindings_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.28, 0.14, 0.28, 0.26)
    }

    pub fn display_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.28, -0.02, 0.28, 0.10)
    }

    pub fn ui_scale_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.28, -0.18, 0.28, -0.06)
    }

    pub fn log_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.28, -0.34, 0.28, -0.22)
    }

    pub fn back_button(&self) -> ScreenBounds {
        ScreenBounds::new(-0.28, -0.56, 0.28, -0.44)
    }

    pub fn select(&self, pointer: ScreenPoint) -> SettingsSelection {
        if self.keybindings_button().contains(pointer) {
            SettingsSelection::OpenKeybindings
        } else if self.display_button().contains(pointer) {
            SettingsSelection::ToggleFullscreen
        } else if self.ui_scale_button().contains(pointer) {
            SettingsSelection::CycleUiScale
        } else if self.log_button().contains(pointer) {
            SettingsSelection::OpenBlackBox
        } else if self.back_button().contains(pointer) {
            SettingsSelection::ReturnToPauseMenu
        } else {
            SettingsSelection::Unmatched
        }
    }

    pub const fn view(
        &self,
        pointer: ScreenPoint,
        log_active: bool,
        display: DisplayProfile,
    ) -> TitledCard<'static, SettingsBody> {
        TitledCard::new(
            ScreenBounds::new(-0.36, -0.66, 0.36, 0.44),
            "SETTINGS",
            0.35,
            SettingsBody::new(pointer, log_active, display),
        )
    }
}
