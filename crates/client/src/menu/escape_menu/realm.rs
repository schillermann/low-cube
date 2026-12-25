use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::menu::clipboard::TextClipboard;
use crate::menu::pause_panel::MenuPosture;
use crate::menu::portal::{PortalFocus, PortalInvite, PortalStudio, PunchBeacon};
use crate::menu::terminal_dossier::MissionBrief;
use crate::menu::widget::ScreenPoint;
use crate::menu::worlds::{SavedWorldStudio, WorldPanel, WorldPanelDirective};
use crate::menu::ModalDirective;
use crate::world_vault::{DiskWorldVault, WorldSlug};
use super::pause_deck::Habitation;
use super::phase::{ModalPhase, PendingDirective};

/// Encapsulated World Vault, Co-op Portal subpanels, and portal keyboard focus paired with `PersonalPanels` (`3` fields).
pub(super) struct RealmPanels {
    worlds: Box<dyn WorldPanel>,
    portal: PortalStudio,
    portal_focus: PortalFocus,
}

impl RealmPanels {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn from_parts(worlds: Box<dyn WorldPanel>, portal: PortalStudio, portal_focus: PortalFocus) -> Self {
        Self { worlds, portal, portal_focus }
    }

    pub(super) fn new(worlds: Box<dyn WorldPanel>, portal: PortalStudio) -> Self {
        Self::from_parts(worlds, portal, PortalFocus::initial())
    }

    pub(super) fn live(vault: DiskWorldVault, invite: PortalInvite, clipboard: Box<dyn TextClipboard>) -> Self {
        Self::new(Box::new(SavedWorldStudio::live(vault)), PortalStudio::with_invite(invite, clipboard))
    }

    pub(super) fn empty_worlds(&self) -> bool { self.worlds.empty_roster() }
    pub(super) fn title_posture(&self) -> MenuPosture { self.worlds.title_posture() }
    pub(super) fn dialing_active(&self) -> bool { self.portal.awaiting_host_punch() }
    pub(super) fn hosted_active(&self) -> bool { self.portal.hosted_active() }
    pub(super) fn mission_brief(&self) -> MissionBrief {
        let comms = if self.portal.hosted_active() {
            self.portal.invite_headline()
        } else if self.portal.awaiting_host_punch() {
            "DIALING CO-OP HOST".to_string()
        } else {
            "SOLITARY LINK".to_string()
        };
        self.worlds.mission_brief().with_comms(comms)
    }
    pub(super) fn beacon(&self) -> &PunchBeacon { self.portal.beacon() }
    pub(super) fn mark_active_world(&mut self, slug: WorldSlug) { self.worlds.mark_active_world(slug); }
    pub(super) fn clear_active_world(&mut self) { self.worlds.clear_active_world(); }
    pub(super) fn disarm_world_delete(&mut self) -> bool { self.worlds.disarm_delete() }
    pub(super) fn cancel_join_dial(&mut self) { self.portal.clear_dial_state(); }
    pub(super) fn refresh_startup_copy(&mut self) { self.portal.refresh_startup_copy(); }
    pub(super) fn announce_portal(&mut self, invite: PortalInvite) { self.portal.announce_hosted(invite); }
    pub(super) fn announce_auto_punch(&mut self) { self.portal.announce_auto_punch(); }
    pub(super) fn announce_punch_code(&mut self, code: String) {
        self.portal.announce_punch_reply(code);
        self.portal_focus.enter_waiting();
    }
    pub(super) fn report_join_failure(&mut self) { self.portal.report_connection_failure(); }
    pub(super) fn step(&mut self, dt: f32) { self.portal.step(dt); }

    pub(super) fn transition_phase(&mut self, from: ModalPhase, to: ModalPhase) {
        if matches!(from, ModalPhase::WorldRoster) && !matches!(to, ModalPhase::WorldRoster) {
            let _ = self.worlds.disarm_delete();
        }
        match to {
            ModalPhase::MultiplayerHub => self.portal_focus.enter_hub(),
            ModalPhase::PortalJoin if self.portal.awaiting_host_punch() => {
                self.portal_focus.enter_waiting();
            }
            _ => {}
        }
    }

    pub(super) fn move_pointer(&mut self, phase: ModalPhase, pointer: ScreenPoint) {
        match phase {
            ModalPhase::MultiplayerHub => {
                self.portal_focus
                    .track_hub_pointer(pointer, self.portal.hosted_active(), self.portal.awaiting_host_punch());
            }
            ModalPhase::PortalJoin if self.portal.awaiting_host_punch() => {
                self.portal_focus.track_waiting_pointer(pointer);
            }
            _ => {}
        }
    }

    pub(super) fn open_worlds(&mut self) -> ModalPhase {
        self.worlds.sync_roster();
        if self.worlds.empty_roster() {
            self.worlds.prepare_new_draft();
            ModalPhase::WorldCreation
        } else {
            ModalPhase::WorldRoster
        }
    }

