mod bay;
mod ledger;
mod panel;
mod slabs;
#[cfg(test)]
mod tests;
mod transfer;

use std::path::PathBuf;
use winit::keyboard::KeyCode;
use engine::FramePass;
use world::{MeshTarget, PlanetaryWorld};
use crate::attire::TabletPresentation;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::menu::inspection_modal::TabletStage;
use crate::menu::{ModalDirective, PortalInvite, ScreenPoint, SessionModal};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
pub use self::bay::{CargoAnchor, OpenStorage, StorageKind};
pub use self::ledger::{CargoLedger, DiskCargoLedger};
use self::panel::CargoPodPanel;
use self::transfer::{CargoExchange, CargoTransferAction, TabletFocus};

const CARGO_LIFT_ORIGIN: f32 = 0.45;

/// Polymorphic open/closed state of `CargoPodModal` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum CargoModalState {
    Closed(ScreenPoint),
    Open(OpenStorage, TabletFocus, ScreenPoint, TabletPresentation),
}

/// Pure-OOP `SessionModal` decorator managing Expanse `CargoPod` and `CabinCabinet` transfers (`4` fields).
pub struct CargoPodModal<M> {
    origin: M,
    ledger: Box<dyn CargoLedger>,
    state: CargoModalState,
    frame: DisplayFrame,
}

impl<M> CargoPodModal<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        origin: M,
        ledger: Box<dyn CargoLedger>,
        state: CargoModalState,
        frame: DisplayFrame,
    ) -> Self {
        Self { origin, ledger, state, frame }
    }

    pub fn with_ledger(origin: M, ledger: Box<dyn CargoLedger>) -> Self {
        Self::new(origin, ledger, CargoModalState::Closed(ScreenPoint::center()), DisplayFrame::hd())
    }

    pub fn at_path(origin: M, path: PathBuf) -> Self {
        Self::with_ledger(origin, Box::new(DiskCargoLedger::at_path(path)))
    }

    fn pod_open(&self) -> bool {
        matches!(self.state, CargoModalState::Open(_, _, _, _))
    }

    fn close_pod(&mut self) {
        let pt = match self.state {
            CargoModalState::Closed(p) | CargoModalState::Open(_, _, p, _) => p,
        };
        self.state = CargoModalState::Closed(pt);
    }

    fn apply_transfer(
        &mut self,
        bay: OpenStorage,
        action: CargoTransferAction,
        avatar: &mut dyn Avatar,
    ) -> bool {
        let exchange = CargoExchange::new(
            avatar.snapshot_manifest(),
            self.ledger.load_pod(bay.anchor()),
            bay.kind(),
        );
        let (next_sat, next_pod, close) = exchange.applied(action);
        if !close && action != CargoTransferAction::Idle {
            avatar.commit_manifest(next_sat);
            self.ledger.save_pod(bay.anchor(), &next_pod);
        }
        close
    }
}

