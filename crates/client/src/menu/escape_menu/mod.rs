mod overlay;
mod panels;
mod pause_deck;
mod personal;
mod phase;
mod realm;
mod tablet_slide;
mod tablet_surface;

use winit::keyboard::KeyCode;
use engine::{FramePass, QuadBatch};
use world::MeshTarget;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use crate::world_vault::DiskWorldVault;
#[cfg(test)]
use super::black_box_panel::BlackBoxPanel;
use super::clipboard::TextClipboard;
#[cfg(test)]
use super::clipboard::{MemoryClipboard, SystemClipboard};
use super::portal::PortalInvite;
#[cfg(test)]
use super::portal::PortalStudio;
use super::widget::ScreenPoint;
#[cfg(test)]
use super::worlds::{WorldPanel, WorldStudio};
use super::{ModalDirective, SessionModal};
use panels::StudioPanels;
use phase::ModalPhase;

/// Encapsulated Escape menu, World Studio, 3D Character Studio, Settings, Co-op Portal, and Flight Blackbox (`4` fields).
pub struct EscapeMenu {
    phase: ModalPhase,
    raw_cursor: ScreenPoint,
    panels: StudioPanels,
    frame: DisplayFrame,
}

impl EscapeMenu {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn from_parts(phase: ModalPhase, raw_cursor: ScreenPoint, panels: StudioPanels, frame: DisplayFrame) -> Self {
        Self { phase, raw_cursor, panels, frame }
    }

    fn new(phase: ModalPhase, raw_cursor: ScreenPoint, panels: StudioPanels) -> Self {
        Self::from_parts(phase, raw_cursor, panels, DisplayFrame::hd())
    }

    fn mapped_pointer(&self) -> ScreenPoint {
        self.phase.canvas_for(self.frame).unproject(self.raw_cursor)
    }

    fn resync_subpanel_pointer(&mut self) {
        if !matches!(self.phase, ModalPhase::EscapePause) {
            let mapped = self.mapped_pointer();
            self.panels.move_pointer(self.phase, mapped);
        }
    }

    fn advance_phase(&mut self, next: ModalPhase) {
        let prev = self.phase;
        self.phase = next;
        self.panels.transition_phase(prev, next);
        self.resync_subpanel_pointer();
    }

    #[cfg(test)]
    pub fn closed() -> Self {
        Self::with_clipboard(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")))
    }

    #[cfg(test)]
    pub fn with_custom_portal(portal: PortalStudio) -> Self {
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        Self::new(ModalPhase::Gameplay, ScreenPoint::center(), StudioPanels::seeded(Box::new(WorldStudio::empty()), portal, bb))
    }

    #[cfg(test)]
    pub fn with_custom_black_box(black_box: BlackBoxPanel) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        Self::new(ModalPhase::Gameplay, ScreenPoint::center(), StudioPanels::seeded(Box::new(WorldStudio::empty()), portal, black_box))
    }

    #[cfg(test)]
    pub fn with_clipboard(invite: PortalInvite, clipboard: Box<dyn TextClipboard>) -> Self {
        let portal = PortalStudio::with_invite(invite, clipboard);
        let bb = BlackBoxPanel::with_clipboard(SystemClipboard::new().detached());
        Self::new(ModalPhase::Gameplay, ScreenPoint::center(), StudioPanels::seeded(Box::new(WorldStudio::empty()), portal, bb))
    }

    #[cfg(test)]
    pub fn opened_on_worlds(worlds: Box<dyn WorldPanel>) -> Self {
        let portal = PortalStudio::with_invite(PortalInvite::empty(), Box::new(MemoryClipboard::seeded("")));
        let bb = BlackBoxPanel::with_clipboard(Box::new(MemoryClipboard::seeded("")));
        let mut panels = StudioPanels::seeded(worlds, portal, bb);
        let phase = ModalPhase::initial_worlds(panels.empty_worlds());
        panels.raised_on(phase);
        Self::new(phase, ScreenPoint::center(), panels)
    }

    pub fn with_vault_and_clipboards(
        vault: DiskWorldVault,
        invite: PortalInvite,
        portal_clipboard: Box<dyn TextClipboard>,
        report_clipboard: Box<dyn TextClipboard>,
    ) -> Self {
        Self::new(
            ModalPhase::Gameplay,
            ScreenPoint::center(),
            StudioPanels::assembled(vault, invite, portal_clipboard, report_clipboard),
        )
    }

    pub fn startup_worlds(
        vault: DiskWorldVault,
        invite: PortalInvite,
        portal_clipboard: Box<dyn TextClipboard>,
        report_clipboard: Box<dyn TextClipboard>,
    ) -> Self {
        let mut panels = StudioPanels::assembled(vault, invite, portal_clipboard, report_clipboard);
        let phase = ModalPhase::initial_worlds(panels.empty_worlds());
        panels.raised_on(phase);
        Self::new(phase, ScreenPoint::center(), panels)
    }
}

impl SessionModal for EscapeMenu {
    fn open(&self) -> bool {
        !matches!(self.phase, ModalPhase::Gameplay)
    }

