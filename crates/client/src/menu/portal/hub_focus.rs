use winit::keyboard::KeyCode;
use crate::menu::command_deck::{CommandDeck, DeckStep};
use crate::menu::widget::ScreenPoint;
use super::layout::PortalBounds;
use super::waiting::{WaitingBounds, WaitingChoice};

/// Selection resolved from pointer hover/click or keyboard navigation on the Multiplayer Hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HubSelection {
    Unmatched,
    HostOrCopy,
    Join,
    PasteReply,
    Back,
}

impl HubSelection {
    const COMPACT_ROWS: [Self; 3] = [Self::HostOrCopy, Self::Join, Self::Back];
    const HOSTED_ROWS: [Self; 4] = [Self::HostOrCopy, Self::Join, Self::PasteReply, Self::Back];

    const fn rows(hosted: bool) -> &'static [Self] {
        if hosted { &Self::HOSTED_ROWS } else { &Self::COMPACT_ROWS }
    }

    /// Resolves the Multiplayer Hub row underneath `pointer`.
    pub fn from_pointer(pointer: ScreenPoint, hosted: bool, waiting: bool) -> Self {
        let bounds = PortalBounds::new(hosted || waiting);
        if bounds.portal_button().contains(pointer) {
            Self::HostOrCopy
        } else if bounds.join_portal_button().contains(pointer) {
            Self::Join
        } else if hosted && bounds.hub_paste_button().contains(pointer) {
            Self::PasteReply
        } else if bounds.hub_back_button().contains(pointer) {
            Self::Back
        } else {
            Self::Unmatched
        }
    }
}

/// Encapsulated keyboard and pointer focus across Multiplayer Hub and NAT Waiting pages (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortalFocus {
    hub: CommandDeck,
    waiting: CommandDeck,
}

impl PortalFocus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(hub: CommandDeck, waiting: CommandDeck) -> Self {
        Self { hub, waiting }
    }

    pub const fn initial() -> Self {
        Self::new(CommandDeck::first(), CommandDeck::at_row(1))
    }

    pub fn hub(self, hosted: bool) -> HubSelection {
        self.hub.focused_in(HubSelection::rows(hosted))
    }

    pub fn waiting(self) -> WaitingChoice {
        self.waiting.focused_in(&WaitingChoice::ROWS)
    }

    pub fn enter_hub(&mut self) {
        self.hub = CommandDeck::first();
    }

    pub fn enter_waiting(&mut self) {
        self.waiting = CommandDeck::at_row(1);
    }

    pub fn track_hub_pointer(&mut self, pointer: ScreenPoint, hosted: bool, waiting: bool) {
        let matched = HubSelection::from_pointer(pointer, hosted, waiting);
        self.hub = self.hub.hovered_on(matched, HubSelection::rows(hosted));
    }

    pub fn track_waiting_pointer(&mut self, pointer: ScreenPoint) {
        self.waiting = self.waiting.hovered_option(WaitingBounds::new().select(pointer), &WaitingChoice::ROWS);
    }

    pub fn step_hub_key(&mut self, code: KeyCode, hosted: bool) -> Option<HubSelection> {
        match self.hub.step_key(code, HubSelection::rows(hosted)) {
            DeckStep::Ignored => None,
            DeckStep::Moved(next) => {
                self.hub = next;
                None
            }
            DeckStep::Activated(next, selection) => {
                self.hub = next;
                Some(selection)
            }
        }
    }

    pub fn step_waiting_key(&mut self, code: KeyCode) -> Option<WaitingChoice> {
        match self.waiting.step_key(code, &WaitingChoice::ROWS) {
            DeckStep::Ignored => None,
            DeckStep::Moved(next) => {
                self.waiting = next;
                None
            }
            DeckStep::Activated(next, selection) => {
                self.waiting = next;
                Some(selection)
            }
        }
    }
}
