mod catalog;
mod panel;
#[cfg(test)]
mod tests;

use winit::keyboard::KeyCode;
use engine::FramePass;
use world::{BlockMedium, MeshTarget, PlanetaryWorld};
use crate::attire::TabletPresentation;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::menu::inspection_modal::TabletStage;
use crate::menu::{ModalDirective, PortalInvite, ScreenPoint, SessionModal};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
pub use self::catalog::FoundryRecipe;
use self::panel::{FoundryClick, SuitFoundryPanel};

const FOUNDRY_LIFT_ORIGIN: f32 = 0.45;

/// Polymorphic open/closed state of `SuitFoundryModal` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum FoundryModalState {
    Closed(ScreenPoint),
    Open((usize, f32), ScreenPoint, TabletPresentation),
}

/// Pure-OOP `SessionModal` decorator opening the EVA `SuitFoundry` fabrication machine (`3` fields).
pub struct SuitFoundryModal<M> {
    origin: M,
    state: FoundryModalState,
    frame: DisplayFrame,
}

impl<M> SuitFoundryModal<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: M, state: FoundryModalState, frame: DisplayFrame) -> Self {
        Self { origin, state, frame }
    }

    pub const fn wrapping(origin: M) -> Self {
        Self::new(origin, FoundryModalState::Closed(ScreenPoint::center()), DisplayFrame::hd())
    }

    fn foundry_open(&self) -> bool {
        matches!(self.state, FoundryModalState::Open(_, _, _))
    }

    fn close_foundry(&mut self) {
        let pt = match self.state {
            FoundryModalState::Closed(p) | FoundryModalState::Open(_, p, _) => p,
        };
        self.state = FoundryModalState::Closed(pt);
    }

    fn fabricate_selected(&self, cursor: usize, avatar: &mut dyn Avatar) -> bool {
        let recipe = FoundryRecipe::CATALOG[cursor % FoundryRecipe::CATALOG.len()];
        let Some(next_manifest) = recipe.fabricate(avatar.snapshot_manifest()) else {
            return false;
        };
        avatar.commit_manifest(next_manifest);
        true
    }
}

impl<M: SessionModal> SessionModal for SuitFoundryModal<M> {
    fn open(&self) -> bool { self.foundry_open() || self.origin.open() }

    #[cfg(test)]
    fn dialing_active(&self) -> bool { self.origin.dialing_active() }

    fn toggle_gameplay_trigger(
        &mut self,
        trigger: InputTrigger,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        self.origin.toggle_gameplay_trigger(trigger, surface, avatar, world)
    }

    fn interact_hand(
        &mut self,
        side: f32,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        if self.origin.open()
            || self.foundry_open()
            || avatar.satchel_open()
            || avatar.helm_occupied()
            || !crate::multi_tool::GripManifest::new(avatar.snapshot_manifest()).palm_free_on_side(side)
        {
            return self.origin.interact_hand(side, surface, avatar, world);
        }
        let aimed = avatar
            .sight_cone()
            .gaze(|eye, dir| world.aimed_surface_face(eye, dir))
            .filter(|face| face.medium() == BlockMedium::SuitFoundry);
        if aimed.is_none() {
            return self.origin.interact_hand(side, surface, avatar, world);
        }
        let pt = match self.state {
            FoundryModalState::Closed(p) | FoundryModalState::Open(_, p, _) => p,
        };
        self.state = FoundryModalState::Open((0, 0.3), pt, TabletPresentation::new(FOUNDRY_LIFT_ORIGIN));
        surface.release_cursor();
        true
    }

