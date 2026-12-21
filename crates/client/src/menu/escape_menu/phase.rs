use crate::menu::portal::PortalDirective;
use crate::menu::worlds::{WorldDirectiveSink, WorldPanelDirective};
use crate::menu::ModalDirective;
use crate::world_vault::{WorldSlug, WorldSpec};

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
    pub(super) const fn initial_worlds(empty_roster: bool) -> Self {
        if empty_roster { Self::WorldCreation } else { Self::WorldRoster }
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

    pub(super) fn apply_portal(self, directive: PortalDirective) -> (Self, ModalDirective) {
        match directive {
            PortalDirective::StayInPortal => (self, ModalDirective::ContinueSession),
            PortalDirective::OpenLivePortal => (self, ModalDirective::OpenPortal),
            PortalDirective::OpenJoinScreen => (Self::PortalJoin, ModalDirective::ContinueSession),
            PortalDirective::ReturnToMultiplayer => (Self::MultiplayerHub, ModalDirective::ContinueSession),
            PortalDirective::ReturnToPauseMenu => (Self::EscapePause, ModalDirective::ContinueSession),
            PortalDirective::ResumeWaitingInWorld => (Self::Gameplay, ModalDirective::ContinueSession),
            PortalDirective::CancelPunchDial => (Self::MultiplayerHub, ModalDirective::CancelJoin),
            PortalDirective::ConnectToWorld(target) => (self, ModalDirective::JoinPortal(target)),
            PortalDirective::PunchGuest(peer) => (self, ModalDirective::PunchGuest(peer)),
        }
    }
}
