use crate::attire::TabletPresentation;
use super::pause_tablet::{MainMenuTablet, TABLET_DISTANCE, TABLET_FOV_DEG};
use super::widget::{AspectCanvas, ScreenBounds, ScreenPoint};

/// Selection resolved from a mouse click on the Main Pause Menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseSelection {
    Unmatched,
    Resume,
    OpenWorlds,
    OpenWardrobe,
    OpenSettings,
    OpenMultiplayer,
    Quit,
}

/// Encapsulated Main Pause Menu Split-Deck layout, hit-testing, and Expanse glass tablet assembly.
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

    pub fn resume_button(&self) -> ScreenBounds {
        Self::tablet_bounds(0.086, 0.056, 0.274, 0.116)
    }

    pub fn character_button(&self) -> ScreenBounds {
        Self::tablet_bounds(-0.286, -0.048, -0.100, 0.016)
    }

    pub fn settings_button(&self) -> ScreenBounds {
        Self::tablet_bounds(-0.084, -0.048, 0.102, 0.016)
    }

    pub fn multiplayer_button(&self) -> ScreenBounds {
        Self::tablet_bounds(-0.286, -0.128, -0.100, -0.064)
    }

    pub fn worlds_button(&self) -> ScreenBounds {
        Self::tablet_bounds(-0.084, -0.128, 0.102, -0.064)
    }

    pub fn quit_button(&self) -> ScreenBounds {
        Self::tablet_bounds(0.130, -0.126, 0.254, -0.076)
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

    pub const fn tablet(
        &self,
        pointer: ScreenPoint,
        hosted: bool,
        presentation: TabletPresentation,
    ) -> MainMenuTablet {
        MainMenuTablet::new(pointer, hosted, presentation)
    }
}
