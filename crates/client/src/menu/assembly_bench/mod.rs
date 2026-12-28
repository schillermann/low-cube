mod catalog;
mod panel;
mod state;
#[cfg(test)]
mod tests;

use acoustics::{AcousticWave, MagClampClonk};
use winit::keyboard::KeyCode;
use engine::FramePass;
#[cfg(test)]
use world::MeshTarget;
use world::{BlockMedium, PlanetaryWorld};
use crate::avatar::Avatar;
use crate::controls::InputTrigger;
use crate::menu::inspection_modal::TabletStage;
use crate::menu::{
    OverlayGate, OverlayInput, OverlayStage, OverlayStream, OverlayWorldSync, ScreenPoint,
};
use crate::surface::{DisplayFrame, PlatformSurface};
use self::catalog::ShopSelection;
use self::panel::AssemblyBenchPanel;
use self::state::{ShopClick, ShopModalState};

/// Pure-OOP `WorldOverlay` opening the stationary `AssemblyBench` Machine Shop (`3` private fields).
pub struct AssemblyBenchOverlay {
    state: ShopModalState,
    frame: DisplayFrame,
    pending_recipes: Vec<u8>,
}

impl AssemblyBenchOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(state: ShopModalState, frame: DisplayFrame, pending_recipes: Vec<u8>) -> Self {
        Self { state, frame, pending_recipes }
    }

    pub const fn closed() -> Self {
        Self::new(ShopModalState::Closed(ScreenPoint::center()), DisplayFrame::hd(), Vec::new())
    }

    fn fabricate_selected(&mut self, selection: ShopSelection, avatar: &mut dyn Avatar) {
        let recipe = selection.recipe();
        if let Some(next_manifest) = recipe.fabricate(avatar.snapshot_manifest()) {
            avatar.commit_manifest(next_manifest);
            self.pending_recipes.push(recipe.recipe_idx());
            MagClampClonk::hull_lock().thump();
        }
    }
}

impl OverlayGate for AssemblyBenchOverlay {
    fn open(&self) -> bool {
        matches!(self.state, ShopModalState::Open(_, _, _))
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
            .filter(|face| face.medium() == BlockMedium::AssemblyBench);
        if aimed.is_none() {
            return false;
        }
        self.state = self.state.opened();
        surface.release_cursor();
        true
    }
}

impl OverlayInput for AssemblyBenchOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.state = self.state.closed();
        surface.capture_cursor();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.state = self.state.with_pointer(point);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let ShopModalState::Open(sel, cursor, _) = self.state else {
            return;
        };
        let panel = AssemblyBenchPanel::new(
            avatar.snapshot_manifest(),
            sel,
            cursor,
            surface.display_frame().dialog_canvas(),
        );
        match panel.resolve_click() {
            ShopClick::Tab(cat) => {
                self.state = self.state.with_selection(sel.with_category(cat));
            }
            ShopClick::Select(idx) => {
                self.state = self.state.with_selection(sel.select_row(idx));
            }
            ShopClick::Fabricate => self.fabricate_selected(sel, avatar),
            ShopClick::Close => {
                self.state = self.state.closed();
                surface.capture_cursor();
            }
            ShopClick::Idle => {}
        }
    }

    fn handle_key(&mut self, code: KeyCode, _surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let ShopModalState::Open(sel, _, _) = self.state else {
            return;
        };
        match code {
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                self.state = self.state.with_selection(sel.with_category(sel.category().prev()));
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                self.state = self.state.with_selection(sel.with_category(sel.category().next()));
            }
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.state = self.state.with_selection(sel.step_up());
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.state = self.state.with_selection(sel.step_down());
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                self.fabricate_selected(sel, avatar);
            }
            _ => {}
        }
    }
}

impl OverlayStream for AssemblyBenchOverlay {
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool {
        self.open()
    }

    fn sync_viewport(&mut self, frame: DisplayFrame) {
        self.frame = frame;
    }

    fn step(&mut self, dt: f32) {
        self.state = self.state.stepped(dt);
    }
}

impl OverlayWorldSync for AssemblyBenchOverlay {
    fn sync_world(&mut self, _avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        for recipe_idx in self.pending_recipes.drain(..) {
            world.note_crafted_recipe(recipe_idx);
        }
    }
}

impl OverlayStage for AssemblyBenchOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        avatar: &dyn Avatar,
        frame: DisplayFrame,
        _backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        if let ShopModalState::Open(sel, cursor, lift) = self.state {
            let panel = AssemblyBenchPanel::new(avatar.snapshot_manifest(), sel, cursor, frame.dialog_canvas());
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
        if let ShopModalState::Open(sel, cursor, lift) = self.state {
            AssemblyBenchPanel::new(avatar.snapshot_manifest(), sel, cursor, self.frame.dialog_canvas())
                .emit(lift, target);
        }
    }
}
