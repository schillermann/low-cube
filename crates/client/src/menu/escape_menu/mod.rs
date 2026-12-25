mod hover_latch;
mod overlay;
mod panels;
mod pause_deck;
mod personal;
mod phase;
mod realm;
mod settings_deck;
mod tablet_slide;
mod tablet_surface;
#[cfg(test)]
mod test_fixtures;

use winit::keyboard::KeyCode;
use engine::{FramePass, QuadBatch};
use world::MeshTarget;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use crate::world_vault::{DiskWorldVault, WorldSlug};
use super::clipboard::TextClipboard;
use super::portal::PortalInvite;
use super::widget::ScreenPoint;
use super::{
    ModalDirective, ModalFrame, ModalGameplay, ModalKeyboard, ModalPointer, ModalPortalLink,
    ModalStage,
};
use hover_latch::HoverLatch;
use panels::StudioPanels;
use phase::ModalPhase;

/// Encapsulated Escape menu, World Studio, 3D Character Studio, Settings, Co-op Portal, and Flight Blackbox (`4` fields).
pub struct EscapeMenu {
    phase: ModalPhase,
    pointer: HoverLatch,
    panels: StudioPanels,
    frame: DisplayFrame,
}

impl EscapeMenu {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn from_parts(phase: ModalPhase, pointer: HoverLatch, panels: StudioPanels, frame: DisplayFrame) -> Self {
        Self { phase, pointer, panels, frame }
    }

    fn new(phase: ModalPhase, pointer: HoverLatch, panels: StudioPanels) -> Self {
        Self::from_parts(phase, pointer, panels, DisplayFrame::hd())
    }

    fn mapped_pointer(&self) -> ScreenPoint {
        self.pointer.unprojected(self.phase.canvas_for(self.frame))
    }

    fn resync_subpanel_pointer(&mut self) {
        if !self.phase.tablet_hosted() {
            let mapped = self.mapped_pointer();
            self.panels.move_pointer(self.phase, mapped);
        }
    }

    fn advance_phase(&mut self, next: ModalPhase) {
        let prev = self.phase;
        self.phase = next;
        if prev != next {
            self.pointer = self.pointer.reanchored();
        }
        self.panels.transition_phase(prev, next);
        self.resync_subpanel_pointer();
    }

    pub fn with_vault_and_clipboards(
        vault: DiskWorldVault,
        invite: PortalInvite,
        portal_clipboard: Box<dyn TextClipboard>,
        report_clipboard: Box<dyn TextClipboard>,
    ) -> Self {
        Self::new(
            ModalPhase::Gameplay,
            HoverLatch::anchored(ScreenPoint::center()),
            StudioPanels::assembled(vault, invite, portal_clipboard, report_clipboard),
        )
    }

    pub fn startup_title(
        vault: DiskWorldVault,
        invite: PortalInvite,
        portal_clipboard: Box<dyn TextClipboard>,
        report_clipboard: Box<dyn TextClipboard>,
    ) -> Self {
        let mut panels = StudioPanels::assembled(vault, invite, portal_clipboard, report_clipboard);
        panels.raised_title();
        Self::new(ModalPhase::EscapePause, HoverLatch::awaiting_initial(), panels)
    }

    pub fn with_active_world(mut self, slug: WorldSlug) -> Self {
        self.panels.mark_active_world(slug);
        self
    }
}

impl ModalFrame for EscapeMenu {
    fn open(&self) -> bool {
        !matches!(self.phase, ModalPhase::Gameplay)
    }

    fn accepts_text(&self) -> bool {
        match self.phase {
            ModalPhase::WorldCreation => true,
            ModalPhase::PortalJoin => !self.panels.dialing_active(),
            _ => false,
        }
    }

    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        self.frame = frame;
        self.panels.sync_display(fullscreen, ui_scale);
        self.resync_subpanel_pointer();
    }

    fn step(&mut self, dt: f32) {
        self.panels.step_overlays(self.phase, dt);
    }

    #[cfg(test)]
    fn dialing_active(&self) -> bool {
        self.panels.dialing_active()
    }
}

