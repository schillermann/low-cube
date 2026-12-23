use crate::holo_slate::SlabContour;
use crate::menu::portal::PortalDirective;
use crate::menu::widget::AspectCanvas;
use crate::menu::worlds::{WorldDirectiveSink, WorldPanelDirective};
use crate::menu::ModalDirective;
use crate::surface::DisplayFrame;
use crate::world_vault::{WorldSlug, WorldSpec};
use super::pause_deck::Habitation;

/// Tell-Don't-Ask sink capturing a `WorldPanel` event as a `ModalDirective` (`1` field).
pub(super) struct PendingDirective {
    directive: ModalDirective,
}

impl PendingDirective {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(directive: ModalDirective) -> Self {
        Self { directive }
    }

    pub(super) const fn idle() -> Self {
        Self::new(ModalDirective::ContinueSession)
    }

    pub(super) fn into_directive(self) -> ModalDirective {
        self.directive
    }
}

impl WorldDirectiveSink for PendingDirective {
    fn create_and_enter(&mut self, draft: WorldSpec) -> WorldSpec {
        self.directive = ModalDirective::ActivateWorld(draft.clone());
        draft
    }

    fn enter_existing(&mut self, spec: WorldSpec) {
        self.directive = ModalDirective::ActivateWorld(spec);
    }

    fn discard_world(&mut self, slug: WorldSlug, active_evicted: bool) {
        if active_evicted {
            self.directive = ModalDirective::EvictWorld(slug);
        }
    }
}

/// Pure modal phase state machine free of startup-lobby flags (lobby guarding lives in `LobbyGateModal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModalPhase {
    Gameplay,
    EscapePause,
    WorldRoster,
    WorldCreation,
    CharacterWardrobe,
    SettingsHub,
    ControlSettings,
    MultiplayerHub,
    PortalJoin,
    FlightBlackBox,
}

impl ModalPhase {
    #[cfg(test)]
    pub(super) const fn initial_worlds(empty_roster: bool) -> Self {
        if empty_roster { Self::WorldCreation } else { Self::WorldRoster }
    }

    /// Indicates whether this menu phase lives directly on the 3D Nostromo glass tablet.
    pub(super) const fn tablet_hosted(self) -> bool {
        matches!(
            self,
            Self::EscapePause
                | Self::WorldRoster
                | Self::WorldCreation
                | Self::SettingsHub
                | Self::MultiplayerHub
                | Self::PortalJoin
                | Self::FlightBlackBox
        )
    }

    /// Navigation depth controlling left-swipe (deeper into submenu) vs right-swipe (returning to parent).
    pub(super) const fn menu_depth(self) -> u8 {
        match self {
            Self::WorldRoster | Self::SettingsHub | Self::MultiplayerHub => 1,
            Self::WorldCreation | Self::PortalJoin | Self::FlightBlackBox => 2,
            Self::Gameplay | Self::EscapePause | Self::CharacterWardrobe | Self::ControlSettings => 0,
        }
    }

    /// Target Nostromo tablet contour dimensions fitting the page's controls cleanly inside the glass bezel.
    pub(super) const fn tablet_contour(self, mp_expanded: bool) -> SlabContour {
        match self {
            Self::EscapePause | Self::SettingsHub => SlabContour::vertical_terminal(),
            Self::MultiplayerHub if mp_expanded => SlabContour::terminal(0.224, 0.222),
            Self::MultiplayerHub => SlabContour::terminal(0.172, 0.222),
            Self::FlightBlackBox => SlabContour::terminal(0.205, 0.222),
            Self::WorldRoster | Self::WorldCreation => SlabContour::terminal(0.332, 0.232),
            Self::PortalJoin => SlabContour::terminal(0.352, 0.226),
            Self::Gameplay | Self::CharacterWardrobe | Self::ControlSettings => SlabContour::vertical_terminal(),
        }
    }

    /// Telemetry tag and CRT section title stamped on the tablet's title ribbon for submenu pages.
    pub(super) const fn tablet_banner(self, hosted: bool, dialing: bool) -> (&'static str, &'static str) {
        match self {
            Self::SettingsHub => ("SYS.CONFIG", "SETTINGS"),
            Self::FlightBlackBox => ("TELEMETRY", "FLIGHT LOG"),
            Self::MultiplayerHub if hosted => ("COMMS.LINK // LIVE", "MULTIPLAYER"),
            Self::MultiplayerHub => ("COMMS.LINK", "MULTIPLAYER"),
            Self::PortalJoin if dialing => ("WORMHOLE // STEP 2/2", "SEND REPLY"),
            Self::PortalJoin if hosted => ("WORMHOLE // HOST", "PUNCH GUEST"),
            Self::PortalJoin => ("WORMHOLE // STEP 1/2", "JOIN CO-OP"),
            Self::WorldRoster => ("SECTOR.VAULT", "MY WORLDS"),
            Self::WorldCreation => ("TERRA.GEN", "CREATE WORLD"),
            _ => ("SYS.LINK", "LOW CUBE"),
        }
    }

    /// Selects the full-height studio canvas for wide studios and the logically capped dialog canvas for centered modals.
    pub(super) fn canvas_for(self, frame: DisplayFrame) -> AspectCanvas {
        match self {
            Self::CharacterWardrobe | Self::ControlSettings => frame.studio_canvas(),
            Self::Gameplay
            | Self::EscapePause
            | Self::WorldRoster
            | Self::WorldCreation
            | Self::SettingsHub
            | Self::MultiplayerHub
            | Self::PortalJoin
            | Self::FlightBlackBox => frame.dialog_canvas(),
        }
    }

    pub(super) fn apply_worlds(self, directive: WorldPanelDirective, outcome: ModalDirective) -> (Self, ModalDirective) {
        let next = match directive {
            WorldPanelDirective::Stay => self,
            WorldPanelDirective::OpenRoster => Self::WorldRoster,
            WorldPanelDirective::OpenCreation => Self::WorldCreation,
            WorldPanelDirective::ReturnToMainMenu => Self::EscapePause,
            WorldPanelDirective::CloseIntoWorld => Self::Gameplay,
        };
        (next, outcome)
    }

    pub(super) fn apply_portal(self, directive: PortalDirective, habitation: Habitation) -> (Self, ModalDirective) {
        match directive {
            PortalDirective::StayInPortal => (self, ModalDirective::ContinueSession),
            PortalDirective::OpenLivePortal => (self, ModalDirective::OpenPortal),
            PortalDirective::OpenJoinScreen => (Self::PortalJoin, ModalDirective::ContinueSession),
            PortalDirective::ReturnToMultiplayer => (habitation.portal_parent(), ModalDirective::ContinueSession),
            PortalDirective::ReturnToPauseMenu => (Self::EscapePause, ModalDirective::ContinueSession),
            PortalDirective::ResumeWaitingInWorld => (habitation.waiting_destination(), ModalDirective::ContinueSession),
            PortalDirective::CancelPunchDial => (habitation.portal_parent(), ModalDirective::CancelJoin),
            PortalDirective::ConnectToWorld(target) => (self, ModalDirective::JoinPortal(target)),
            PortalDirective::PunchGuest(peer) => (self, ModalDirective::PunchGuest(peer)),
        }
    }
}
