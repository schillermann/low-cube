mod catalog;
mod livery;
mod panel;
#[cfg(test)]
mod tests;

use acoustics::{AcousticWave, CartridgeVentHiss};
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
use self::catalog::VialSelection;
use self::livery::{DockedLiveryBay, LiverySweep};
use self::panel::{ChromaClick, ChromaSynthPanel};

const CHROMA_LIFT_ORIGIN: f32 = 0.45;

/// Polymorphic open/closed state of `ChromaSynthOverlay` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum ChromaModalState {
    Closed(ScreenPoint),
    Open(VialSelection, DockedLiveryBay, ScreenPoint, TabletPresentation),
}

impl ChromaModalState {
    const fn pointer(self) -> ScreenPoint {
        match self {
            Self::Closed(pt) | Self::Open(_, _, pt, _) => pt,
        }
    }

    const fn closed(self) -> Self { Self::Closed(self.pointer()) }

    const fn opened(self, bay: DockedLiveryBay) -> Self {
        Self::Open(VialSelection::initial(), bay, self.pointer(), TabletPresentation::new(CHROMA_LIFT_ORIGIN))
    }

    const fn with_pointer(self, point: ScreenPoint) -> Self {
        match self {
            Self::Closed(_) => Self::Closed(point),
            Self::Open(sel, bay, _, lift) => Self::Open(sel, bay, point, lift),
        }
    }

    const fn with_selection(self, selection: VialSelection) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(_, bay, pt, lift) => Self::Open(selection, bay, pt, lift),
        }
    }

    const fn with_bay(self, bay: DockedLiveryBay) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(sel, _, pt, lift) => Self::Open(sel, bay, pt, lift),
        }
    }

    fn stepped(self, dt: f32) -> Self {
        match self {
            Self::Closed(pt) => Self::Closed(pt),
            Self::Open(sel, bay, pt, lift) => Self::Open(sel.advanced(dt), bay, pt, lift.step_toward(true, dt)),
        }
    }
}

/// Pure-OOP `WorldOverlay` opening the 5-cartridge `ChromaSynth` pigment machine & docked shipyard livery sprayer (`3` fields).
pub struct ChromaSynthOverlay {
    state: ChromaModalState,
    frame: DisplayFrame,
    sweep: LiverySweep,
}

impl ChromaSynthOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(state: ChromaModalState, frame: DisplayFrame, sweep: LiverySweep) -> Self {
        Self { state, frame, sweep }
    }

    pub const fn closed() -> Self {
        Self::new(
            ChromaModalState::Closed(ScreenPoint::center()),
            DisplayFrame::hd(),
            LiverySweep::idle(),
        )
    }

    fn synthesize_selected(&self, selection: VialSelection, avatar: &mut dyn Avatar) {
        if let Some(next_manifest) = selection.recipe().synthesize(avatar.snapshot_manifest()) {
            avatar.commit_manifest(next_manifest);
            CartridgeVentHiss::eject().thump();
        }
    }

    fn spray_docked_hull(&mut self, bay: DockedLiveryBay, avatar: &mut dyn Avatar) {
        let DockedLiveryBay::Linked { mast_world, paintable_parts, selected } = bay else {
            return;
        };
        if let Some(next_manifest) = selected.consume_pigment(paintable_parts, avatar.snapshot_manifest()) {
            avatar.commit_manifest(next_manifest);
            self.sweep = LiverySweep::Queued {
                mast_world,
                coat: selected.coat(),
                tint: selected.swatch_rgb(),
            };
            CartridgeVentHiss::eject().thump();
        }
    }
}

impl OverlayGate for ChromaSynthOverlay {
    fn open(&self) -> bool {
        matches!(self.state, ChromaModalState::Open(_, _, _, _))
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
            .filter(|face| face.medium() == BlockMedium::ChromaSynth)
        else {
            return false;
        };
        let bay = DockedLiveryBay::probe(face.surface_point(0.0, 0.0, 0.0), world);
        self.state = self.state.opened(bay);
        surface.release_cursor();
        true
    }
}

impl OverlayInput for ChromaSynthOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.state = self.state.closed();
        surface.capture_cursor();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.state = self.state.with_pointer(point);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let ChromaModalState::Open(selection, bay, cursor, _) = self.state else {
            return;
        };
        let panel = ChromaSynthPanel::new(
            avatar.snapshot_manifest(),
            (selection, bay),
            cursor,
            surface.display_frame().dialog_canvas(),
        );
        match panel.resolve_click() {
            ChromaClick::Select(next) => {
                self.state = self.state.with_selection(selection.select(next));
            }
            ChromaClick::SelectLivery(livery) => {
                self.state = self.state.with_bay(bay.select_livery(livery));
            }
            ChromaClick::SprayHull => self.spray_docked_hull(bay, avatar),
            ChromaClick::Synthesize => self.synthesize_selected(selection, avatar),
            ChromaClick::Close => {
                self.state = self.state.closed();
                surface.capture_cursor();
            }
            ChromaClick::Idle => {}
        }
    }

    fn handle_key(&mut self, code: KeyCode, _surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let ChromaModalState::Open(selection, bay, _, _) = self.state else {
            return;
        };
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.state = self.state.with_selection(selection.step_up());
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.state = self.state.with_selection(selection.step_down());
            }
            KeyCode::KeyA | KeyCode::ArrowLeft if bay.linked() => {
                self.state = self.state.with_bay(bay.cycle_livery(-1));
            }
            KeyCode::KeyD | KeyCode::ArrowRight if bay.linked() => {
                self.state = self.state.with_bay(bay.cycle_livery(1));
            }
            KeyCode::KeyL if bay.linked() => {
                self.spray_docked_hull(bay, avatar);
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                self.synthesize_selected(selection, avatar);
            }
            _ => {}
        }
    }
}

impl OverlayStream for ChromaSynthOverlay {
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool {
        self.open()
    }

    fn sync_viewport(&mut self, frame: DisplayFrame) {
        self.frame = frame;
    }

    fn step(&mut self, dt: f32) {
        self.state = self.state.stepped(dt);
        self.sweep = self.sweep.stepped(dt);
    }
}

impl OverlayWorldSync for ChromaSynthOverlay {
    fn sync_world(&mut self, _avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        self.sweep = self.sweep.sync_world(world);
    }
}

impl OverlayStage for ChromaSynthOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        avatar: &dyn Avatar,
        frame: DisplayFrame,
        _backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        self.sweep.draw_in_scene(pass, avatar, frame);
        if let ChromaModalState::Open(selection, bay, cursor, lift) = self.state {
            let panel = ChromaSynthPanel::new(avatar.snapshot_manifest(), (selection, bay), cursor, frame.dialog_canvas());
            TabletStage::human_eye(frame).render(pass, |split| panel.emit(lift, split));
        }
    }

    fn draw_passive(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        self.sweep.draw_in_scene(pass, avatar, frame);
    }

    #[cfg(test)]
    fn emit_active_ui(
        &self,
        avatar: &dyn Avatar,
        target: &mut dyn MeshTarget,
        _backdrop: &mut dyn FnMut(&mut dyn MeshTarget),
    ) {
        self.sweep.emit_world_sweep(target);
        if let ChromaModalState::Open(selection, bay, cursor, lift) = self.state {
            ChromaSynthPanel::new(avatar.snapshot_manifest(), (selection, bay), cursor, self.frame.dialog_canvas())
                .emit(lift, target);
        }
    }

    #[cfg(test)]
    fn emit_passive_ui(&self, _avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        self.sweep.emit_world_sweep(target);
    }
}