    fn sync_world_chart(&mut self, avatar: &dyn Avatar, world: &dyn PlanetaryWorld) {
        self.origin.sync_world_chart(avatar, world);
    }

    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        if self.foundry_open() {
            self.close_foundry();
            surface.capture_cursor();
            return ModalDirective::ContinueSession;
        }
        self.origin.toggle_escape(surface)
    }

    fn focus_regained(&mut self) -> ModalDirective { self.origin.focus_regained() }

    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        self.frame = frame;
        self.origin.sync_viewport(frame, fullscreen, ui_scale);
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.state = match self.state {
            FoundryModalState::Closed(_) => FoundryModalState::Closed(point),
            FoundryModalState::Open(cs, _, lift) => FoundryModalState::Open(cs, point, lift),
        };
        self.origin.move_cursor(point);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        let FoundryModalState::Open((idx, spin), cursor, lift) = self.state else {
            return self.origin.press_mouse(surface, avatar);
        };
        let panel = SuitFoundryPanel::new(
            avatar.snapshot_manifest(),
            (idx, spin),
            cursor,
            surface.display_frame().dialog_canvas(),
        );
        match panel.resolve_click() {
            FoundryClick::Select(next) => {
                self.state = FoundryModalState::Open((next, spin), cursor, lift);
            }
            FoundryClick::Craft => {
                let _ = self.fabricate_selected(idx, avatar);
            }
            FoundryClick::Close => {
                self.close_foundry();
                surface.capture_cursor();
            }
            FoundryClick::Idle => {}
        }
        ModalDirective::ContinueSession
    }

    fn release_mouse(&mut self) { self.origin.release_mouse(); }
    fn accepts_text(&self) -> bool { !self.foundry_open() && self.origin.accepts_text() }

    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective {
        let FoundryModalState::Open((idx, spin), cursor, lift) = self.state else {
            return self.origin.handle_key(code, ctrl_held, surface, avatar);
        };
        let total = FoundryRecipe::CATALOG.len();
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                let next = (idx + total - 1) % total;
                self.state = FoundryModalState::Open((next, spin), cursor, lift);
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                let next = (idx + 1) % total;
                self.state = FoundryModalState::Open((next, spin), cursor, lift);
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                let _ = self.fabricate_selected(idx, avatar);
            }
            _ => {}
        }
        ModalDirective::ContinueSession
    }

    fn handle_text(&mut self, text: &str) {
        if !self.foundry_open() { self.origin.handle_text(text); }
    }

    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        if self.foundry_open() { true } else { self.origin.handle_trigger(trigger, avatar) }
    }

    fn sync_controls(&self, controls: &mut dyn KeyboardControls) { self.origin.sync_controls(controls); }
    fn announce_portal(&mut self, invite: PortalInvite) { self.origin.announce_portal(invite); }
    fn announce_auto_punch(&mut self) { self.origin.announce_auto_punch(); }
    fn announce_punch_code(&mut self, punch_code: String) { self.origin.announce_punch_code(punch_code); }
    fn complete_join(&mut self, surface: &dyn PlatformSurface) { self.origin.complete_join(surface); }
    fn report_join_failure(&mut self) { self.origin.report_join_failure(); }

    fn step(&mut self, dt: f32) {
        if let FoundryModalState::Open((idx, spin), cursor, lift) = self.state {
            let next_spin = (spin + dt * 0.72).rem_euclid(core::f32::consts::TAU);
            self.state = FoundryModalState::Open((idx, next_spin), cursor, lift.step_toward(true, dt));
        }
        self.origin.step(dt);
    }

    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        if let FoundryModalState::Open(cs, cursor, lift) = self.state {
            SuitFoundryPanel::new(avatar.snapshot_manifest(), cs, cursor, self.frame.dialog_canvas())
                .emit(lift, target);
            return;
        }
        self.origin.emit_ui(avatar, target);
    }

    fn emit_studio(&self, target: &mut dyn MeshTarget) {
        if !self.foundry_open() { self.origin.emit_studio(target); }
    }

    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        if let FoundryModalState::Open(cs, cursor, lift) = self.state {
            let panel = SuitFoundryPanel::new(avatar.snapshot_manifest(), cs, cursor, frame.dialog_canvas());
            TabletStage::human_eye(frame).render(pass, |split| panel.emit(lift, split));
            return;
        }
        self.origin.draw_layer(pass, avatar, frame);
    }
}
