use winit::keyboard::KeyCode;
use engine::{FramePass, QuadBatch};
use world::MeshTarget;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::menu::clipboard::TextClipboard;
use crate::menu::pause_panel::{MenuPosture, PausePanel, PauseSelection};
use crate::menu::portal::{PortalInvite, ReticleHud};
#[cfg(test)]
use crate::menu::portal::PortalStudio;
use crate::menu::view::MenuView;
use crate::menu::widget::{AspectCanvas, ScreenPoint};
#[cfg(test)]
use crate::menu::worlds::WorldPanel;
use crate::menu::ModalDirective;
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use crate::world_vault::{DiskWorldVault, WorldSlug};
use super::overlay::EscapeOverlay;
use super::pause_deck::{Habitation, PauseDeck};
use super::personal::PersonalPanels;
use super::phase::ModalPhase;
use super::realm::RealmPanels;

/// Strictly encapsulated collaborator panels and pause tablet deck owned by `EscapeMenu` (`3` fields).
pub(super) struct StudioPanels {
    realm: RealmPanels,
    personal: PersonalPanels,
    pause_deck: PauseDeck,
}

impl StudioPanels {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn with_deck(realm: RealmPanels, personal: PersonalPanels, pause_deck: PauseDeck) -> Self {
        Self { realm, personal, pause_deck }
    }

    pub(super) fn assembled(
        vault: DiskWorldVault,
        invite: PortalInvite,
        portal_clipboard: Box<dyn TextClipboard>,
        report_clipboard: Box<dyn TextClipboard>,
    ) -> Self {
        Self::with_deck(
            RealmPanels::live(vault, invite, portal_clipboard),
            PersonalPanels::live(report_clipboard),
            PauseDeck::stowed(),
        )
    }

    #[cfg(test)]
    pub(super) fn seeded(
        worlds: Box<dyn WorldPanel>,
        portal: PortalStudio,
        black_box: crate::menu::black_box_panel::BlackBoxPanel,
    ) -> Self {
        Self::with_deck(
            RealmPanels::new(worlds, portal),
            PersonalPanels::new(
                Box::new(crate::menu::studio::WardrobeStudio::seeded()),
                Box::new(crate::menu::settings::ControlStudio::seeded()),
                black_box,
            ),
            PauseDeck::stowed(),
        )
    }

