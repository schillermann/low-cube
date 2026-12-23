#[cfg(test)]
use glam::Vec3;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::holo_slate::GlassSlab;
use crate::surface::{DisplayProfile, UiScale};
use super::nostromo_button::{NostromoButton, NostromoStyle, AMBER, COBALT, ICE_BLUE, MUTED_BLUE};
use super::terminal_dossier::{DossierBriefSlab, DossierFrameSlab, DossierRow, DossierRowsSlab, SplitDeckColumn};
#[cfg(test)]
use super::view::{MenuView, TitledCard};
use super::widget::{ScreenBounds, ScreenPoint};

/// Selection resolved from pointer hover/click or keyboard navigation on the Settings submenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsSelection {
    Unmatched,
    OpenKeybindings,
    ToggleFullscreen,
    CycleUiScale,
    OpenBlackBox,
    ReturnToPauseMenu,
}

impl SettingsSelection {
    pub(crate) const ROWS: [Self; 5] = [
        Self::OpenKeybindings,
        Self::ToggleFullscreen,
        Self::CycleUiScale,
        Self::OpenBlackBox,
        Self::ReturnToPauseMenu,
    ];
}

/// Button content of the Settings submenu decorated by `TitledCard` (`3` private fields).
#[cfg(test)]
pub struct SettingsBody {
    pointer: ScreenPoint,
    log_active: bool,
    display: DisplayProfile,
}

#[cfg(test)]
impl SettingsBody {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pointer: ScreenPoint, log_active: bool, display: DisplayProfile) -> Self {
        Self { pointer, log_active, display }
    }
}

#[cfg(test)]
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

    fn column_row(ny0: f32, ny1: f32) -> ScreenBounds {
        SplitDeckColumn::new().row_ndc(ny0, ny1)
    }

    pub fn keybindings_button(&self) -> ScreenBounds {
        Self::column_row(0.14, 0.26)
    }

    pub fn display_button(&self) -> ScreenBounds {
        Self::column_row(-0.02, 0.10)
    }

    pub fn ui_scale_button(&self) -> ScreenBounds {
        Self::column_row(-0.18, -0.06)
    }

    pub fn log_button(&self) -> ScreenBounds {
        Self::column_row(-0.34, -0.22)
    }

    pub fn back_button(&self) -> ScreenBounds {
        Self::column_row(-0.56, -0.44)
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

    /// Emits all 5 Settings command rows in native 1979 Nostromo MU-TH-UR style onto `frame`.
    pub fn emit_nostromo(
        &self,
        focus: SettingsSelection,
        log_active: bool,
        display: DisplayProfile,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let scale_active = display.ui_scale() != UiScale::Nominal;
        let disp_btn = NostromoButton::new("02", display.display_button_label(), self.display_button(), COBALT, NostromoStyle::Command);
        let disp_btn = if display.fullscreen() { disp_btn.with_badge("FULL") } else { disp_btn };
        let scale_accent = if scale_active { AMBER } else { COBALT };
        let log_accent = if log_active { AMBER } else { COBALT };
        let log_btn = NostromoButton::new("04", "LOG", self.log_button(), log_accent, NostromoStyle::Command);
        let log_btn = if log_active { log_btn.with_badge("REC") } else { log_btn };
        let rows = [
            (SettingsSelection::OpenKeybindings, NostromoButton::new("01", "KEYBINDINGS", self.keybindings_button(), COBALT, NostromoStyle::Command), false),
            (SettingsSelection::ToggleFullscreen, disp_btn, display.fullscreen()),
            (SettingsSelection::CycleUiScale, NostromoButton::new("03", display.scale_button_label(), self.ui_scale_button(), scale_accent, NostromoStyle::Command), scale_active),
            (SettingsSelection::OpenBlackBox, log_btn, log_active),
            (SettingsSelection::ReturnToPauseMenu, NostromoButton::new("05", "BACK", self.back_button(), COBALT, NostromoStyle::Command), false),
        ];
        for (selection, button, active) in rows {
            button.emit(frame, focus == selection, active, target);
        }

        let shell = DossierFrameSlab::new(COBALT, "SYS.CONFIG", "LIVE PROFILE");
        let disp_val = if display.fullscreen() { "FULLSCREEN" } else { "WINDOWED" };
        let disp_col = if display.fullscreen() { AMBER } else { ICE_BLUE };
        let scale_val = match display.ui_scale() {
            UiScale::Nominal => "100% NOMINAL",
            UiScale::Large => "125% LARGE",
            UiScale::ExtraLarge => "150% EXTRA",
        };
        let log_val = if log_active { "RECORDING 120HZ" } else { "SILENT STANDBY" };
        let telemetry = [
            DossierRow::new("DISPLAY", disp_val, disp_col),
            DossierRow::new("UI SCALE", scale_val, scale_accent),
            DossierRow::new("FLIGHT LOG", log_val, if log_active { AMBER } else { MUTED_BLUE }),
            DossierRow::new("KEYBINDS", "27 ACTIONS", ICE_BLUE),
        ];

        let (head, a, b, accent) = match focus {
            SettingsSelection::OpenKeybindings => (
                "01 // KEYBINDINGS",
                "REMAP MOVEMENT, FLIGHT & TOOLS",
                "SAVES IMMEDIATELY TO PROFILE",
                COBALT,
            ),
            SettingsSelection::ToggleFullscreen => (
                "02 // DISPLAY MODE",
                "SWITCH BORDERLESS FULLSCREEN",
                "KEEPS CONSTANT LOGICAL UI SIZE",
                disp_col,
            ),
            SettingsSelection::CycleUiScale => (
                "03 // UI SCALE",
                "CYCLE 100% / 125% / 150% ZOOM",
                "ADJUSTS ALL 3D TABLETS & HUD",
                scale_accent,
            ),
            SettingsSelection::OpenBlackBox => (
                "04 // FLIGHT BLACKBOX",
                "TOGGLE 120HZ RING TELEMETRY",
                "EXPORT POLAROID BUG DOSSIERS",
                log_accent,
            ),
            _ => (
                "05 // RETURN",
                "BACK TO MAIN COMMAND DECK",
                "[ESC] ALSO RETURNS",
                MUTED_BLUE,
            ),
        };
        let tabled = DossierRowsSlab::new(&shell, COBALT, &telemetry);
        DossierBriefSlab::new(&tabled, head, (a, b), accent).emit(frame, target);
    }

    #[cfg(test)]
    pub const fn body(&self, pointer: ScreenPoint, log_active: bool, display: DisplayProfile) -> SettingsBody {
        SettingsBody::new(pointer, log_active, display)
    }

    #[cfg(test)]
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
            self.body(pointer, log_active, display),
        )
    }
}