    #[cfg(test)]
    fn dialing_active(&self) -> bool {
        self.panels.dialing_active()
    }

    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        let next = match self.phase {
            ModalPhase::Gameplay => {
                self.panels.open_pause();
                surface.release_cursor();
                ModalPhase::EscapePause
            }
            ModalPhase::EscapePause => {
                self.panels.stow_pause();
                surface.capture_cursor();
                ModalPhase::Gameplay
            }
            ModalPhase::WorldCreation => {
                surface.release_cursor();
                if self.panels.empty_worlds() {
                    self.panels.return_to_pause();
                    ModalPhase::EscapePause
                } else {
                    ModalPhase::WorldRoster
                }
            }
            ModalPhase::WorldRoster | ModalPhase::CharacterWardrobe | ModalPhase::SettingsHub | ModalPhase::MultiplayerHub => {
                self.panels.return_to_pause();
                surface.release_cursor();
                ModalPhase::EscapePause
            }
            ModalPhase::PortalJoin if self.panels.dialing_active() => {
                surface.capture_cursor();
                ModalPhase::Gameplay
            }
            ModalPhase::PortalJoin => {
                surface.release_cursor();
                ModalPhase::MultiplayerHub
            }
            ModalPhase::ControlSettings => {
                self.panels.cancel_rebind_focus();
                surface.release_cursor();
                ModalPhase::SettingsHub
            }
            ModalPhase::FlightBlackBox => {
                surface.release_cursor();
                ModalPhase::SettingsHub
            }
        };
        self.advance_phase(next);
        ModalDirective::ContinueSession
    }

    fn reopen_pause(&mut self) {
        self.phase = ModalPhase::EscapePause;
        self.panels.open_pause();
    }

    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        self.frame = frame;
        self.panels.sync_display(fullscreen, ui_scale);
        self.resync_subpanel_pointer();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.raw_cursor = point;
        let mapped = self.mapped_pointer();
        self.panels.move_pointer(self.phase, mapped);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        let pointer = self.mapped_pointer();
        let (next_phase, directive) = match self.phase {
            ModalPhase::Gameplay => (ModalPhase::Gameplay, ModalDirective::ContinueSession),
            ModalPhase::EscapePause => self.panels.press_pause(pointer, surface),
            other => {
                let res = self.panels.press_subpanel(other, pointer, surface, avatar);
                self.frame = surface.display_frame();
                res
            }
        };
        self.advance_phase(next_phase);
        directive
    }

    fn release_mouse(&mut self) {
        self.panels.release_grip();
    }

    fn handle_key(&mut self, code: KeyCode, ctrl_held: bool, avatar: &mut dyn Avatar) -> ModalDirective {
        let (next_phase, directive) = self.panels.handle_key(self.phase, code, ctrl_held, avatar);
        self.advance_phase(next_phase);
        directive
    }

    fn handle_text(&mut self, text: &str) {
        self.panels.append_text(self.phase, text);
    }

    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        matches!(self.phase, ModalPhase::ControlSettings) && self.panels.handle_trigger(trigger, avatar)
    }

    fn sync_controls(&self, controls: &mut dyn KeyboardControls) {
        self.panels.sync_controls(controls);
    }

    fn announce_portal(&mut self, invite: PortalInvite) {
        self.panels.announce_portal(invite);
    }

    fn announce_auto_punch(&mut self) {
        self.panels.announce_auto_punch();
    }

    fn announce_punch_code(&mut self, punch_code: String) {
        self.panels.announce_punch_code(punch_code);
        self.advance_phase(ModalPhase::PortalJoin);
    }

    fn complete_join(&mut self, surface: &dyn PlatformSurface) {
        self.panels.cancel_join_dial();
        self.panels.clear_active_world();
        self.panels.stow_pause();
        self.phase = ModalPhase::Gameplay;
        surface.capture_cursor();
    }

    fn report_join_failure(&mut self) {
        self.panels.report_join_failure();
        self.advance_phase(ModalPhase::PortalJoin);
    }

    fn step(&mut self, dt: f32) {
        self.panels.step_overlays(self.phase, dt);
    }

    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        let mapped = self.mapped_pointer();
        if self.phase.tablet_hosted() {
            self.panels.emit_tablet_stage(self.phase, mapped, avatar, self.frame.dialog_canvas(), target);
        } else {
            self.panels.emit_ui(self.phase, mapped, avatar, self.frame, target);
        }
        self.panels.emit_chrome(self.phase, self.frame, target);
    }

    fn emit_studio(&self, target: &mut dyn MeshTarget) {
        if matches!(self.phase, ModalPhase::CharacterWardrobe) {
            self.panels.emit_studio(target);
        }
    }

    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        let mut stage_batch = QuadBatch::empty();
        self.emit_studio(&mut stage_batch);
        let mut ui_batch = QuadBatch::empty();
        let mapped = self.phase.canvas_for(frame).unproject(self.raw_cursor);
        self.panels.emit_ui(self.phase, mapped, avatar, frame, &mut ui_batch);
        let mut chrome_batch = QuadBatch::empty();
        self.panels.emit_chrome(self.phase, frame, &mut chrome_batch);
        self.panels.draw_overlay(self.phase, pass, (&stage_batch, &ui_batch, &chrome_batch), mapped, avatar, frame);
    }
}