    pub(super) fn habitation(&self) -> Habitation { self.pause_deck.habitation() }
    pub(super) fn empty_worlds(&self) -> bool { self.realm.empty_worlds() }
    pub(super) fn dialing_active(&self) -> bool { self.realm.dialing_active() }
    pub(super) fn mark_active_world(&mut self, slug: WorldSlug) { self.realm.mark_active_world(slug); }
    pub(super) fn clear_active_world(&mut self) { self.realm.clear_active_world(); }
    pub(super) fn cancel_join_dial(&mut self) { self.realm.cancel_join_dial(); }
    pub(super) fn cancel_rebind_focus(&mut self) { self.personal.cancel_rebind(); }
    pub(super) fn sync_display(&mut self, fullscreen: bool, ui_scale: UiScale) { self.personal.sync_display(fullscreen, ui_scale); }
    pub(super) fn release_grip(&mut self) { self.personal.release_grip(); }
    pub(super) fn raised_title(&mut self) { self.pause_deck = PauseDeck::raised_title(); }
    #[cfg(test)]
    pub(super) fn raised_on(&mut self, phase: ModalPhase) { self.pause_deck = PauseDeck::raised_on(phase); }
    pub(super) fn enter_world(&mut self) { self.pause_deck.enter_world(); }
    pub(super) fn return_to_pause(&mut self) { self.pause_deck.return_from_subpanel(); }
    pub(super) fn stow_pause(&mut self) { self.pause_deck.stow(); }
    pub(super) fn announce_portal(&mut self, invite: PortalInvite) { self.realm.announce_portal(invite); }
    pub(super) fn announce_auto_punch(&mut self) { self.realm.announce_auto_punch(); }
    pub(super) fn announce_punch_code(&mut self, code: String) { self.realm.announce_punch_code(code); }
    pub(super) fn report_join_failure(&mut self) { self.realm.report_join_failure(); }
    pub(super) fn append_text(&mut self, phase: ModalPhase, text: &str) { self.realm.append_text(phase, text); }
    pub(super) fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        self.personal.handle_trigger(trigger, avatar)
    }
    pub(super) fn sync_controls(&self, controls: &mut dyn KeyboardControls) { self.personal.sync_controls(controls); }
    pub(super) fn emit_studio(&self, target: &mut dyn MeshTarget) { self.personal.emit_stage(target); }

    pub(super) fn posture(&self) -> MenuPosture {
        self.pause_deck.habitation().menu_posture(|| self.realm.title_posture())
    }

    pub(super) fn move_pointer(&mut self, phase: ModalPhase, point: ScreenPoint) {
        if matches!(phase, ModalPhase::EscapePause) {
            let posture = self.posture();
            self.pause_deck.track_pointer(&posture, point);
        }
        self.personal.move_pointer(phase, point);
        self.realm.move_pointer(phase, point);
    }

    pub(super) fn transition_phase(&mut self, from: ModalPhase, to: ModalPhase) {
        if from == to {
            return;
        }
        self.pause_deck.transition_page(from, to, self.realm.expanded_hub());
        self.personal.transition_phase(from, to);
        self.realm.transition_phase(from, to);
    }

    pub(super) fn open_pause(&mut self) {
        self.realm.refresh_startup_copy();
        self.pause_deck.open();
    }

    fn settle_transition(
        &mut self,
        from: ModalPhase,
        next: ModalPhase,
        out: ModalDirective,
        surface: &dyn PlatformSurface,
    ) -> (ModalPhase, ModalDirective) {
        if matches!(out, ModalDirective::ActivateWorld(_)) {
            self.pause_deck.enter_world();
        } else if matches!(out, ModalDirective::EvictWorld(_)) {
            self.pause_deck.return_to_title();
            surface.release_cursor();
        }
        if matches!(next, ModalPhase::Gameplay) {
            self.stow_pause();
            surface.capture_cursor();
        } else if matches!(next, ModalPhase::EscapePause) && !matches!(from, ModalPhase::EscapePause) {
            self.return_to_pause();
        }
        (next, out)
    }

    fn activate_pause(
        &mut self,
        selection: PauseSelection,
        pointer: ScreenPoint,
        surface: &dyn PlatformSurface,
    ) -> (ModalPhase, ModalDirective) {
        let (next, directive) = match selection {
            PauseSelection::Resume => (self.pause_deck.habitation().escape_from_pause(), ModalDirective::ContinueSession),
            PauseSelection::ContinueRecent => self.realm.continue_recent(),
            PauseSelection::StartNewWorld => (self.realm.open_creation(), ModalDirective::ContinueSession),
            PauseSelection::OpenWorlds => (self.realm.open_worlds(), ModalDirective::ContinueSession),
            PauseSelection::OpenWardrobe => {
                self.personal.focus_wardrobe(pointer);
                (ModalPhase::CharacterWardrobe, ModalDirective::ContinueSession)
            }
            PauseSelection::OpenSettings => (ModalPhase::SettingsHub, ModalDirective::ContinueSession),
            PauseSelection::OpenMultiplayer => (ModalPhase::MultiplayerHub, ModalDirective::ContinueSession),
            PauseSelection::JoinCoop => (ModalPhase::PortalJoin, ModalDirective::ContinueSession),
            PauseSelection::Quit => (ModalPhase::EscapePause, ModalDirective::ExitGame),
            PauseSelection::Unmatched => (ModalPhase::EscapePause, ModalDirective::ContinueSession),
        };
        self.settle_transition(ModalPhase::EscapePause, next, directive, surface)
    }

    pub(super) fn press_pause(&mut self, pointer: ScreenPoint, surface: &dyn PlatformSurface) -> (ModalPhase, ModalDirective) {
        let posture = self.posture();
        let selection = PausePanel::new().select_in(&posture, pointer);
        self.activate_pause(selection, pointer, surface)
    }

    pub(super) fn press_subpanel(
        &mut self,
        phase: ModalPhase,
        pointer: ScreenPoint,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> (ModalPhase, ModalDirective) {
        let habitation = self.pause_deck.habitation();
        let (next, out) = match phase {
            ModalPhase::WorldRoster | ModalPhase::WorldCreation | ModalPhase::MultiplayerHub | ModalPhase::PortalJoin => {
                self.realm.press_pointer(phase, pointer, habitation)
            }
            other => (self.personal.press_panel(other, pointer, surface, avatar), ModalDirective::ContinueSession),
        };
        self.settle_transition(phase, next, out, surface)
    }

    pub(super) fn handle_key(
        &mut self,
        phase: ModalPhase,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> (ModalPhase, ModalDirective) {
        let habitation = self.pause_deck.habitation();
        match phase {
            ModalPhase::CharacterWardrobe
            | ModalPhase::ControlSettings
            | ModalPhase::SettingsHub
            | ModalPhase::FlightBlackBox => {
                let next = self.personal.handle_key(phase, code, ctrl_held, surface, avatar);
                self.settle_transition(phase, next, ModalDirective::ContinueSession, surface)
            }
            ModalPhase::EscapePause if !ctrl_held => {
                let posture = self.posture();
                if let Some(sel) = self.pause_deck.step_key(&posture, code) {
                    self.activate_pause(sel, ScreenPoint::center(), surface)
                } else {
                    (phase, ModalDirective::ContinueSession)
                }
            }
            other => {
                let (next, out) = self.realm.handle_key(other, code, ctrl_held, habitation);
                self.settle_transition(other, next, out, surface)
            }
        }
    }

    pub(super) fn step_overlays(&mut self, phase: ModalPhase, dt: f32) {
        self.realm.step(dt);
        if matches!(phase, ModalPhase::CharacterWardrobe) {
            self.personal.step_wardrobe(dt);
        } else if phase.tablet_hosted() {
            self.pause_deck.step(dt);
        }
    }

    pub(super) fn emit_tablet_stage(
        &self,
        phase: ModalPhase,
        pointer: ScreenPoint,
        avatar: &dyn Avatar,
        canvas: AspectCanvas,
        target: &mut dyn MeshTarget,
    ) {
        let posture = self.posture();
        let meta = (self.realm.hosted_active(), self.realm.dialing_active(), self.realm.expanded_hub());
        self.pause_deck.emit_tablet(
            phase,
            &posture,
            meta,
            canvas,
            |page, frame, out| match page {
                ModalPhase::WorldRoster
                | ModalPhase::WorldCreation
                | ModalPhase::MultiplayerHub
                | ModalPhase::PortalJoin => self.realm.emit_tablet_page(page, pointer, frame, out),
                other => self.personal.emit_tablet_page(other, avatar, frame, out),
            },
            target,
        );
    }

    pub(super) fn emit_ui(&self, phase: ModalPhase, pointer: ScreenPoint, avatar: &dyn Avatar, frame: DisplayFrame, target: &mut dyn MeshTarget) {
        match phase {
            ModalPhase::Gameplay => ReticleHud::new(avatar, frame).emit(target),
            p if p.tablet_hosted() => {}
            other => self.personal.emit_ui(other, pointer, avatar, target),
        }
    }

    pub(super) fn emit_chrome(&self, phase: ModalPhase, frame: DisplayFrame, target: &mut dyn MeshTarget) {
        EscapeOverlay::new(phase, frame).emit_chrome(self.realm.beacon(), target);
    }

    pub(super) fn draw_overlay(
        &self,
        phase: ModalPhase,
        pass: &mut dyn FramePass,
        batches: (&QuadBatch, &QuadBatch, &QuadBatch),
        pointer: ScreenPoint,
        avatar: &dyn Avatar,
        frame: DisplayFrame,
    ) {
        EscapeOverlay::new(phase, frame).draw(
            pass,
            self.personal.stage_projection(frame.aspect()),
            batches,
            |target| self.emit_tablet_stage(phase, pointer, avatar, frame.dialog_canvas(), target),
        );
    }
}
