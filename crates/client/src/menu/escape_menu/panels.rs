use winit::keyboard::KeyCode;
use engine::{FramePass, QuadBatch};
use world::MeshTarget;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::menu::clipboard::TextClipboard;
use crate::menu::pause_panel::{PausePanel, PauseSelection};
use crate::menu::portal::{BeaconHud, PortalInvite, PortalStudio, ReticleHud};
use crate::menu::view::{MenuView, VersionedView};
use crate::menu::widget::ScreenPoint;
use crate::menu::worlds::{SavedWorldStudio, WorldPanel};
use crate::menu::ModalDirective;
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use crate::world_vault::DiskWorldVault;
use super::overlay::{EscapeOverlay, SilentMenuView};
use super::pause_deck::PauseDeck;
use super::personal::PersonalPanels;
use super::phase::{ModalPhase, PendingDirective};

/// Strictly encapsulated collaborator panels and pause tablet deck owned by `EscapeMenu` (`4` fields).
pub(super) struct StudioPanels {
    worlds: Box<dyn WorldPanel>,
    portal: PortalStudio,
    personal: PersonalPanels,
    pause_deck: PauseDeck,
}

impl StudioPanels {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn with_deck(
        worlds: Box<dyn WorldPanel>,
        portal: PortalStudio,
        personal: PersonalPanels,
        pause_deck: PauseDeck,
    ) -> Self {
        Self { worlds, portal, personal, pause_deck }
    }

    pub(super) fn new(
        worlds: Box<dyn WorldPanel>,
        portal: PortalStudio,
        personal: PersonalPanels,
    ) -> Self {
        Self::with_deck(worlds, portal, personal, PauseDeck::stowed())
    }

    pub(super) fn assembled(
        vault: DiskWorldVault,
        invite: PortalInvite,
        portal_clipboard: Box<dyn TextClipboard>,
        report_clipboard: Box<dyn TextClipboard>,
    ) -> Self {
        Self::new(
            Box::new(SavedWorldStudio::live(vault)),
            PortalStudio::with_invite(invite, portal_clipboard),
            PersonalPanels::live(report_clipboard),
        )
    }

    #[cfg(test)]
    pub(super) fn seeded(
        worlds: Box<dyn WorldPanel>,
        portal: PortalStudio,
        black_box: crate::menu::black_box_panel::BlackBoxPanel,
    ) -> Self {
        Self::new(
            worlds,
            portal,
            PersonalPanels::new(
                Box::new(crate::menu::studio::WardrobeStudio::seeded()),
                Box::new(crate::menu::settings::ControlStudio::seeded()),
                black_box,
            ),
        )
    }

    pub(super) fn empty_worlds(&self) -> bool { self.worlds.empty_roster() }
    pub(super) fn dialing_active(&self) -> bool { self.portal.awaiting_host_punch() }
    pub(super) fn clear_active_world(&mut self) { self.worlds.clear_active_world(); }
    pub(super) fn cancel_join_dial(&mut self) { self.portal.clear_dial_state(); }
    pub(super) fn cancel_rebind_focus(&mut self) { self.personal.cancel_rebind(); }
    pub(super) fn move_pointer(&mut self, phase: ModalPhase, point: ScreenPoint) {
        if matches!(phase, ModalPhase::EscapePause) {
            self.pause_deck.track_pointer(point);
        }
        self.personal.move_pointer(phase, point);
    }

    pub(super) fn sync_display(&mut self, fullscreen: bool, ui_scale: UiScale) { self.personal.sync_display(fullscreen, ui_scale); }
    pub(super) fn release_grip(&mut self) { self.personal.release_grip(); }

    pub(super) fn open_pause(&mut self) {
        self.portal.refresh_startup_copy();
        self.pause_deck.open();
    }

    pub(super) fn return_to_pause(&mut self) {
        self.pause_deck.return_from_subpanel();
    }

    pub(super) fn stow_pause(&mut self) {
        self.pause_deck.stow();
    }

