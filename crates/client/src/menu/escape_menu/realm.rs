use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::menu::clipboard::TextClipboard;
use crate::menu::portal::{PortalInvite, PortalStudio, PunchBeacon};
use crate::menu::widget::ScreenPoint;
use crate::menu::worlds::{SavedWorldStudio, WorldPanel, WorldPanelDirective};
use crate::menu::ModalDirective;
use crate::world_vault::DiskWorldVault;
use super::phase::{ModalPhase, PendingDirective};

/// Encapsulated World Vault and Co-op Portal subpanels paired with `PersonalPanels` (`2` fields).
pub(super) struct RealmPanels {
    worlds: Box<dyn WorldPanel>,
    portal: PortalStudio,
}

impl RealmPanels {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(worlds: Box<dyn WorldPanel>, portal: PortalStudio) -> Self {
        Self { worlds, portal }
    }

    pub(super) fn live(vault: DiskWorldVault, invite: PortalInvite, clipboard: Box<dyn TextClipboard>) -> Self {
        Self::new(Box::new(SavedWorldStudio::live(vault)), PortalStudio::with_invite(invite, clipboard))
    }

    pub(super) fn empty_worlds(&self) -> bool { self.worlds.empty_roster() }
    pub(super) fn dialing_active(&self) -> bool { self.portal.awaiting_host_punch() }
    pub(super) fn hosted_active(&self) -> bool { self.portal.hosted_active() }
    pub(super) fn expanded_hub(&self) -> bool { self.portal.expanded_hub() }
    pub(super) fn beacon(&self) -> &PunchBeacon { self.portal.beacon() }
    pub(super) fn clear_active_world(&mut self) { self.worlds.clear_active_world(); }
    pub(super) fn cancel_join_dial(&mut self) { self.portal.clear_dial_state(); }
    pub(super) fn refresh_startup_copy(&mut self) { self.portal.refresh_startup_copy(); }
    pub(super) fn announce_portal(&mut self, invite: PortalInvite) { self.portal.announce_hosted(invite); }
    pub(super) fn announce_auto_punch(&mut self) { self.portal.announce_auto_punch(); }
    pub(super) fn announce_punch_code(&mut self, code: String) { self.portal.announce_punch_reply(code); }
    pub(super) fn report_join_failure(&mut self) { self.portal.report_connection_failure(); }
    pub(super) fn step(&mut self, dt: f32) { self.portal.step(dt); }

    pub(super) fn open_worlds(&mut self) -> ModalPhase {
        self.worlds.sync_roster();
        if self.worlds.empty_roster() {
            self.worlds.prepare_new_draft();
            ModalPhase::WorldCreation
        } else {
            ModalPhase::WorldRoster
        }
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

    pub(super) fn press_pointer(&mut self, phase: ModalPhase, pointer: ScreenPoint) -> (ModalPhase, ModalDirective) {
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
            ModalPhase::MultiplayerHub => phase.apply_portal(self.portal.press_hub_pointer(pointer)),
            ModalPhase::PortalJoin => phase.apply_portal(self.portal.press_pointer(pointer)),
            _ => (phase, ModalDirective::ContinueSession),
        }
    }

    pub(super) fn handle_key(&mut self, phase: ModalPhase, code: KeyCode, ctrl_held: bool) -> (ModalPhase, ModalDirective) {
        match phase {
            ModalPhase::WorldCreation => {
                let mut pending = PendingDirective::idle();
                let dir = self.worlds.handle_creation_key(code, ctrl_held, self.portal.clipboard(), &mut pending);
                self.resolve_worlds(phase, dir, pending.into_directive())
            }
            ModalPhase::PortalJoin => phase.apply_portal(self.portal.handle_key(code, ctrl_held)),
            ModalPhase::EscapePause | ModalPhase::MultiplayerHub if ctrl_held && code == KeyCode::KeyC => {
                self.portal.copy_hosted_ticket();
                (phase, ModalDirective::ContinueSession)
            }
            ModalPhase::EscapePause | ModalPhase::MultiplayerHub if ctrl_held && code == KeyCode::KeyV => {
                phase.apply_portal(self.portal.paste_guest_reply())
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
            ModalPhase::MultiplayerHub => self.portal.emit_hub_nostromo(pointer, frame, target),
            ModalPhase::PortalJoin => self.portal.emit_join_nostromo(pointer, frame, target),
            _ => {}
        }
    }
}
