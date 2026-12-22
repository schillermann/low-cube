use glam::Vec3;
use sanctuary::JoinPreview;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use crate::menu::nostromo_button::{
    point_to_tablet, NostromoButton, NostromoStyle, AMBER, HAZARD_RED, PHOSPHOR,
};
use crate::menu::widget::{ScreenBounds, ScreenPoint};
use super::beacon::PortalStatus;
use super::draft::PortalDraft;
use super::invite::{PortalInvite, PortalNotice};
use super::layout::PortalBounds;
use super::waiting::WaitingBounds;

/// Native 3D 1979 Nostromo MU-TH-UR renderer for the Multiplayer Hub and Co-op Join/Wait pages (`4` fields).
#[derive(Clone, Copy)]
pub(super) struct PortalNostromo<'a> {
    invite: &'a PortalInvite,
    draft: &'a PortalDraft,
    status: &'a PortalStatus,
    pointer: ScreenPoint,
}

impl<'a> PortalNostromo<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        invite: &'a PortalInvite,
        draft: &'a PortalDraft,
        status: &'a PortalStatus,
        pointer: ScreenPoint,
    ) -> Self {
        Self { invite, draft, status, pointer }
    }

    pub(super) fn emit_hub(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let active = self.invite.active();
        let waiting = self.status.listening();
        let bounds = PortalBounds::new(active || waiting);

        let host_label = if active { "COPY INVITE TICKET" } else { "OPEN" };
        let host_style = if active { NostromoStyle::Hero } else { NostromoStyle::Command };
        let host_btn = NostromoButton::new("01", host_label, bounds.portal_button(), if active { AMBER } else { PHOSPHOR }, host_style);
        let host_btn = if active { host_btn.with_badge("LIVE") } else { host_btn };
        host_btn.emit(frame, bounds.portal_button().contains(self.pointer), active, target);

        let join_label = if waiting {
            "WAITING FOR HOST (OPEN)"
        } else if active {
            "TYPE GUEST CODE / JOIN"
        } else {
            "JOIN"
        };
        let join_accent = if waiting { AMBER } else { PHOSPHOR };
        NostromoButton::new("02", join_label, bounds.join_portal_button(), join_accent, NostromoStyle::Command)
            .emit(frame, bounds.join_portal_button().contains(self.pointer), waiting, target);

        let back_code = if active { "04" } else { "03" };
        if active {
            let (_, y_head) = point_to_tablet(0.0, -0.13);
            let (_, y_sub) = point_to_tablet(0.0, -0.22);
            DaylightInk::new(SlabInk::heading(AMBER)).center(&self.invite.banner_headline(), 0.0, y_head, frame, target);
            let (sub, sub_col) = match self.status.notice() {
                PortalNotice::AutoPunchSent | PortalNotice::NatPunchSent => ("GUEST REPLY ACCEPTED // NAT PUNCH SENT", PHOSPHOR),
                PortalNotice::InvalidTarget => ("CLIPBOARD HAS NO VALID GUEST REPLY CODE", HAZARD_RED),
                PortalNotice::ClipboardEmpty => ("CLIPBOARD EMPTY", AMBER),
                _ => ("SHARE 12-CHAR CODE WITH FRIEND", Vec3::new(0.62, 0.90, 0.72)),
            };
            DaylightInk::new(SlabInk::meta(sub_col)).center(sub, 0.0, y_sub, frame, target);
            let paste_active = matches!(self.status.notice(), PortalNotice::AutoPunchSent | PortalNotice::NatPunchSent);
            NostromoButton::new("03", "PASTE GUEST REPLY (CTRL+V)", bounds.hub_paste_button(), PHOSPHOR, NostromoStyle::Command)
                .emit(frame, bounds.hub_paste_button().contains(self.pointer), paste_active, target);
        } else {
            self.status.beacon().emit_nostromo_hub_summary(frame, target);
        }
        NostromoButton::new(back_code, "BACK", bounds.hub_back_button(), PHOSPHOR, NostromoStyle::Command)
            .emit(frame, bounds.hub_back_button().contains(self.pointer), false, target);
    }

    pub(super) fn emit_join(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if self.status.listening() {
            self.emit_waiting(frame, target);
            return;
        }
        let bounds = PortalBounds::compact();
        let (_, y_hint) = point_to_tablet(0.0, 0.27);
        DaylightInk::new(SlabInk::meta(Vec3::new(0.66, 0.88, 0.74)))
            .center("TYPE 12 CODE CHARS, TICKET, OR IP", 0.0, y_hint, frame, target);
        self.draft.emit_nostromo_box(ScreenBounds::new(-0.64, 0.06, 0.64, 0.20), frame, target);

        NostromoButton::new("01", "PASTE", bounds.paste_button(), PHOSPHOR, NostromoStyle::Command)
            .emit(frame, bounds.paste_button().contains(self.pointer), false, target);
        NostromoButton::new("02", "CLEAR", bounds.clear_button(), HAZARD_RED, NostromoStyle::Hazard)
            .emit(frame, bounds.clear_button().contains(self.pointer), false, target);

        let action_label = if self.draft.verify_punch_for(self.invite).is_some() {
            "PUNCH GUEST NAT (ENTER)"
        } else {
            "JOIN HOST"
        };
        NostromoButton::new("03", action_label, bounds.join_button(), PHOSPHOR, NostromoStyle::Hero)
            .emit(frame, bounds.join_button().contains(self.pointer), false, target);

        let (status_text, status_col) = self.status_line();
        let (_, y_status) = point_to_tablet(0.0, -0.41);
        DaylightInk::new(SlabInk::meta(status_col)).center(&status_text, 0.0, y_status, frame, target);

        NostromoButton::new("04", "BACK", bounds.back_button(), PHOSPHOR, NostromoStyle::Command)
            .emit(frame, bounds.back_button().contains(self.pointer), false, target);
    }

    fn emit_waiting(self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let bounds = WaitingBounds::new();
        let (headline, col) = match self.status.notice() {
            PortalNotice::ReplyCopied => ("1. AUTO-COPIED! PASTE IN CHAT TO HOST", PHOSPHOR),
            _ => ("1. SEND THIS 12-CHAR REPLY CODE TO HOST", AMBER),
        };
        let (_, y_head) = point_to_tablet(0.0, 0.29);
        DaylightInk::new(SlabInk::meta(col)).center(headline, 0.0, y_head, frame, target);
        self.status.beacon().emit_nostromo_waiting_hero(bounds.hero_code_box(), frame, target);

        let copied = matches!(self.status.notice(), PortalNotice::ReplyCopied);
        NostromoButton::new("01", "COPY REPLY CODE (CTRL+C)", bounds.copy_reply_button(), PHOSPHOR, NostromoStyle::Command)
            .emit(frame, bounds.copy_reply_button().contains(self.pointer), copied, target);
        NostromoButton::new("02", "PLAY WHILE WAITING (ESC)", bounds.play_waiting_button(), PHOSPHOR, NostromoStyle::Hero)
            .emit(frame, bounds.play_waiting_button().contains(self.pointer), true, target);
        NostromoButton::new("03", "CANCEL CONNECTION", bounds.cancel_dial_button(), HAZARD_RED, NostromoStyle::Hazard)
            .emit(frame, bounds.cancel_dial_button().contains(self.pointer), false, target);
    }

    fn status_line(&self) -> (String, Vec3) {
        match self.status.notice() {
            PortalNotice::NatPunchSent | PortalNotice::AutoPunchSent => ("NAT PUNCH SENT // GUEST LINKING...".to_string(), PHOSPHOR),
            PortalNotice::ClipboardEmpty => ("CLIPBOARD EMPTY".to_string(), AMBER),
            PortalNotice::InvalidTarget => ("INVALID 12-CHAR CODE, TICKET, OR IP".to_string(), HAZARD_RED),
            PortalNotice::ConnectionFailed => ("CONNECTION FAILED OR TIMED OUT".to_string(), HAZARD_RED),
            _ => {
                if self.draft.verify_punch_for(self.invite).is_some() {
                    return ("READY: PUNCH GUEST NAT // PRESS ENTER".to_string(), PHOSPHOR);
                }
                match self.draft.preview() {
                    JoinPreview::CodeReady(code) => (format!("READY: {} // PRESS ENTER", code.encode()), PHOSPHOR),
                    JoinPreview::CodeTypo => ("TYPO IN 12-CHAR CODE // CHECK LETTERS".to_string(), AMBER),
                    JoinPreview::TicketOrAddressReady => ("READY TO CONNECT // PRESS ENTER".to_string(), PHOSPHOR),
                    JoinPreview::Empty | JoinPreview::Malformed => {
                        let hint = if self.invite.active() {
                            "HOSTING: PASTE GUEST REPLY CODE OR SERVER"
                        } else {
                            "ENTER HOST'S 12-CHAR CODE OR PASTE"
                        };
                        (hint.to_string(), Vec3::new(0.66, 0.88, 0.74))
                    }
                }
            }
        }
    }
}
