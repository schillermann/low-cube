use crate::attire::TabletPresentation;
use super::pause_tablet::{MainMenuTablet, TABLET_DISTANCE, TABLET_FOV_DEG};
use super::widget::{AspectCanvas, ScreenBounds, ScreenPoint};

/// Selection resolved from pointer hover/click or keyboard navigation on the Main Pause Menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseSelection {
    Unmatched,
    Resume,
    OpenWorlds,
    OpenMultiplayer,
    OpenWardrobe,
    OpenSettings,
    Quit,
}

impl PauseSelection {
    /// Moves keyboard focus one button upward (`W` / `ArrowUp`), wrapping from top to bottom.
    pub const fn step_up(self) -> Self {
        match self {
            Self::Unmatched | Self::Resume => Self::Quit,
            Self::OpenWorlds => Self::Resume,
            Self::OpenMultiplayer => Self::OpenWorlds,
            Self::OpenWardrobe => Self::OpenMultiplayer,
            Self::OpenSettings => Self::OpenWardrobe,
            Self::Quit => Self::OpenSettings,
        }
    }

    /// Moves keyboard focus one button downward (`S` / `ArrowDown`), wrapping from bottom to top.
    pub const fn step_down(self) -> Self {
        match self {
            Self::Unmatched | Self::Quit => Self::Resume,
            Self::Resume => Self::OpenWorlds,
            Self::OpenWorlds => Self::OpenMultiplayer,
            Self::OpenMultiplayer => Self::OpenWardrobe,
            Self::OpenWardrobe => Self::OpenSettings,
            Self::OpenSettings => Self::Quit,
        }
    }
}

/// Encapsulated Main Pause Menu vertical-stack layout, hit-testing, and compact Expanse glass tablet assembly.
pub struct PausePanel;

impl PausePanel {
    /// Primary constructor initializing the pause menu layout.
    pub const fn new() -> Self {
        Self
    }

    fn tablet_bounds(mx0: f32, my0: f32, mx1: f32, my1: f32) -> ScreenBounds {
        let half_h = TABLET_DISTANCE * (TABLET_FOV_DEG.to_radians() * 0.5).tan();
        let half_w = half_h * AspectCanvas::REFERENCE_ASPECT;
        ScreenBounds::new(mx0 / half_w, my0 / half_h, mx1 / half_w, my1 / half_h)
    }

    fn column_row(my0: f32, my1: f32) -> ScreenBounds {
        Self::tablet_bounds(-0.124, my0, 0.124, my1)
    }

    pub fn resume_button(&self) -> ScreenBounds {
        Self::column_row(0.060, 0.104)
    }

    pub fn worlds_button(&self) -> ScreenBounds {
        Self::column_row(0.010, 0.046)
    }

    pub fn multiplayer_button(&self) -> ScreenBounds {
        Self::column_row(-0.034, 0.002)
    }

    pub fn character_button(&self) -> ScreenBounds {
        Self::column_row(-0.078, -0.042)
    }

    pub fn settings_button(&self) -> ScreenBounds {
        Self::column_row(-0.122, -0.086)
    }

    pub fn quit_button(&self) -> ScreenBounds {
        Self::column_row(-0.172, -0.136)
    }

    pub fn select(&self, pointer: ScreenPoint) -> PauseSelection {
        if self.resume_button().contains(pointer) {
            PauseSelection::Resume
        } else if self.character_button().contains(pointer) {
            PauseSelection::OpenWardrobe
        } else if self.settings_button().contains(pointer) {
            PauseSelection::OpenSettings
        } else if self.multiplayer_button().contains(pointer) {
            PauseSelection::OpenMultiplayer
        } else if self.worlds_button().contains(pointer) {
            PauseSelection::OpenWorlds
        } else if self.quit_button().contains(pointer) {
            PauseSelection::Quit
        } else {
            PauseSelection::Unmatched
        }
    }

    pub const fn focused_tablet(
        &self,
        focus: PauseSelection,
        hosted: bool,
        presentation: TabletPresentation,
    ) -> MainMenuTablet {
        MainMenuTablet::focused(focus, hosted, presentation)
    }
}
