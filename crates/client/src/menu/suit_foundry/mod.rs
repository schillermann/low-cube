mod catalog;
mod panel;
#[cfg(test)]
mod tests;

use winit::keyboard::KeyCode;
use engine::FramePass;
#[cfg(test)]
use world::MeshTarget;
use world::{BlockMedium, PlanetaryWorld};
use crate::attire::TabletPresentation;
use crate::avatar::Avatar;
use crate::controls::InputTrigger;
use crate::menu::inspection_modal::TabletStage;
use crate::menu::{
    OverlayGate, OverlayInput, OverlayStage, OverlayStream, OverlayWorldSync, ScreenPoint,
};
use crate::surface::{DisplayFrame, PlatformSurface};
pub use self::catalog::FoundryRecipe;
use self::panel::{FoundryClick, SuitFoundryPanel};

const FOUNDRY_LIFT_ORIGIN: f32 = 0.45;

/// Polymorphic open/closed state of `SuitFoundryOverlay` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum FoundryModalState {
    Closed(ScreenPoint),
    Open((usize, f32), ScreenPoint, TabletPresentation),
}

/// Pure-OOP `WorldOverlay` opening the EVA `SuitFoundry` fabrication machine (`2` fields).
pub struct SuitFoundryOverlay {
    state: FoundryModalState,
    frame: DisplayFrame,
}

impl SuitFoundryOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(state: FoundryModalState, frame: DisplayFrame) -> Self {
        Self { state, frame }
    }

    pub const fn closed() -> Self {
        Self::new(FoundryModalState::Closed(ScreenPoint::center()), DisplayFrame::hd())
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

impl OverlayGate for SuitFoundryOverlay {
    fn open(&self) -> bool {
        matches!(self.state, FoundryModalState::Open(_, _, _))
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
            .filter(|face| face.medium() == BlockMedium::SuitFoundry);
        if aimed.is_none() {
            return false;
        }
        let pt = match self.state {
            FoundryModalState::Closed(p) | FoundryModalState::Open(_, p, _) => p,
        };
        self.state = FoundryModalState::Open((0, 0.3), pt, TabletPresentation::new(FOUNDRY_LIFT_ORIGIN));
        surface.release_cursor();
        true
    }
}

impl OverlayInput for SuitFoundryOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.close_foundry();
        surface.capture_cursor();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.state = match self.state {
            FoundryModalState::Closed(_) => FoundryModalState::Closed(point),
            FoundryModalState::Open(cs, _, lift) => FoundryModalState::Open(cs, point, lift),
        };
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let FoundryModalState::Open((idx, spin), cursor, lift) = self.state else {
            return;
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
    }

    fn handle_key(&mut self, code: KeyCode, _surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let FoundryModalState::Open((idx, spin), cursor, lift) = self.state else {
            return;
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
    }
}

impl OverlayStream for SuitFoundryOverlay {
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool {
        self.open()
    }

    fn sync_viewport(&mut self, frame: DisplayFrame) {
        self.frame = frame;
    }

    fn step(&mut self, dt: f32) {
        if let FoundryModalState::Open((idx, spin), cursor, lift) = self.state {
            let next_spin = (spin + dt * 0.72).rem_euclid(core::f32::consts::TAU);
            self.state = FoundryModalState::Open((idx, next_spin), cursor, lift.step_toward(true, dt));
        }
    }
}

impl OverlayWorldSync for SuitFoundryOverlay {}

impl OverlayStage for SuitFoundryOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        avatar: &dyn Avatar,
        frame: DisplayFrame,
        _backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        if let FoundryModalState::Open(cs, cursor, lift) = self.state {
            let panel = SuitFoundryPanel::new(avatar.snapshot_manifest(), cs, cursor, frame.dialog_canvas());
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
        if let FoundryModalState::Open(cs, cursor, lift) = self.state {
            SuitFoundryPanel::new(avatar.snapshot_manifest(), cs, cursor, self.frame.dialog_canvas())
                .emit(lift, target);
        }
    }
}
