mod ledger;
mod panel;
mod transfer;

use std::path::PathBuf;
use glam::Vec3;
use winit::keyboard::KeyCode;
use engine::{BlendPassMode, FramePass, QuadBatch};
use world::{BlockMedium, MeshTarget, PlanetaryWorld};
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::menu::{ModalDirective, PortalInvite, ScreenPoint, SessionModal};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
pub use self::ledger::{CargoAnchor, CargoLedger, DiskCargoLedger};
use self::panel::CargoPodPanel;
use self::transfer::{CargoExchange, CargoTransferAction, TabletFocus};

/// Polymorphic open/closed state of `CargoPodModal` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum CargoModalState {
    Closed(ScreenPoint),
    Open(CargoAnchor, TabletFocus, ScreenPoint),
}

/// Pure-OOP `SessionModal` decorator managing Expanse `CargoPod` handheld-tablet transfers (`3` fields).
pub struct CargoPodModal<M> {
    origin: M,
    ledger: Box<dyn CargoLedger>,
    state: CargoModalState,
}

impl<M> CargoPodModal<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        origin: M,
        ledger: Box<dyn CargoLedger>,
        state: CargoModalState,
    ) -> Self {
        Self { origin, ledger, state }
    }

    pub fn with_ledger(
        origin: M,
        ledger: Box<dyn CargoLedger>,
    ) -> Self {
        Self::new(origin, ledger, CargoModalState::Closed(ScreenPoint::center()))
    }

    pub fn at_path(origin: M, path: PathBuf) -> Self {
        Self::with_ledger(origin, Box::new(DiskCargoLedger::at_path(path)))
    }

    fn pod_open(&self) -> bool {
        matches!(self.state, CargoModalState::Open(_, _, _))
    }

    fn close_pod(&mut self) {
        let pt = match self.state {
            CargoModalState::Closed(p) | CargoModalState::Open(_, _, p) => p,
        };
        self.state = CargoModalState::Closed(pt);
    }

    fn apply_transfer(
        &mut self,
        anchor: CargoAnchor,
        action: CargoTransferAction,
        avatar: &mut dyn Avatar,
    ) -> bool {
        let exchange = CargoExchange::new(avatar.snapshot_manifest(), self.ledger.load_pod(anchor));
        let (next_sat, next_pod, close) = exchange.applied(action);
        if !close && action != CargoTransferAction::Idle {
            avatar.commit_manifest(next_sat);
            self.ledger.save_pod(anchor, &next_pod);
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
            .filter(|face| face.medium() == BlockMedium::CargoPod);
        let Some(face) = aimed else {
            return self.origin.interact_hand(side, surface, avatar, world);
        };
        let pt = match self.state {
            CargoModalState::Closed(p) | CargoModalState::Open(_, _, p) => p,
        };
        self.state = CargoModalState::Open(CargoAnchor::from_aimed(face), TabletFocus::initial(), pt);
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
        self.origin.sync_viewport(frame, fullscreen, ui_scale);
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.state = match self.state {
            CargoModalState::Closed(_) => CargoModalState::Closed(point),
            CargoModalState::Open(anchor, focus, _) => CargoModalState::Open(anchor, focus, point),
        };
        self.origin.move_cursor(point);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        let CargoModalState::Open(anchor, focus, cursor) = self.state else {
            return self.origin.press_mouse(surface, avatar);
        };
        let panel = CargoPodPanel::new(
            avatar.snapshot_manifest(),
            self.ledger.load_pod(anchor),
            focus,
            (cursor, surface.viewport_aspect()),
        );
        let action = panel.resolve_click();
        if self.apply_transfer(anchor, action, avatar) {
            self.close_pod();
            surface.capture_cursor();
        }
        ModalDirective::ContinueSession
    }

    fn release_mouse(&mut self) { self.origin.release_mouse(); }

    fn handle_key(&mut self, code: KeyCode, ctrl_held: bool, avatar: &mut dyn Avatar) -> ModalDirective {
        let CargoModalState::Open(anchor, focus, cursor) = self.state else {
            return self.origin.handle_key(code, ctrl_held, avatar);
        };
        let panel = CargoPodPanel::new(
            avatar.snapshot_manifest(),
            self.ledger.load_pod(anchor),
            focus,
            (cursor, 16.0 / 9.0),
        );
        match code {
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                self.state = CargoModalState::Open(anchor, focus.switched_column(false), cursor);
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                self.state = CargoModalState::Open(anchor, focus.switched_column(true), cursor);
            }
            KeyCode::KeyW | KeyCode::ArrowUp => {
                let next = focus.stepped_row(-1, panel.active_column_len());
                self.state = CargoModalState::Open(anchor, next, cursor);
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                let next = focus.stepped_row(1, panel.active_column_len());
                self.state = CargoModalState::Open(anchor, next, cursor);
            }
            KeyCode::Enter | KeyCode::Space => {
                let _ = self.apply_transfer(anchor, panel.confirm_selected(), avatar);
            }
            KeyCode::Digit1 => {
                let _ = self.apply_transfer(anchor, CargoTransferAction::StowCargo, avatar);
            }
            KeyCode::Digit2 => {
                let _ = self.apply_transfer(anchor, CargoTransferAction::StowAll, avatar);
            }
            KeyCode::Digit3 => {
                let _ = self.apply_transfer(anchor, CargoTransferAction::TakeAll, avatar);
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
    fn step(&mut self, dt: f32) { self.origin.step(dt); }

    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        if let CargoModalState::Open(anchor, focus, cursor) = self.state {
            CargoPodPanel::new(
                avatar.snapshot_manifest(),
                self.ledger.load_pod(anchor),
                focus,
                (cursor, 16.0 / 9.0),
            )
            .emit(target);
            return;
        }
        self.origin.emit_ui(avatar, target);
    }

    fn emit_studio(&self, target: &mut dyn MeshTarget) {
        if !self.pod_open() { self.origin.emit_studio(target); }
    }

    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, aspect: f32) {
        if let CargoModalState::Open(anchor, focus, cursor) = self.state {
            let mut ui_batch = QuadBatch::with_quad_capacity(2_048);
            CargoPodPanel::new(
                avatar.snapshot_manifest(),
                self.ledger.load_pod(anchor),
                focus,
                (cursor, aspect),
            )
            .emit(&mut ui_batch);
            pass.select_blend(BlendPassMode::OverlayHud);
            pass.bind_camera(CargoPodPanel::projection(aspect), Vec3::Z);
            pass.stream_quads(&ui_batch);
            pass.select_blend(BlendPassMode::OpaqueDepth);
            return;
        }
        self.origin.draw_layer(pass, avatar, aspect);
    }
}
