use super::super::black_box_panel::BlackBoxPanel;
use super::super::clipboard::{MemoryClipboard, SystemClipboard, TextClipboard};
use super::super::portal::{PortalInvite, PortalStudio};
use super::super::widget::ScreenPoint;
use super::super::worlds::{WorldPanel, WorldStudio};
use super::panels::StudioPanels;
use super::phase::ModalPhase;
use super::EscapeMenu;

impl EscapeMenu {
    pub fn closed() -> Self {
        Self::with_clipboard(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")))
    }

    pub fn with_custom_portal(portal: PortalStudio) -> Self {
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        Self::new(
            ModalPhase::Gameplay,
            ScreenPoint::center(),
            StudioPanels::seeded(Box::new(WorldStudio::empty()), portal, bb),
        )
    }

    pub fn with_custom_black_box(black_box: BlackBoxPanel) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        Self::new(
            ModalPhase::Gameplay,
            ScreenPoint::center(),
            StudioPanels::seeded(Box::new(WorldStudio::empty()), portal, black_box),
        )
    }

    pub fn with_clipboard(invite: PortalInvite, clipboard: Box<dyn TextClipboard>) -> Self {
        let portal = PortalStudio::with_invite(invite, clipboard);
        let bb = BlackBoxPanel::with_clipboard(SystemClipboard::new().detached());
        Self::new(
            ModalPhase::Gameplay,
            ScreenPoint::center(),
            StudioPanels::seeded(Box::new(WorldStudio::empty()), portal, bb),
        )
    }

    pub fn title_screen(worlds: Box<dyn WorldPanel>) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        let mut panels = StudioPanels::seeded(worlds, portal, bb);
        panels.raised_title();
        Self::new(ModalPhase::EscapePause, ScreenPoint::center(), panels)
    }

    pub fn opened_on_worlds(worlds: Box<dyn WorldPanel>) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        let mut panels = StudioPanels::seeded(worlds, portal, bb);
        let phase = ModalPhase::initial_worlds(panels.empty_worlds());
        panels.raised_on(phase);
        Self::new(phase, ScreenPoint::center(), panels)
    }
}
