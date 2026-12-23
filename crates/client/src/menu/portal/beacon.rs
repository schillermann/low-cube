use glam::Vec3;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::avatar::AvatarMotor;
use crate::holo_slate::{DaylightInk, GlassSlab, SlabInk, TabletInk};
use crate::menu::clipboard::TextClipboard;
use crate::menu::glyph::PixelStamp;
use crate::menu::nostromo_button::{point_to_tablet, NostromoField, AMBER, COBALT, ICE_BLUE, MUTED_BLUE};
use crate::menu::terminal_dossier::{DossierBriefSlab, DossierCodeSlab, DossierRow, DossierRowsSlab};
use crate::menu::view::MenuView;
use crate::menu::widget::ScreenBounds;
use super::invite::PortalNotice;

/// Polymorphic guest NAT hole-punch beacon keeping visual & clipboard state alive across menu closes.
#[derive(Clone, Debug, PartialEq)]
pub enum PunchBeacon {
    Silent,
    Listening {
        reply_code: String,
        remaining: f32,
    },
}

impl PunchBeacon {
    pub const fn open(reply_code: String) -> Self {
        Self::Listening { reply_code, remaining: 180.0 }
    }

    pub const fn listening(&self) -> bool {
        matches!(self, Self::Listening { .. })
    }

    pub fn advance(&mut self, dt: f32) {
        if let Self::Listening { ref mut remaining, .. } = *self {
            *remaining = (*remaining - dt).max(0.0);
        }
    }

    pub fn copy_into(&self, clipboard: &dyn TextClipboard) -> PortalNotice {
        match *self {
            Self::Silent => PortalNotice::Idle,
            Self::Listening { ref reply_code, .. } => {
                let chat_line = format!("CO-OP REPLY CODE: {reply_code}");
                if clipboard.store_text(&chat_line) {
                    PortalNotice::ReplyCopied
                } else {
                    PortalNotice::ClipboardUnavailable
                }
            }
        }
    }

    fn pulse_glyph(&self, remaining: f32) -> &'static str {
        let phase = (((180.0 - remaining).max(0.0) * 2.4) as usize) % 3;
        match phase {
            0 => "[*..]",
            1 => "[.*.]",
            _ => "[..*]",
        }
    }

    fn countdown_label(&self, remaining: f32) -> String {
        let total = remaining.ceil().max(0.0) as u32;
        format!("{:02}:{:02}", total / 60, total % 60)
    }

    pub fn emit_hud_banner_for_frame(&self, frame: crate::surface::DisplayFrame, target: &mut dyn MeshTarget) {
        let Self::Listening { ref reply_code, remaining } = *self else {
            return;
        };
        let (sx, sy) = frame.dialog_canvas().scale();
        let top_y = 0.96;
        let half_w = 0.66 * sx;
        let bottom_y = top_y - 0.16 * sy;
        let pill = ScreenBounds::new(-half_w, bottom_y, half_w, top_y);
        pill.emit_framed(
            Vec3::new(0.05, 0.11, 0.16),
            Vec3::new(0.32, 0.78, 0.62),
            0.006 * sy,
            target,
        );
        let top = format!(
            "CO-OP SIGNAL OPEN {} {} - TELL HOST: {}",
            self.pulse_glyph(remaining),
            self.countdown_label(remaining),
            reply_code,
        );
        PixelStamp::caption(Vec3::new(0.96, 0.84, 0.36))
            .scaled(sx, sy)
            .emit_centered(&top, 0.0, top_y - 0.06 * sy, target);
        PixelStamp::caption(Vec3::new(0.68, 0.90, 0.78))
            .scaled(sx, sy)
            .emit_centered(
                "CODE COPIED • KEEP PLAYING WHILE HOST CONNECTS • [ESC] CO-OP",
                0.0,
                top_y - 0.12 * sy,
                target,
            );
    }

    pub fn emit_nostromo_waiting_hero(
        &self,
        code_box: ScreenBounds,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let Self::Listening { ref reply_code, remaining } = *self else {
            return;
        };
        NostromoField::new(code_box, reply_code, true).emit(AMBER, ICE_BLUE, frame, target);
        let live_line = format!(
            "2. SIGNAL OPEN {} {} // WAITING FOR HOST",
            self.pulse_glyph(remaining),
            self.countdown_label(remaining),
        );
        let (_, y_live) = point_to_tablet(0.0, 0.02);
        let (_, y_sub) = point_to_tablet(0.0, -0.04);
        DaylightInk::new(SlabInk::meta(COBALT)).center(&live_line, 0.0, y_live, frame, target);
        DaylightInk::new(SlabInk::meta(MUTED_BLUE))
            .center("CLOSING THIS MENU KEEPS YOUR CONNECTION OPEN", 0.0, y_sub, frame, target);
    }

    pub(crate) fn emit_nostromo_hub_dossier(
        &self,
        shell: &dyn GlassSlab,
        frame: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let Self::Listening { ref reply_code, remaining } = *self else {
            return;
        };
        let clock = format!("{} {}", self.pulse_glyph(remaining), self.countdown_label(remaining));
        let rows = [
            DossierRow::new("LINK", "DIALING HOST", AMBER),
            DossierRow::new("BEACON", &clock, COBALT),
        ];
        let tabled = DossierRowsSlab::new(shell, AMBER, &rows);
        let coded = DossierCodeSlab::new(&tabled, (-0.072, -0.022), reply_code, (AMBER, ICE_BLUE));
        DossierBriefSlab::new(
            &coded,
            "NAT HANDSHAKE // WAITING",
            ("SEND REPLY CODE TO YOUR HOST", "CLOSING MENU KEEPS SIGNAL LIVE"),
            AMBER,
        )
        .emit(frame, target);
    }

    #[cfg(test)]
    pub fn emit_waiting_hero(&self, code_box: ScreenBounds, target: &mut dyn MeshTarget) {
        let Self::Listening { ref reply_code, remaining } = *self else {
            return;
        };
        code_box.emit_framed(
            Vec3::new(0.04, 0.08, 0.13),
            Vec3::new(0.96, 0.82, 0.34),
            0.008,
            target,
        );
        PixelStamp::title(Vec3::new(0.98, 0.88, 0.42))
            .emit_centered(reply_code, 0.0, code_box.center_y(), target);
        let live_line = format!(
            "2. SIGNAL OPEN {} {} - WAITING FOR HOST PUNCH",
            self.pulse_glyph(remaining),
            self.countdown_label(remaining),
        );
        PixelStamp::caption(Vec3::new(0.42, 0.90, 0.62)).emit_centered(&live_line, 0.0, 0.02, target);
        PixelStamp::caption(Vec3::new(0.76, 0.82, 0.90)).emit_centered(
            "CLOSING THIS MENU KEEPS YOUR CONNECTION OPEN",
            0.0,
            -0.04,
            target,
        );
    }

    #[cfg(test)]
    pub fn emit_hub_summary(&self, target: &mut dyn MeshTarget) {
        let Self::Listening { ref reply_code, remaining } = *self else {
            return;
        };
        let head = format!("REPLY: {reply_code}");
        let sub = format!(
            "SIGNAL OPEN {} {} - WAITING FOR HOST",
            self.pulse_glyph(remaining),
            self.countdown_label(remaining),
        );
        PixelStamp::title(Vec3::new(0.96, 0.82, 0.34)).emit_centered(&head, 0.0, -0.18, target);
        PixelStamp::caption(Vec3::new(0.42, 0.90, 0.62)).emit_centered(&sub, 0.0, -0.29, target);
    }
}