impl<M: SessionModal> SessionModal for CargoPodModal<M> {
    fn open(&self) -> bool { self.pod_open() || self.origin.open() }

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
            || self.pod_open()
            || avatar.satchel_open()
            || avatar.helm_occupied()
            || !crate::multi_tool::GripManifest::new(avatar.snapshot_manifest()).palm_free_on_side(side)
        {
            return self.origin.interact_hand(side, surface, avatar, world);
        }
        let aimed = avatar
            .sight_cone()
            .gaze(|eye, dir| world.aimed_surface_face(eye, dir))
            .and_then(|f| StorageKind::from_medium(f.medium()).map(|k| (f, k)));
        let Some((face, kind)) = aimed else {
            return self.origin.interact_hand(side, surface, avatar, world);
        };
        let pt = match self.state {
            CargoModalState::Closed(p) | CargoModalState::Open(_, _, p, _) => p,
        };
        let bay = OpenStorage::new(CargoAnchor::resolve_in_world(face, world), kind);
        self.state = CargoModalState::Open(bay, TabletFocus::initial(), pt, TabletPresentation::new(CARGO_LIFT_ORIGIN));
        surface.release_cursor();
        true
    }

    fn sync_world_chart(&mut self, avatar: &dyn Avatar, world: &dyn PlanetaryWorld) {
        self.origin.sync_world_chart(avatar, world);
    }

    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        if self.pod_open() {
            self.close_pod();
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
            CargoModalState::Closed(_) => CargoModalState::Closed(point),
            CargoModalState::Open(bay, focus, _, lift) => CargoModalState::Open(bay, focus, point, lift),
        };
        self.origin.move_cursor(point);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        let CargoModalState::Open(bay, focus, cursor, _) = self.state else {
            return self.origin.press_mouse(surface, avatar);
        };
        let panel = CargoPodPanel::new(
            avatar.snapshot_manifest(),
            self.ledger.load_pod(bay.anchor()),
            (bay.kind(), focus),
            (cursor, surface.display_frame().dialog_canvas()),
        );
        let action = panel.resolve_click();
        if self.apply_transfer(bay, action, avatar) {
            self.close_pod();
            surface.capture_cursor();
        }
        ModalDirective::ContinueSession
    }

    fn release_mouse(&mut self) { self.origin.release_mouse(); }

    fn accepts_text(&self) -> bool {
        !self.pod_open() && self.origin.accepts_text()
    }

    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective {
        let CargoModalState::Open(bay, focus, cursor, lift) = self.state else {
            return self.origin.handle_key(code, ctrl_held, surface, avatar);
        };
        let panel = CargoPodPanel::new(
            avatar.snapshot_manifest(),
            self.ledger.load_pod(bay.anchor()),
            (bay.kind(), focus),
            (cursor, self.frame.dialog_canvas()),
        );
        match code {
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                self.state = CargoModalState::Open(bay, focus.switched_column(false), cursor, lift);
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                self.state = CargoModalState::Open(bay, focus.switched_column(true), cursor, lift);
            }
            KeyCode::KeyW | KeyCode::ArrowUp => {
                let next = focus.stepped_row(-1, panel.active_column_len());
                self.state = CargoModalState::Open(bay, next, cursor, lift);
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                let next = focus.stepped_row(1, panel.active_column_len());
                self.state = CargoModalState::Open(bay, next, cursor, lift);
            }
            KeyCode::Enter | KeyCode::Space => {
                let _ = self.apply_transfer(bay, panel.confirm_selected(), avatar);
            }
            KeyCode::Digit1 | KeyCode::Numpad1 => {
                let _ = self.apply_transfer(bay, CargoTransferAction::StowCargo, avatar);
            }
            KeyCode::Digit2 | KeyCode::Numpad2 => {
                let _ = self.apply_transfer(bay, CargoTransferAction::StowAll, avatar);
            }
            KeyCode::Digit3 | KeyCode::Numpad3 => {
                let _ = self.apply_transfer(bay, CargoTransferAction::TakeAll, avatar);
            }
            _ => {}
        }
        ModalDirective::ContinueSession
    }

    fn handle_text(&mut self, text: &str) {
        if !self.pod_open() { self.origin.handle_text(text); }
    }

    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        if self.pod_open() { true } else { self.origin.handle_trigger(trigger, avatar) }
    }

    fn sync_controls(&self, controls: &mut dyn KeyboardControls) { self.origin.sync_controls(controls); }
    fn announce_portal(&mut self, invite: PortalInvite) { self.origin.announce_portal(invite); }
    fn announce_auto_punch(&mut self) { self.origin.announce_auto_punch(); }
    fn announce_punch_code(&mut self, punch_code: String) { self.origin.announce_punch_code(punch_code); }
    fn complete_join(&mut self, surface: &dyn PlatformSurface) { self.origin.complete_join(surface); }
    fn report_join_failure(&mut self) { self.origin.report_join_failure(); }
    fn step(&mut self, dt: f32) {
        if let CargoModalState::Open(bay, focus, cursor, lift) = self.state {
            self.state = CargoModalState::Open(bay, focus, cursor, lift.step_toward(true, dt));
        }
        self.origin.step(dt);
    }

    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        if let CargoModalState::Open(bay, focus, cursor, lift) = self.state {
            CargoPodPanel::new(
                avatar.snapshot_manifest(),
                self.ledger.load_pod(bay.anchor()),
                (bay.kind(), focus),
                (cursor, self.frame.dialog_canvas()),
            )
            .emit(lift, target);
            return;
        }
        self.origin.emit_ui(avatar, target);
    }

    fn emit_studio(&self, target: &mut dyn MeshTarget) {
        if !self.pod_open() { self.origin.emit_studio(target); }
    }

    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        if let CargoModalState::Open(bay, focus, cursor, lift) = self.state {
            let panel = CargoPodPanel::new(
                avatar.snapshot_manifest(),
                self.ledger.load_pod(bay.anchor()),
                (bay.kind(), focus),
                (cursor, frame.dialog_canvas()),
            );
            TabletStage::human_eye(frame).render(pass, |split| panel.emit(lift, split));
            return;
        }
        self.origin.draw_layer(pass, avatar, frame);
    }
}