impl ModalPointer for EscapeMenu {
    fn move_cursor(&mut self, point: ScreenPoint) {
        let (next, deliberate_hover) = self.pointer.advance(point);
        self.pointer = next;
        let mapped = self.mapped_pointer();
        if deliberate_hover || !self.phase.tablet_hosted() {
            self.panels.move_pointer(self.phase, mapped);
        }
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

    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        matches!(self.phase, ModalPhase::ControlSettings) && self.panels.handle_trigger(trigger, avatar)
    }
}

impl ModalKeyboard for EscapeMenu {
    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        let habitation = self.panels.habitation();
        let next = match self.phase {
            ModalPhase::Gameplay => {
                self.panels.open_pause();
                ModalPhase::EscapePause
            }
            ModalPhase::EscapePause => habitation.escape_from_pause(),
            ModalPhase::WorldCreation => {
                if self.panels.empty_worlds() {
                    ModalPhase::EscapePause
                } else {
                    ModalPhase::WorldRoster
                }
            }
            ModalPhase::WorldRoster if self.panels.disarm_world_delete() => ModalPhase::WorldRoster,
            ModalPhase::WorldRoster | ModalPhase::CharacterWardrobe | ModalPhase::SettingsHub | ModalPhase::MultiplayerHub => {
                ModalPhase::EscapePause
            }
            ModalPhase::PortalJoin => habitation.escape_from_portal_join(self.panels.dialing_active()),
            ModalPhase::ControlSettings => {
                self.panels.cancel_rebind_focus();
                ModalPhase::SettingsHub
            }
            ModalPhase::FlightBlackBox => ModalPhase::SettingsHub,
        };
        if matches!(next, ModalPhase::Gameplay) {
            self.panels.stow_pause();
            surface.capture_cursor();
        } else {
            if matches!(next, ModalPhase::EscapePause) && !matches!(self.phase, ModalPhase::Gameplay | ModalPhase::EscapePause) {
                self.panels.return_to_pause();
            }
            surface.release_cursor();
        }
        self.advance_phase(next);
        ModalDirective::ContinueSession
    }

    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective {
        if self.phase.tablet_hosted()
            && !ctrl_held
            && !self.accepts_text()
            && matches!(code, KeyCode::KeyW | KeyCode::KeyS | KeyCode::ArrowUp | KeyCode::ArrowDown)
        {
            self.pointer = self.pointer.reanchored();
        }
        let (next_phase, directive) = self.panels.handle_key(self.phase, code, ctrl_held, surface, avatar);
        self.frame = surface.display_frame();
        self.advance_phase(next_phase);
        directive
    }

    fn handle_text(&mut self, text: &str) {
        self.panels.append_text(self.phase, text);
    }

    fn sync_controls(&mut self, controls: &mut dyn KeyboardControls) {
        self.panels.sync_controls(controls);
    }
}

impl ModalGameplay for EscapeMenu {}

impl ModalPortalLink for EscapeMenu {
    fn announce_portal(&mut self, invite: PortalInvite) { self.panels.announce_portal(invite); }
    fn announce_auto_punch(&mut self) { self.panels.announce_auto_punch(); }

    fn announce_punch_code(&mut self, punch_code: String) {
        self.panels.announce_punch_code(punch_code);
        self.advance_phase(ModalPhase::PortalJoin);
    }

    fn complete_join(&mut self, surface: &dyn PlatformSurface) {
        self.panels.cancel_join_dial();
        self.panels.clear_active_world();
        self.panels.enter_world();
        self.panels.stow_pause();
        self.phase = ModalPhase::Gameplay;
        surface.capture_cursor();
    }

    fn report_join_failure(&mut self) {
        self.panels.report_join_failure();
        self.advance_phase(ModalPhase::PortalJoin);
    }
}

impl ModalStage for EscapeMenu {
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
        let mapped = self.pointer.unprojected(self.phase.canvas_for(frame));
        self.panels.emit_ui(self.phase, mapped, avatar, frame, &mut ui_batch);
        let mut chrome_batch = QuadBatch::empty();
        self.panels.emit_chrome(self.phase, frame, &mut chrome_batch);
        self.panels.draw_overlay(self.phase, pass, (&stage_batch, &ui_batch, &chrome_batch), mapped, avatar, frame);
    }
}