    fn open_worlds(&mut self) -> ModalPhase {
        self.worlds.sync_roster();
        if self.worlds.empty_roster() {
            self.worlds.prepare_new_draft();
            ModalPhase::WorldCreation
        } else {
            ModalPhase::WorldRoster
        }
    }

    fn activate_pause(&mut self, selection: PauseSelection, pointer: ScreenPoint) -> (ModalPhase, ModalDirective) {
        match selection {
            PauseSelection::Resume => {
                self.stow_pause();
                (ModalPhase::Gameplay, ModalDirective::ContinueSession)
            }
            PauseSelection::OpenWorlds => (self.open_worlds(), ModalDirective::ContinueSession),
            PauseSelection::OpenWardrobe => {
                self.personal.focus_wardrobe(pointer);
                (ModalPhase::CharacterWardrobe, ModalDirective::ContinueSession)
            }
            PauseSelection::OpenSettings => (ModalPhase::SettingsHub, ModalDirective::ContinueSession),
            PauseSelection::OpenMultiplayer => (ModalPhase::MultiplayerHub, ModalDirective::ContinueSession),
            PauseSelection::Quit => (ModalPhase::EscapePause, ModalDirective::ExitGame),
            PauseSelection::Unmatched => (ModalPhase::EscapePause, ModalDirective::ContinueSession),
        }
    }

    pub(super) fn press_pause(&mut self, pointer: ScreenPoint, surface: &dyn PlatformSurface) -> (ModalPhase, ModalDirective) {
        let selection = PausePanel::new().select(pointer);
        let (next, directive) = self.activate_pause(selection, pointer);
        if matches!(next, ModalPhase::Gameplay) {
            surface.capture_cursor();
        }
        (next, directive)
    }

    fn resolve_world_step(
        &mut self,
        phase: ModalPhase,
        dir: crate::menu::worlds::WorldPanelDirective,
        outcome: ModalDirective,
    ) -> (ModalPhase, ModalDirective) {
        if !matches!(outcome, ModalDirective::ContinueSession) {
            self.portal.announce_hosted(PortalInvite::empty());
        }
        let (next, out) = phase.apply_worlds(dir, outcome);
        if matches!(next, ModalPhase::EscapePause) {
            self.return_to_pause();
        }
        (next, out)
    }