/// Encapsulated guest signal beacon and transient portal notice state.
#[derive(Clone, Debug, PartialEq)]
pub struct PortalStatus {
    beacon: PunchBeacon,
    notice: PortalNotice,
}

impl PortalStatus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(beacon: PunchBeacon, notice: PortalNotice) -> Self {
        Self { beacon, notice }
    }

    pub const fn initial(notice: PortalNotice) -> Self {
        Self::new(PunchBeacon::Silent, notice)
    }

    pub const fn listening(&self) -> bool {
        self.beacon.listening()
    }

    pub const fn beacon(&self) -> &PunchBeacon {
        &self.beacon
    }

    pub const fn notice(&self) -> PortalNotice {
        self.notice
    }

    pub fn advance(&mut self, dt: f32) {
        self.beacon.advance(dt);
    }

    pub fn open_beacon(&mut self, reply_code: String, clipboard: &dyn TextClipboard) {
        self.beacon = PunchBeacon::open(reply_code);
        self.notice = self.beacon.copy_into(clipboard);
    }

    pub fn copy_beacon(&mut self, clipboard: &dyn TextClipboard) -> bool {
        if !self.beacon.listening() {
            return false;
        }
        self.notice = self.beacon.copy_into(clipboard);
        true
    }

    pub fn silence_beacon(&mut self) {
        self.beacon = PunchBeacon::Silent;
        if matches!(self.notice, PortalNotice::ReplyCopied) {
            self.notice = PortalNotice::Idle;
        }
    }

    pub fn record_notice(&mut self, next: PortalNotice) {
        self.notice = next;
    }
}

/// Focused `MenuView` adapter emitting the gameplay avatar reticle.
pub struct ReticleHud<'a> {
    motor: &'a dyn AvatarMotor,
    frame: crate::surface::DisplayFrame,
}

impl<'a> ReticleHud<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(motor: &'a dyn AvatarMotor, frame: crate::surface::DisplayFrame) -> Self {
        Self { motor, frame }
    }
}

impl MenuView for ReticleHud<'_> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.motor.emit_reticle_for_frame(self.frame, target);
    }
}

/// Decorator over any `MenuView` overlaying the live Co-op NAT signal banner anchored to the real top edge (`3` fields).
pub struct BeaconHud<'a, V> {
    beacon: &'a PunchBeacon,
    frame: crate::surface::DisplayFrame,
    inner: V,
}

impl<'a, V: MenuView> BeaconHud<'a, V> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn for_frame(beacon: &'a PunchBeacon, frame: crate::surface::DisplayFrame, inner: V) -> Self {
        Self { beacon, frame, inner }
    }
}

impl<V: MenuView> MenuView for BeaconHud<'_, V> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.inner.emit(target);
        self.beacon.emit_hud_banner_for_frame(self.frame, target);
    }
}
