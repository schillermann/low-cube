use super::super::black_box_panel::BlackBoxPanel;
use super::super::clipboard::{MemoryClipboard, SystemClipboard, TextClipboard};
use super::super::portal::{PortalInvite, PortalStudio};
use super::super::settings::ControlStudio;
use super::super::studio::WardrobeStudio;
use super::super::widget::ScreenPoint;
use super::super::worlds::{WorldPanel, WorldStudio};
use super::hover_latch::HoverLatch;
use super::panels::StudioPanels;
use super::pause_deck::PauseDeck;
use super::personal::PersonalPanels;
use super::phase::ModalPhase;
use super::realm::RealmPanels;
use super::EscapeMenu;

/// Test-only deck assembly object replacing free fixture functions (`3` private fields).
struct SeededDeck {
    worlds: Box<dyn WorldPanel>,
    portal: PortalStudio,
    black_box: BlackBoxPanel,
}

impl SeededDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(worlds: Box<dyn WorldPanel>, portal: PortalStudio, black_box: BlackBoxPanel) -> Self {
        Self { worlds, portal, black_box }
    }

    fn into_panels(self) -> StudioPanels {
        StudioPanels::with_deck(
            RealmPanels::new(self.worlds, self.portal),
            PersonalPanels::new(
                Box::new(WardrobeStudio::seeded()),
                Box::new(ControlStudio::seeded()),
                self.black_box,
            ),
            PauseDeck::stowed(),
        )
    }
}

impl EscapeMenu {
    pub fn closed() -> Self {
        Self::with_clipboard(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")))
    }

    pub fn with_custom_portal(portal: PortalStudio) -> Self {
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        Self::new(
            ModalPhase::Gameplay,
            HoverLatch::anchored(ScreenPoint::center()),
            SeededDeck::new(Box::new(WorldStudio::empty()), portal, bb).into_panels(),
        )
    }

    pub fn with_custom_black_box(black_box: BlackBoxPanel) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        Self::new(
            ModalPhase::Gameplay,
            HoverLatch::anchored(ScreenPoint::center()),
            SeededDeck::new(Box::new(WorldStudio::empty()), portal, black_box).into_panels(),
        )
    }

    pub fn with_clipboard(invite: PortalInvite, clipboard: Box<dyn TextClipboard>) -> Self {
        let portal = PortalStudio::with_invite(invite, clipboard);
        let bb = BlackBoxPanel::with_clipboard(SystemClipboard::new().detached());
        Self::new(
            ModalPhase::Gameplay,
            HoverLatch::anchored(ScreenPoint::center()),
            SeededDeck::new(Box::new(WorldStudio::empty()), portal, bb).into_panels(),
        )
    }

    pub fn title_screen(worlds: Box<dyn WorldPanel>) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        let mut panels = SeededDeck::new(worlds, portal, bb).into_panels();
        panels.raised_title();
        Self::new(ModalPhase::EscapePause, HoverLatch::awaiting_initial(), panels)
    }

    pub fn opened_on_worlds(worlds: Box<dyn WorldPanel>) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        let mut panels = SeededDeck::new(worlds, portal, bb).into_panels();
        let phase = ModalPhase::initial_worlds(panels.empty_worlds());
        panels.raised_on(phase);
        Self::new(phase, HoverLatch::anchored(ScreenPoint::center()), panels)
    }
}
