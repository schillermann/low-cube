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
#[cfg(test)]
use world::MeshTarget;
use world::PlanetaryWorld;
use crate::attire::TabletPresentation;
use crate::avatar::Avatar;
use crate::controls::InputTrigger;
use crate::menu::inspection_modal::TabletStage;
use crate::menu::{
    OverlayGate, OverlayInput, OverlayStage, OverlayStream, OverlayWorldSync, ScreenPoint,
};
use crate::surface::{DisplayFrame, PlatformSurface};
pub use self::bay::{CargoAnchor, OpenStorage, StorageKind};
pub use self::ledger::{CargoLedger, DiskCargoLedger};
use self::panel::CargoPodPanel;
use self::transfer::{CargoExchange, CargoTransferAction, TabletFocus};

const CARGO_LIFT_ORIGIN: f32 = 0.45;

/// Polymorphic open/closed state of `CargoPodOverlay` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum CargoModalState {
    Closed(ScreenPoint),
    Open(OpenStorage, TabletFocus, ScreenPoint, TabletPresentation),
}

/// Pure-OOP `WorldOverlay` managing Expanse `CargoPod` and `CabinCabinet` transfers (`3` fields).
pub struct CargoPodOverlay {
    ledger: Box<dyn CargoLedger>,
    state: CargoModalState,
    frame: DisplayFrame,
}

impl CargoPodOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(ledger: Box<dyn CargoLedger>, state: CargoModalState, frame: DisplayFrame) -> Self {
        Self { ledger, state, frame }
    }

    pub fn with_ledger(ledger: Box<dyn CargoLedger>) -> Self {
        Self::new(ledger, CargoModalState::Closed(ScreenPoint::center()), DisplayFrame::hd())
    }

    pub fn at_path(path: PathBuf) -> Self {
        Self::with_ledger(Box::new(DiskCargoLedger::at_path(path)))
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

impl OverlayGate for CargoPodOverlay {
    fn open(&self) -> bool {
        matches!(self.state, CargoModalState::Open(_, _, _, _))
    }

    fn interact_hand(
        &mut self,
        side: f32,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        if self.open()
            || avatar.satchel_open()
            || avatar.helm_occupied()
            || !crate::multi_tool::GripManifest::new(avatar.snapshot_manifest()).palm_free_on_side(side)
        {
            return false;
        }
        let aimed = avatar
            .sight_cone()
            .gaze(|eye, dir| world.aimed_surface_face(eye, dir))
            .and_then(|f| StorageKind::from_medium(f.medium()).map(|k| (f, k)));
        let Some((face, kind)) = aimed else {
            return false;
        };
        let pt = match self.state {
            CargoModalState::Closed(p) | CargoModalState::Open(_, _, p, _) => p,
        };
        let bay = OpenStorage::new(CargoAnchor::resolve_in_world(face, world), kind);
        self.state = CargoModalState::Open(bay, TabletFocus::initial(), pt, TabletPresentation::new(CARGO_LIFT_ORIGIN));
        surface.release_cursor();
        true
    }
}

impl OverlayInput for CargoPodOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.close_pod();
        surface.capture_cursor();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.state = match self.state {
            CargoModalState::Closed(_) => CargoModalState::Closed(point),
            CargoModalState::Open(bay, focus, _, lift) => CargoModalState::Open(bay, focus, point, lift),
        };
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let CargoModalState::Open(bay, focus, cursor, _) = self.state else {
            return;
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
    }

    fn handle_key(&mut self, code: KeyCode, _surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let CargoModalState::Open(bay, focus, cursor, lift) = self.state else {
            return;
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
    }
}

impl OverlayStream for CargoPodOverlay {
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool {
        self.open()
    }

    fn sync_viewport(&mut self, frame: DisplayFrame) {
        self.frame = frame;
    }

    fn step(&mut self, dt: f32) {
        if let CargoModalState::Open(bay, focus, cursor, lift) = self.state {
            self.state = CargoModalState::Open(bay, focus, cursor, lift.step_toward(true, dt));
        }
    }
}

impl OverlayWorldSync for CargoPodOverlay {}

impl OverlayStage for CargoPodOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        avatar: &dyn Avatar,
        frame: DisplayFrame,
        _backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        if let CargoModalState::Open(bay, focus, cursor, lift) = self.state {
            let panel = CargoPodPanel::new(
                avatar.snapshot_manifest(),
                self.ledger.load_pod(bay.anchor()),
                (bay.kind(), focus),
                (cursor, frame.dialog_canvas()),
            );
            TabletStage::human_eye(frame).render(pass, |split| panel.emit(lift, split));
        }
    }

    #[cfg(test)]
    fn emit_active_ui(
        &self,
        avatar: &dyn Avatar,
        target: &mut dyn MeshTarget,
        _backdrop: &mut dyn FnMut(&mut dyn MeshTarget),
    ) {
        if let CargoModalState::Open(bay, focus, cursor, lift) = self.state {
            CargoPodPanel::new(
                avatar.snapshot_manifest(),
                self.ledger.load_pod(bay.anchor()),
                (bay.kind(), focus),
                (cursor, self.frame.dialog_canvas()),
            )
            .emit(lift, target);
        }
    }
}
