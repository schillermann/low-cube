mod catalog;
mod panel;
mod pulse;
mod rect;
mod state;
#[cfg(test)]
mod tests;

use winit::keyboard::KeyCode;
use acoustics::{AcousticWave, ArcSmeltBurst};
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
use self::catalog::ChamberAtmosphere;
use self::panel::{ArcFurnacePanel, FurnaceClick, FurnaceSession};
use self::pulse::CrucibleArcPulse;
use self::state::{FurnaceBench, FurnaceModalState};

/// Pure-OOP `WorldOverlay` operating placed `ArcFurnace` electric & vacuum smelters (`4` private fields).
pub struct ArcFurnaceOverlay {
    state: FurnaceModalState,
    pulse: CrucibleArcPulse,
    pending_recipes: Vec<u8>,
    frame: DisplayFrame,
}

impl ArcFurnaceOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        state: FurnaceModalState,
        pulse: CrucibleArcPulse,
        pending_recipes: Vec<u8>,
        frame: DisplayFrame,
    ) -> Self {
        Self { state, pulse, pending_recipes, frame }
    }

    pub const fn closed() -> Self {
        Self::new(
            FurnaceModalState::Closed(ScreenPoint::center()),
            CrucibleArcPulse::dormant(),
            Vec::new(),
            DisplayFrame::hd(),
        )
    }

    fn smelt_selected(&mut self, bench: FurnaceBench, avatar: &mut dyn Avatar) {
        let Some((next_manifest, recipe_idx)) =
            bench.selection().recipe().smelt(avatar.snapshot_manifest(), bench.chamber())
        else {
            return;
        };
        avatar.commit_manifest(next_manifest);
        self.pending_recipes.push(recipe_idx);
        self.pulse = CrucibleArcPulse::strike(bench.face());
        ArcSmeltBurst::crucible().thump();
    }
}

impl OverlayGate for ArcFurnaceOverlay {
    fn open(&self) -> bool {
        matches!(self.state, FurnaceModalState::Open(_, _, _))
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
        let Some(face) = avatar
            .sight_cone()
            .gaze(|eye, dir| world.aimed_surface_face(eye, dir))
            .filter(|face| face.medium() == BlockMedium::ArcFurnace)
        else {
            return false;
        };
        let vacuum = world.vacuum_medium_at(face.surface_point(0.0, 0.0, 0.0));
        self.state = self.state.opened(ChamberAtmosphere::from_vacuum(vacuum), face);
        surface.release_cursor();
        true
    }
}

impl OverlayInput for ArcFurnaceOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.state = self.state.closed();
        surface.capture_cursor();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.state = self.state.with_pointer(point);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let FurnaceModalState::Open(bench, cursor, _) = self.state else {
            return;
        };
        let session = FurnaceSession::new(bench.selection(), bench.chamber(), self.pulse.intensity());
        let panel = ArcFurnacePanel::new(
            avatar.snapshot_manifest(),
            session,
            cursor,
            surface.display_frame().dialog_canvas(),
        );
        match panel.resolve_click() {
            FurnaceClick::Select(next) => {
                self.state = self.state.with_selection(bench.selection().select(next));
            }
            FurnaceClick::Smelt => self.smelt_selected(bench, avatar),
            FurnaceClick::Close => {
                self.state = self.state.closed();
                surface.capture_cursor();
            }
            FurnaceClick::Idle => {}
        }
    }

    fn handle_key(&mut self, code: KeyCode, _surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let FurnaceModalState::Open(bench, _, _) = self.state else {
            return;
        };
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.state = self.state.with_selection(bench.selection().step_up());
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.state = self.state.with_selection(bench.selection().step_down());
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                self.smelt_selected(bench, avatar);
            }
            _ => {}
        }
    }
}

impl OverlayStream for ArcFurnaceOverlay {
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool {
        self.open()
    }

    fn sync_viewport(&mut self, frame: DisplayFrame) {
        self.frame = frame;
    }

    fn step(&mut self, dt: f32) {
        self.state = self.state.stepped(dt);
        self.pulse = self.pulse.stepped(dt);
    }
}

impl OverlayWorldSync for ArcFurnaceOverlay {
    fn sync_world(&mut self, _avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        if let FurnaceModalState::Open(bench, _, _) = self.state {
            let vacuum = world.vacuum_medium_at(bench.probe_point());
            self.state = self.state.with_chamber(ChamberAtmosphere::from_vacuum(vacuum));
        }
        for recipe_idx in self.pending_recipes.drain(..) {
            world.note_crafted_recipe(recipe_idx);
        }
    }
}

impl OverlayStage for ArcFurnaceOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        avatar: &dyn Avatar,
        frame: DisplayFrame,
        _backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        self.pulse.draw_in_scene(pass, avatar, frame);
        if let FurnaceModalState::Open(bench, cursor, lift) = self.state {
            let session = FurnaceSession::new(bench.selection(), bench.chamber(), self.pulse.intensity());
            let panel = ArcFurnacePanel::new(avatar.snapshot_manifest(), session, cursor, frame.dialog_canvas());
            TabletStage::human_eye(frame).render(pass, |split| panel.emit(lift, split));
        }
    }

    fn draw_passive(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        self.pulse.draw_in_scene(pass, avatar, frame);
    }

    #[cfg(test)]
    fn emit_active_ui(
        &self,
        avatar: &dyn Avatar,
        target: &mut dyn MeshTarget,
        _backdrop: &mut dyn FnMut(&mut dyn MeshTarget),
    ) {
        self.pulse.emit_world_arc(target);
        if let FurnaceModalState::Open(bench, cursor, lift) = self.state {
            let session = FurnaceSession::new(bench.selection(), bench.chamber(), self.pulse.intensity());
            ArcFurnacePanel::new(avatar.snapshot_manifest(), session, cursor, self.frame.dialog_canvas())
                .emit(lift, target);
        }
    }

    #[cfg(test)]
    fn emit_passive_ui(&self, _avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        self.pulse.emit_world_arc(target);
    }
}