    pub(super) fn press_subpanel(
        &mut self,
        phase: ModalPhase,
        pointer: ScreenPoint,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> (ModalPhase, ModalDirective) {
        let (next, out) = match phase {
            ModalPhase::WorldRoster | ModalPhase::WorldCreation => {
                let mut pending = PendingDirective::idle();
                let dir = if matches!(phase, ModalPhase::WorldRoster) {
                    self.worlds.press_roster(pointer, &mut pending)
                } else {
                    self.worlds.press_creation(pointer, &mut pending)
                };
                self.resolve_world_step(phase, dir, pending.into_directive())
            }
            ModalPhase::MultiplayerHub => phase.apply_portal(self.portal.press_hub_pointer(pointer)),
            ModalPhase::PortalJoin => phase.apply_portal(self.portal.press_pointer(pointer)),
            other => (self.personal.press_panel(other, pointer, surface, avatar), ModalDirective::ContinueSession),
        };
        if matches!(next, ModalPhase::Gameplay) {
            self.stow_pause();
            surface.capture_cursor();
        } else if matches!(next, ModalPhase::EscapePause) {
            self.return_to_pause();
        }
        (next, out)
    }

    pub(super) fn handle_key(
        &mut self,
        phase: ModalPhase,
        code: KeyCode,
        ctrl_held: bool,
        avatar: &mut dyn Avatar,
    ) -> (ModalPhase, ModalDirective) {
        match phase {
            ModalPhase::CharacterWardrobe | ModalPhase::ControlSettings => {
                self.personal.handle_key(phase, code, avatar);
                (phase, ModalDirective::ContinueSession)
            }
            ModalPhase::WorldCreation => {
                let mut pending = PendingDirective::idle();
                let dir = self.worlds.handle_creation_key(code, ctrl_held, self.portal.clipboard(), &mut pending);
                self.resolve_world_step(phase, dir, pending.into_directive())
            }
            ModalPhase::PortalJoin => phase.apply_portal(self.portal.handle_key(code, ctrl_held)),
            ModalPhase::EscapePause | ModalPhase::MultiplayerHub if ctrl_held && code == KeyCode::KeyC => {
                self.portal.copy_hosted_ticket();
                (phase, ModalDirective::ContinueSession)
            }
            ModalPhase::EscapePause | ModalPhase::MultiplayerHub if ctrl_held && code == KeyCode::KeyV => {
                phase.apply_portal(self.portal.paste_guest_reply())
            }
            ModalPhase::EscapePause if !ctrl_held && matches!(code, KeyCode::KeyW | KeyCode::ArrowUp) => {
                self.pause_deck.step_up();
                (phase, ModalDirective::ContinueSession)
            }
            ModalPhase::EscapePause if !ctrl_held && matches!(code, KeyCode::KeyS | KeyCode::ArrowDown) => {
                self.pause_deck.step_down();
                (phase, ModalDirective::ContinueSession)
            }
            ModalPhase::EscapePause if !ctrl_held && matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) => {
                self.activate_pause(self.pause_deck.focused(), ScreenPoint::center())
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

    pub(super) fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        self.personal.handle_trigger(trigger, avatar)
    }

    pub(super) fn sync_controls(&self, controls: &mut dyn KeyboardControls) {
        self.personal.sync_controls(controls);
    }

    pub(super) fn announce_portal(&mut self, invite: PortalInvite) { self.portal.announce_hosted(invite); }
    pub(super) fn announce_auto_punch(&mut self) { self.portal.announce_auto_punch(); }
    pub(super) fn announce_punch_code(&mut self, punch_code: String) { self.portal.announce_punch_reply(punch_code); }
    pub(super) fn report_join_failure(&mut self) { self.portal.report_connection_failure(); }

    pub(super) fn step_overlays(&mut self, phase: ModalPhase, dt: f32) {
        self.portal.step(dt);
        match phase {
            ModalPhase::CharacterWardrobe => self.personal.step_wardrobe(dt),
            ModalPhase::EscapePause => self.pause_deck.step(dt),
            _ => {}
        }
    }

    pub(super) fn emit_studio(&self, target: &mut dyn MeshTarget) {
        self.personal.emit_stage(target);
    }

    pub(super) fn emit_pause_tablet(&self, target: &mut dyn MeshTarget) {
        self.pause_deck.emit(self.portal.hosted_active(), target);
    }

    pub(super) fn emit_ui(&self, phase: ModalPhase, pointer: ScreenPoint, avatar: &dyn Avatar, frame: DisplayFrame, target: &mut dyn MeshTarget) {
        match phase {
            ModalPhase::Gameplay => BeaconHud::new(self.portal.beacon(), ReticleHud::new(avatar, frame)).emit(target),
            ModalPhase::EscapePause => {
                VersionedView::current(BeaconHud::new(self.portal.beacon(), SilentMenuView)).emit(target);
            }
            ModalPhase::WorldRoster => self.worlds.emit_roster(pointer, target),
            ModalPhase::WorldCreation => self.worlds.emit_creation(pointer, target),
            ModalPhase::MultiplayerHub => VersionedView::current(self.portal.hub_view(pointer)).emit(target),
            ModalPhase::PortalJoin => self.portal.emit_join_screen(pointer, target),
            other => self.personal.emit_ui(other, pointer, avatar, target),
        }
    }

    pub(super) fn draw_overlay(
        &self,
        phase: ModalPhase,
        pass: &mut dyn FramePass,
        stage_batch: &QuadBatch,
        ui_batch: &QuadBatch,
        aspect: f32,
    ) {
        EscapeOverlay::new(phase, aspect).draw(
            pass,
            self.personal.stage_projection(aspect),
            stage_batch,
            ui_batch,
        );
    }
}
