mod auto_punch;
mod beacon;
mod draft;
mod hub_focus;
mod invite;
mod layout;
mod nostromo;
mod waiting;

use winit::keyboard::KeyCode;
#[cfg(test)]
use world::MeshTarget;
use super::clipboard::TextClipboard;
#[cfg(test)]
use super::view::{MenuView, TitledCard};
use super::widget::ScreenPoint;

pub use auto_punch::AutoPunchModal;
pub use beacon::{BeaconHud, PortalStatus, PunchBeacon, ReticleHud};
pub use draft::PortalDraft;
pub use hub_focus::{HubSelection, PortalFocus};
pub use invite::{PortalDirective, PortalInvite, PortalNotice};
#[cfg(test)]
pub use layout::{MultiplayerHubBody, PortalLayout};
pub use layout::PortalBounds;
use nostromo::PortalNostromo;
#[cfg(test)]
pub use waiting::PunchWaitBody;
pub use waiting::{WaitingBounds, WaitingChoice};

/// Encapsulated 12-char P2P portal banner, persistent NAT signal beacon, and server join studio.
pub struct PortalStudio {
    invite: PortalInvite,
    draft: PortalDraft,
    status: PortalStatus,
    clipboard: Box<dyn TextClipboard>,
}

impl PortalStudio {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        invite: PortalInvite,
        draft: PortalDraft,
        status: PortalStatus,
        clipboard: Box<dyn TextClipboard>,
    ) -> Self {
        Self { invite, draft, status, clipboard }
    }

    pub fn with_invite(invite: PortalInvite, clipboard: Box<dyn TextClipboard>) -> Self {
        let notice = invite.copy_at_startup(clipboard.as_ref());
        Self::new(invite, PortalDraft::empty(), PortalStatus::initial(notice), clipboard)
    }

    #[cfg(test)]
    pub fn with_clipboard(invite: PortalInvite, clipboard: Box<dyn TextClipboard>) -> Self {
        Self::new(invite, PortalDraft::empty(), PortalStatus::initial(PortalNotice::Idle), clipboard)
    }

    #[cfg(test)]
    pub const fn current_notice(&self) -> PortalNotice {
        self.status.notice()
    }

    #[cfg(test)]
    pub fn formatted_draft(&self) -> String {
        self.draft.formatted()
    }

    pub fn hosted_active(&self) -> bool { self.invite.active() }
    pub const fn beacon(&self) -> &PunchBeacon { self.status.beacon() }
    pub const fn awaiting_host_punch(&self) -> bool { self.status.listening() }
    pub fn step(&mut self, dt: f32) { self.status.advance(dt); }

    pub fn announce_hosted(&mut self, invite: PortalInvite) {
        self.status.silence_beacon();
        let notice = invite.copy_into(self.clipboard.as_ref());
        self.invite = invite;
        self.status.record_notice(notice);
    }

    pub fn announce_auto_punch(&mut self) {
        self.status.record_notice(PortalNotice::AutoPunchSent);
    }

    pub fn announce_punch_reply(&mut self, punch_code: String) {
        self.status.open_beacon(punch_code, self.clipboard.as_ref());
    }

    pub fn clipboard(&self) -> &dyn TextClipboard {
        self.clipboard.as_ref()
    }

    pub fn clear_dial_state(&mut self) {
        self.status.silence_beacon();
    }

    pub fn copy_hosted_ticket(&mut self) {
        if self.status.copy_beacon(self.clipboard.as_ref()) {
            return;
        }
        if self.invite.active() {
            let notice = self.invite.copy_into(self.clipboard.as_ref());
            self.status.record_notice(notice);
        }
    }

    pub fn refresh_startup_copy(&mut self) {
        if matches!(self.status.notice(), PortalNotice::StartupTicketCopied) {
            self.copy_hosted_ticket();
        }
    }

    pub fn report_connection_failure(&mut self) {
        self.status.silence_beacon();
        self.status.record_notice(PortalNotice::ConnectionFailed);
    }

    fn read_trimmed_clipboard(&self) -> String {
        let clean: String = self
            .clipboard
            .read_text()
            .chars()
            .filter(|ch| ch.is_ascii_graphic() || *ch == ' ')
            .take(220)
            .collect();
        clean.trim().to_string()
    }

    pub fn paste_guest_reply(&mut self) -> PortalDirective {
        let trimmed = self.read_trimmed_clipboard();
        if trimmed.is_empty() {
            self.status.record_notice(PortalNotice::ClipboardEmpty);
            return PortalDirective::StayInPortal;
        }
        if let Some(peer) = self.invite.verify_guest_punch(&trimmed) {
            self.draft.clear();
            self.status.record_notice(PortalNotice::NatPunchSent);
            PortalDirective::PunchGuest(peer)
        } else {
            self.status.record_notice(PortalNotice::InvalidTarget);
            PortalDirective::StayInPortal
        }
    }

    pub fn paste_from_clipboard(&mut self) -> PortalDirective {
        let trimmed = self.read_trimmed_clipboard();
        if trimmed.is_empty() {
            self.status.record_notice(PortalNotice::ClipboardEmpty);
            return PortalDirective::StayInPortal;
        }
        if let Some(peer) = self.invite.verify_guest_punch(&trimmed) {
            self.draft.clear();
            self.status.record_notice(PortalNotice::NatPunchSent);
            return PortalDirective::PunchGuest(peer);
        }
        self.draft.replace(trimmed);
        self.status.record_notice(PortalNotice::Idle);
        PortalDirective::StayInPortal
    }

    pub fn append_text(&mut self, typed: &str) {
        if !self.status.listening() && self.draft.append(typed) {
            self.status.record_notice(PortalNotice::Idle);
        }
    }

    fn submit_draft(&mut self) -> PortalDirective {
        if let Some(peer) = self.draft.verify_punch_for(&self.invite) {
            self.draft.clear();
            self.status.record_notice(PortalNotice::NatPunchSent);
            return PortalDirective::PunchGuest(peer);
        }
        if let Some(target) = self.draft.parse_target() {
            self.status.silence_beacon();
            self.status.record_notice(PortalNotice::Idle);
            PortalDirective::ConnectToWorld(target, self.draft.faction())
        } else {
            self.status.record_notice(PortalNotice::InvalidTarget);
            PortalDirective::StayInPortal
        }
    }

    pub fn handle_key(&mut self, code: KeyCode, ctrl_held: bool) -> PortalDirective {
        if self.status.listening() {
            if ctrl_held && code == KeyCode::KeyC {
                let _ = self.status.copy_beacon(self.clipboard.as_ref());
                return PortalDirective::StayInPortal;
            }
            if matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) {
                return PortalDirective::ResumeWaitingInWorld;
            }
            return PortalDirective::StayInPortal;
        }
        if ctrl_held && code == KeyCode::KeyV {
            return self.paste_from_clipboard();
        }
        if ctrl_held && code == KeyCode::KeyC {
            self.copy_hosted_ticket();
            return PortalDirective::StayInPortal;
        }
        match code {
            KeyCode::Backspace => {
                self.draft.backspace();
                self.status.record_notice(PortalNotice::Idle);
                PortalDirective::StayInPortal
            }
            KeyCode::ArrowUp => { self.draft.step_faction(false); PortalDirective::StayInPortal }
            KeyCode::ArrowDown => { self.draft.step_faction(true); PortalDirective::StayInPortal }
            KeyCode::Enter | KeyCode::NumpadEnter => self.submit_draft(),
            _ => PortalDirective::StayInPortal,
        }
    }

    pub fn activate_hub(&mut self, selection: HubSelection) -> PortalDirective {
        match selection {
            HubSelection::HostOrCopy if self.hosted_active() => {
                self.copy_hosted_ticket();
                PortalDirective::StayInPortal
            }
            HubSelection::HostOrCopy => PortalDirective::OpenLivePortal,
            HubSelection::Join => PortalDirective::OpenJoinScreen,
            HubSelection::PasteReply if self.hosted_active() => self.paste_guest_reply(),
            HubSelection::Back => PortalDirective::ReturnToPauseMenu,
            HubSelection::PasteReply | HubSelection::Unmatched => PortalDirective::StayInPortal,
        }
    }

    pub fn press_hub_pointer(&mut self, pointer: ScreenPoint) -> PortalDirective {
        let sel = HubSelection::from_pointer(pointer, self.hosted_active(), self.awaiting_host_punch());
        self.activate_hub(sel)
    }

    pub fn activate_waiting(&mut self, choice: WaitingChoice) -> PortalDirective {
        match choice {
            WaitingChoice::CopyReply => {
                let _ = self.status.copy_beacon(self.clipboard.as_ref());
            }
            WaitingChoice::CancelConnection => self.status.silence_beacon(),
            WaitingChoice::PlayWhileWaiting => {}
        }
        choice.into_directive()
    }

    pub fn press_pointer(&mut self, pointer: ScreenPoint) -> PortalDirective {
        if self.status.listening() {
            return WaitingBounds::new()
                .select(pointer)
                .map_or(PortalDirective::StayInPortal, |choice| self.activate_waiting(choice));
        }
        let bounds = PortalBounds::compact();
        if self.draft.select_faction_at(pointer) {
            PortalDirective::StayInPortal
        } else if bounds.paste_button().contains(pointer) {
            self.paste_from_clipboard()
        } else if bounds.clear_button().contains(pointer) {
            self.draft.clear();
            self.status.record_notice(PortalNotice::Idle);
            PortalDirective::StayInPortal
        } else if bounds.join_button().contains(pointer) {
            self.submit_draft()
        } else if bounds.back_button().contains(pointer) {
            PortalDirective::ReturnToMultiplayer
        } else {
            PortalDirective::StayInPortal
        }
    }

    pub fn invite_headline(&self) -> String {
        self.invite.banner_headline()
    }

    fn nostromo(&self, pointer: ScreenPoint) -> PortalNostromo<'_> {
        PortalNostromo::new(&self.invite, &self.draft, &self.status, pointer)
    }

    #[cfg(test)]
    pub fn hub_view(&self, pointer: ScreenPoint) -> TitledCard<'static, MultiplayerHubBody<'_>> {
        PortalLayout::new(&self.invite, &self.draft, &self.status, pointer).hub_view()
    }

    #[cfg(test)]
    pub fn emit_join_screen(&self, pointer: ScreenPoint, target: &mut dyn MeshTarget) {
        if self.status.listening() {
            PunchWaitBody::new(&self.status, pointer).emit(target);
        } else {
            PortalLayout::new(&self.invite, &self.draft, &self.status, pointer).emit(target);
        }
    }
}
