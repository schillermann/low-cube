use world::MeshTarget;
use crate::attire::{LimbFrame, ReadingTabletFrame, TabletPresentation};
use super::nostromo_button::{NostromoButton, NostromoStyle, AMBER, COBALT, HAZARD_RED};
use super::pause_tablet::MainMenuTablet;
use super::widget::{ScreenBounds, ScreenPoint};

/// Selection resolved from pointer hover/click or keyboard navigation on the Main Menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseSelection {
    Unmatched,
    Resume,
    ContinueRecent,
    StartNewWorld,
    OpenWorlds,
    OpenMultiplayer,
    JoinCoop,
    OpenWardrobe,
    OpenSettings,
    Quit,
}

/// Polymorphic Main Menu command posture adapting rows, captions, and Escape behavior to session habitation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuPosture {
    FreshArrival,
    ReturningTitle(String),
    InhabitedPause,
}

impl MenuPosture {
    const FRESH_ROWS: [PauseSelection; 5] = [
        PauseSelection::StartNewWorld,
        PauseSelection::JoinCoop,
        PauseSelection::OpenWardrobe,
        PauseSelection::OpenSettings,
        PauseSelection::Quit,
    ];
    const RETURNING_ROWS: [PauseSelection; 6] = [
        PauseSelection::ContinueRecent,
        PauseSelection::OpenWorlds,
        PauseSelection::JoinCoop,
        PauseSelection::OpenWardrobe,
        PauseSelection::OpenSettings,
        PauseSelection::Quit,
    ];
    const INHABITED_ROWS: [PauseSelection; 6] = [
        PauseSelection::Resume,
        PauseSelection::OpenWorlds,
        PauseSelection::OpenMultiplayer,
        PauseSelection::OpenWardrobe,
        PauseSelection::OpenSettings,
        PauseSelection::Quit,
    ];

    pub const fn rows(&self) -> &'static [PauseSelection] {
        match self {
            Self::FreshArrival => &Self::FRESH_ROWS,
            Self::ReturningTitle(_) => &Self::RETURNING_ROWS,
            Self::InhabitedPause => &Self::INHABITED_ROWS,
        }
    }

    pub fn row_bounds(&self, row_idx: usize, panel: &PausePanel) -> ScreenBounds {
        let slot = match self {
            Self::FreshArrival if row_idx >= 4 => 5,
            _ => row_idx.min(5),
        };
        panel.slot_button(slot)
    }

    pub fn select(&self, panel: &PausePanel, pointer: ScreenPoint) -> PauseSelection {
        for (idx, &selection) in self.rows().iter().enumerate() {
            if self.row_bounds(idx, panel).contains(pointer) {
                return selection;
            }
        }
        PauseSelection::Unmatched
    }

    pub(crate) fn emit_buttons(
        &self,
        focus: PauseSelection,
        hosted: bool,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        const CODES: [&str; 6] = ["01", "02", "03", "04", "05", "06"];
        let layout = PausePanel::new();
        let mp_accent = if hosted { AMBER } else { COBALT };
        let recent = match self {
            Self::ReturningTitle(badge) => badge.as_str(),
            Self::FreshArrival | Self::InhabitedPause => "",
        };
        for (idx, &selection) in self.rows().iter().enumerate() {
            let bounds = self.row_bounds(idx, &layout);
            let (label, accent, style, badge, live) = match selection {
                PauseSelection::Resume => ("RESUME", COBALT, NostromoStyle::Hero, "", false),
                PauseSelection::ContinueRecent => ("CONTINUE", COBALT, NostromoStyle::Hero, recent, false),
                PauseSelection::StartNewWorld => ("NEW WORLD", COBALT, NostromoStyle::Hero, "", false),
                PauseSelection::OpenWorlds => ("WORLDS", COBALT, NostromoStyle::Command, "", false),
                PauseSelection::OpenMultiplayer => (
                    "MULTIPLAYER",
                    mp_accent,
                    NostromoStyle::Command,
                    if hosted { "LIVE" } else { "" },
                    hosted,
                ),
                PauseSelection::JoinCoop => ("JOIN CO-OP", COBALT, NostromoStyle::Command, "", false),
                PauseSelection::OpenWardrobe => ("CHARACTER", COBALT, NostromoStyle::Command, "", false),
                PauseSelection::OpenSettings => ("SETTINGS", AMBER, NostromoStyle::Command, "", false),
                PauseSelection::Quit => ("QUIT", HAZARD_RED, NostromoStyle::Hazard, "", false),
                PauseSelection::Unmatched => continue,
            };
            let btn = NostromoButton::new(CODES[idx], label, bounds, accent, style);
            let btn = if badge.is_empty() { btn } else { btn.with_badge(badge) };
            btn.emit(frame, focus == selection, live, target);
        }
    }
}

/// Encapsulated Main Menu vertical-stack layout, hit-testing, and compact Expanse glass tablet assembly.
pub struct PausePanel;

impl PausePanel {
    /// Primary constructor initializing the pause menu layout.
    pub const fn new() -> Self {
        Self
    }

    fn tablet_bounds(mx0: f32, my0: f32, mx1: f32, my1: f32) -> ScreenBounds {
        let (half_w, half_h) = ReadingTabletFrame::reference_half_extents();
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

    pub fn slot_button(&self, slot: usize) -> ScreenBounds {
        match slot {
            0 => self.resume_button(),
            1 => self.worlds_button(),
            2 => self.multiplayer_button(),
            3 => self.character_button(),
            4 => self.settings_button(),
            _ => self.quit_button(),
        }
    }

    #[cfg(test)]
    pub fn select(&self, pointer: ScreenPoint) -> PauseSelection {
        MenuPosture::InhabitedPause.select(self, pointer)
    }

    pub fn select_in(&self, posture: &MenuPosture, pointer: ScreenPoint) -> PauseSelection {
        posture.select(self, pointer)
    }

    pub const fn focused_tablet<'a>(
        &self,
        posture: &'a MenuPosture,
        focus: PauseSelection,
        hosted: bool,
        presentation: TabletPresentation,
    ) -> MainMenuTablet<'a> {
        MainMenuTablet::with_posture(posture, focus, hosted, presentation)
    }
}