    pub(super) fn open_creation(&mut self) -> ModalPhase {
        self.worlds.prepare_new_draft();
        ModalPhase::WorldCreation
    }

    pub(super) fn continue_recent(&mut self) -> (ModalPhase, ModalDirective) {
        let mut pending = PendingDirective::idle();
        let dir = self.worlds.enter_recent(&mut pending);
        self.resolve_worlds(ModalPhase::EscapePause, dir, pending.into_directive())
    }

    fn resolve_worlds(
        &mut self,
        phase: ModalPhase,
        dir: WorldPanelDirective,
        outcome: ModalDirective,
    ) -> (ModalPhase, ModalDirective) {
        if !matches!(outcome, ModalDirective::ContinueSession) {
            self.portal.announce_hosted(PortalInvite::empty());
        }
        phase.apply_worlds(dir, outcome)
    }

    pub(super) fn press_pointer(
        &mut self,
        phase: ModalPhase,
        pointer: ScreenPoint,
        habitation: Habitation,
    ) -> (ModalPhase, ModalDirective) {
        match phase {
            ModalPhase::WorldRoster | ModalPhase::WorldCreation => {
                let mut pending = PendingDirective::idle();
                let dir = if matches!(phase, ModalPhase::WorldRoster) {
                    self.worlds.press_roster(pointer, &mut pending)
                } else {
                    self.worlds.press_creation(pointer, &mut pending)
                };
                self.resolve_worlds(phase, dir, pending.into_directive())
            }
            ModalPhase::MultiplayerHub => phase.apply_portal(self.portal.press_hub_pointer(pointer), habitation),
            ModalPhase::PortalJoin => phase.apply_portal(self.portal.press_pointer(pointer), habitation),
            _ => (phase, ModalDirective::ContinueSession),
        }
    }

    pub(super) fn handle_key(
        &mut self,
        phase: ModalPhase,
        code: KeyCode,
        ctrl_held: bool,
        habitation: Habitation,
    ) -> (ModalPhase, ModalDirective) {
        match phase {
            ModalPhase::WorldRoster => {
                let mut pending = PendingDirective::idle();
                let dir = self.worlds.handle_roster_key(code, ctrl_held, &mut pending);
                self.resolve_worlds(phase, dir, pending.into_directive())
            }
            ModalPhase::WorldCreation => {
                let mut pending = PendingDirective::idle();
                let dir = self.worlds.handle_creation_key(code, ctrl_held, self.portal.clipboard(), &mut pending);
                self.resolve_worlds(phase, dir, pending.into_directive())
            }
            ModalPhase::PortalJoin if self.portal.awaiting_host_punch() && !ctrl_held => {
                if let Some(choice) = self.portal_focus.step_waiting_key(code) {
                    phase.apply_portal(self.portal.activate_waiting(choice), habitation)
                } else {
                    (phase, ModalDirective::ContinueSession)
                }
            }
            ModalPhase::PortalJoin => phase.apply_portal(self.portal.handle_key(code, ctrl_held), habitation),
            ModalPhase::EscapePause | ModalPhase::MultiplayerHub if ctrl_held && code == KeyCode::KeyC => {
                self.portal.copy_hosted_ticket();
                (phase, ModalDirective::ContinueSession)
            }
            ModalPhase::EscapePause | ModalPhase::MultiplayerHub if ctrl_held && code == KeyCode::KeyV => {
                phase.apply_portal(self.portal.paste_guest_reply(), habitation)
            }
            ModalPhase::MultiplayerHub if !ctrl_held => {
                if let Some(selection) = self.portal_focus.step_hub_key(code, self.portal.hosted_active()) {
                    phase.apply_portal(self.portal.activate_hub(selection), habitation)
                } else {
                    (phase, ModalDirective::ContinueSession)
                }
            }
            _ => (phase, ModalDirective::ContinueSession),
        }
    }

    pub(super) fn append_text(&mut self, phase: ModalPhase, text: &str) {
        match phase {
            ModalPhase::PortalJoin => self.portal.append_text(text),
            ModalPhase::WorldCreation => self.worlds.append_creation_text(text),
            _ => {}
        }
    }

    pub(super) fn emit_tablet_page(&self, phase: ModalPhase, pointer: ScreenPoint, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        match phase {
            ModalPhase::WorldRoster => self.worlds.emit_roster(pointer, frame, target),
            ModalPhase::WorldCreation => self.worlds.emit_creation(pointer, frame, target),
            ModalPhase::MultiplayerHub => self.portal.emit_hub_nostromo(self.portal_focus, pointer, frame, target),
            ModalPhase::PortalJoin => self.portal.emit_join_nostromo(self.portal_focus, pointer, frame, target),
            _ => {}
        }
    }
}
