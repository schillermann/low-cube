use glam::Vec3;
use sanctuary::JoinPreview;
use world::{FactionOrigin, MeshTarget};
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, GlassSlab, SlabInk, TabletInk};
use crate::menu::nostromo_button::{
    point_to_tablet, NostromoButton, NostromoStyle, AMBER, COBALT, HAZARD_RED, ICE_BLUE, MUTED_BLUE,
};
use crate::menu::terminal_dossier::{DossierBriefSlab, DossierCodeSlab, DossierFrameSlab, DossierRow, DossierRowsSlab};
use crate::menu::widget::{ScreenBounds, ScreenPoint};
use super::beacon::PortalStatus;
use super::draft::PortalDraft;
use super::hub_focus::{HubSelection, PortalFocus};
use super::invite::{PortalInvite, PortalNotice};
use super::layout::PortalBounds;
use super::waiting::{WaitingBounds, WaitingChoice};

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

    pub(super) fn emit_hub(self, focus: PortalFocus, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let active = self.invite.active();
        let waiting = self.status.listening();
        let bounds = PortalBounds::new(active || waiting);
        let hub_focus = focus.hub(active);

        let host_label = if active { "COPY INVITE TICKET" } else { "OPEN" };
        let host_style = if active { NostromoStyle::Hero } else { NostromoStyle::Command };
        let host_btn = NostromoButton::new("01", host_label, bounds.portal_button(), if active { AMBER } else { COBALT }, host_style);
        let host_btn = if active { host_btn.with_badge("LIVE") } else { host_btn };
        host_btn.emit(frame, hub_focus == HubSelection::HostOrCopy, active, target);

        let join_label = if waiting {
            "WAITING FOR HOST (OPEN)"
        } else if active {
            "TYPE GUEST CODE / JOIN"
        } else {
            "JOIN"
        };
        let join_accent = if waiting { AMBER } else { COBALT };
        NostromoButton::new("02", join_label, bounds.join_portal_button(), join_accent, NostromoStyle::Command)
            .emit(frame, hub_focus == HubSelection::Join, waiting, target);

        let back_code = if active { "04" } else { "03" };
        if active {
            let paste_active = matches!(self.status.notice(), PortalNotice::AutoPunchSent | PortalNotice::NatPunchSent);
            NostromoButton::new("03", "PASTE GUEST REPLY (CTRL+V)", bounds.hub_paste_button(), COBALT, NostromoStyle::Command)
                .emit(frame, hub_focus == HubSelection::PasteReply, paste_active, target);
        }
        NostromoButton::new(back_code, "BACK", bounds.hub_back_button(), COBALT, NostromoStyle::Command)
            .emit(frame, hub_focus == HubSelection::Back, false, target);

        let accent = if active || waiting { AMBER } else { COBALT };
        let shell = DossierFrameSlab::new(accent, "COMMS.LINK", "WORMHOLE");
        if active {
            let (sub, sub_col) = match self.status.notice() {
                PortalNotice::AutoPunchSent | PortalNotice::NatPunchSent => ("GUEST REPLY ACCEPTED // PUNCH SENT", COBALT),
                PortalNotice::InvalidTarget => ("CLIPBOARD HAS NO VALID REPLY CODE", HAZARD_RED),
                PortalNotice::ClipboardEmpty => ("CLIPBOARD IS CURRENTLY EMPTY", AMBER),
                _ => ("SHARE 12-CHAR CODE WITH FRIEND", ICE_BLUE),
            };
            let headline = self.invite.banner_headline();
            let rows = [
                DossierRow::new("LINK", "PORTAL LIVE", AMBER),
                DossierRow::new("KEYS", "CTRL+C COPY // CTRL+V", COBALT),
            ];
            let tabled = DossierRowsSlab::new(&shell, accent, &rows);
            let coded = DossierCodeSlab::new(&tabled, (-0.072, -0.022), &headline, (AMBER, ICE_BLUE));
            DossierBriefSlab::new(
                &coded,
                "HOST CHANNEL // ACTIVE",
                (sub, "PASTE GUEST REPLY TO PUNCH NAT"),
                sub_col,
            )
            .emit(frame, target);
        } else if waiting {
            self.status.beacon().emit_nostromo_hub_dossier(&shell, frame, target);
        } else {
            let rows = [
                DossierRow::new("LINK", "STANDBY // OFFLINE", MUTED_BLUE),
                DossierRow::new("HOSTING", "01 OPENS NAT PORTAL", ICE_BLUE),
                DossierRow::new("JOINING", "02 ENTERS 12-CHAR CODE", ICE_BLUE),
                DossierRow::new("RELAY", "PEER-TO-PEER UDP PUNCH", COBALT),
            ];
            let (head, a, b, col) = match hub_focus {
                HubSelection::HostOrCopy => ("01 // OPEN PORTAL", "PUBLISH LIVE 12-CHAR CO-OP CODE", "COPIES INVITE TO CLIPBOARD", COBALT),
                HubSelection::Join => ("02 // JOIN CO-OP", "CONNECT VIA 12-CHAR CODE OR IP", "AUTOMATIC NAT HOLE-PUNCH", COBALT),
                _ => ("03 // RETURN", "BACK TO MAIN COMMAND DECK", "[ESC] ALSO RETURNS", MUTED_BLUE),
            };
            let tabled = DossierRowsSlab::new(&shell, accent, &rows);
            DossierBriefSlab::new(&tabled, head, (a, b), col).emit(frame, target);
        }
    }

    pub(super) fn emit_join(self, focus: PortalFocus, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if self.status.listening() {
            self.emit_waiting(focus.waiting(), frame, target);
            return;
        }
        let bounds = PortalBounds::compact();
        let selected = self.draft.faction();
        let (_, y_fac) = point_to_tablet(0.0, 0.45);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE))
            .center("FIRST-JOIN FACTION (LOCKED BY SERVER)", 0.0, y_fac, frame, target);
        for (slot, faction) in FactionOrigin::all().into_iter().enumerate() {
            let btn = bounds.faction_button(slot);
            let active = faction == selected;
            let style = if active { NostromoStyle::Hero } else { NostromoStyle::Command };
            let accent = if active { AMBER } else { COBALT };
            NostromoButton::new("", faction.tag(), btn, accent, style)
                .emit(frame, btn.contains(self.pointer), active, target);
        }
        let (_, y_spawn) = point_to_tablet(0.0, 0.26);
        let spawn_caption = format!("{} // {}", selected.title(), selected.spawn_caption());
        DaylightInk::new(SlabInk::meta(AMBER)).center(&spawn_caption, 0.0, y_spawn, frame, target);

        let (_, y_hint) = point_to_tablet(0.0, 0.21);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE))
            .center("TYPE 12 CODE CHARS, TICKET, OR IP", 0.0, y_hint, frame, target);
        self.draft.emit_nostromo_box(ScreenBounds::new(-0.60, 0.04, 0.60, 0.17), frame, target);

        NostromoButton::new("", "PASTE", bounds.paste_button(), COBALT, NostromoStyle::Command)
            .emit(frame, bounds.paste_button().contains(self.pointer), false, target);
        NostromoButton::new("", "CLEAR", bounds.clear_button(), HAZARD_RED, NostromoStyle::Hazard)
            .emit(frame, bounds.clear_button().contains(self.pointer), false, target);

        let action_label = if self.draft.verify_punch_for(self.invite).is_some() {
            "PUNCH GUEST NAT (ENTER)"
        } else {
            "JOIN HOST"
        };
        NostromoButton::new("", action_label, bounds.join_button(), COBALT, NostromoStyle::Hero)
            .emit(frame, bounds.join_button().contains(self.pointer), false, target);

        let (status_text, status_col) = self.status_line();
        let (_, y_status) = point_to_tablet(0.0, -0.41);
        DaylightInk::new(SlabInk::meta(status_col)).center(&status_text, 0.0, y_status, frame, target);

        NostromoButton::new("", "BACK", bounds.back_button(), COBALT, NostromoStyle::Command)
            .emit(frame, bounds.back_button().contains(self.pointer), false, target);
    }

    fn emit_waiting(self, focus: WaitingChoice, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let bounds = WaitingBounds::new();
        let (headline, col) = match self.status.notice() {
            PortalNotice::ReplyCopied => ("1. AUTO-COPIED! PASTE IN CHAT TO HOST", COBALT),
            _ => ("1. SEND THIS 12-CHAR REPLY CODE TO HOST", AMBER),
        };
        let (_, y_head) = point_to_tablet(0.0, 0.29);
        DaylightInk::new(SlabInk::meta(col)).center(headline, 0.0, y_head, frame, target);
        self.status.beacon().emit_nostromo_waiting_hero(bounds.hero_code_box(), frame, target);

        let copied = matches!(self.status.notice(), PortalNotice::ReplyCopied);
        NostromoButton::new("01", "COPY REPLY CODE (CTRL+C)", bounds.copy_reply_button(), COBALT, NostromoStyle::Command)
            .emit(frame, focus == WaitingChoice::CopyReply, copied, target);
        NostromoButton::new("02", "PLAY WHILE WAITING (ESC)", bounds.play_waiting_button(), COBALT, NostromoStyle::Hero)
            .emit(frame, focus == WaitingChoice::PlayWhileWaiting, true, target);
        NostromoButton::new("03", "CANCEL CONNECTION", bounds.cancel_dial_button(), HAZARD_RED, NostromoStyle::Hazard)
            .emit(frame, focus == WaitingChoice::CancelConnection, false, target);
    }

    fn status_line(&self) -> (String, Vec3) {
        match self.status.notice() {
            PortalNotice::NatPunchSent | PortalNotice::AutoPunchSent => ("NAT PUNCH SENT // GUEST LINKING...".to_string(), COBALT),
            PortalNotice::ClipboardEmpty => ("CLIPBOARD EMPTY".to_string(), AMBER),
            PortalNotice::InvalidTarget => ("INVALID 12-CHAR CODE, TICKET, OR IP".to_string(), HAZARD_RED),
            PortalNotice::ConnectionFailed => ("CONNECTION FAILED OR TIMED OUT".to_string(), HAZARD_RED),
            _ => {
                if self.draft.verify_punch_for(self.invite).is_some() {
                    return ("READY: PUNCH GUEST NAT // PRESS ENTER".to_string(), COBALT);
                }
                match self.draft.preview() {
                    JoinPreview::CodeReady(code) => (format!("READY: {} // PRESS ENTER", code.encode()), COBALT),
                    JoinPreview::CodeTypo => ("TYPO IN 12-CHAR CODE // CHECK LETTERS".to_string(), AMBER),
                    JoinPreview::TicketOrAddressReady => ("READY TO CONNECT // PRESS ENTER".to_string(), COBALT),
                    JoinPreview::Empty | JoinPreview::Malformed => {
                        let hint = if self.invite.active() {
                            "HOSTING: PASTE GUEST REPLY CODE OR SERVER"
                        } else {
                            "ENTER HOST'S 12-CHAR CODE OR PASTE"
                        };
                        (hint.to_string(), MUTED_BLUE)
                    }
                }
            }
        }
    }
}

impl super::PortalStudio {
    pub fn emit_hub_nostromo(
        &self,
        focus: PortalFocus,
        pointer: ScreenPoint,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        self.nostromo(pointer).emit_hub(focus, frame, target);
    }

    pub fn emit_join_nostromo(
        &self,
        focus: PortalFocus,
        pointer: ScreenPoint,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        self.nostromo(pointer).emit_join(focus, frame, target);
    }
}
