mod active;
mod beacon;
mod camera;
mod hologram;
mod layers;
#[cfg(test)]
mod tests;
mod viewport;

use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;
use engine::{BlendPassMode, FramePass, QuadBatch};
#[cfg(test)]
use world::{BodyId, MeshTarget};
use world::PlanetaryWorld;
use crate::avatar::Avatar;
use crate::controls::{ActionBindings, ControlAction, InputTrigger};
use crate::drive::CourseMode;
use crate::surface::{DisplayFrame, PlatformSurface};
use super::widget::ScreenPoint;
use super::{OverlayGate, OverlayInput, OverlayStage, OverlayStream, OverlayWorldSync};
use self::active::ActiveChart;
pub use self::viewport::{ChartSelection, ChartViewport};

#[derive(Clone, Copy, Debug)]
enum ChartModalState {
    Closed(ScreenPoint),
    Open(ActiveChart),
}

/// Pure-OOP `WorldOverlay` opening the interactive 3D Solar System Map on `ControlAction::SystemMap` (`KeyM`, `3` fields).
pub struct SolarChartOverlay {
    state: ChartModalState,
    bindings: ActionBindings,
    inv_aspect: f32,
}

impl SolarChartOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(state: ChartModalState, bindings: ActionBindings, inv_aspect: f32) -> Self {
        Self { state, bindings, inv_aspect }
    }

    pub const fn with_bindings(bindings: ActionBindings) -> Self {
        Self::new(ChartModalState::Closed(ScreenPoint::center()), bindings, 9.0 / 16.0)
    }

    #[cfg(test)]
    pub const fn seeded() -> Self {
        Self::with_bindings(ActionBindings::seeded())
    }

    fn close_chart(&mut self) {
        if let ChartModalState::Open(active) = self.state {
            self.state = ChartModalState::Closed(active.cursor_point());
        }
    }

    #[cfg(test)]
    pub fn body_screen_point(&self, body: BodyId, aspect: f32) -> Option<ScreenPoint> {
        let ChartModalState::Open(ref active) = self.state else {
            return None;
        };
        let ux = (1.0 / aspect.max(0.5)).clamp(0.25, 1.5);
        active.body_screen_point(body, ux)
    }
}

impl OverlayGate for SolarChartOverlay {
    fn open(&self) -> bool {
        matches!(self.state, ChartModalState::Open(_))
    }

    fn toggle_trigger(
        &mut self,
        trigger: InputTrigger,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        if !self.bindings.matches(ControlAction::SystemMap, trigger) {
            return false;
        }
        let cursor = match self.state {
            ChartModalState::Closed(pt) => pt,
            ChartModalState::Open(_) => {
                self.close_chart();
                surface.capture_cursor();
                return true;
            }
        };
        let (snap, accel, fusion) = avatar.solar_chart_snapshot(world);
        let vp = snap.transfer(|atlas, pos, _, _| ChartViewport::calibrated(atlas, pos, cursor));
        let mode = if fusion { CourseMode::Brachistochrone } else { CourseMode::Ballistic };
        let eff_accel = if accel > 1.0 { accel } else { 58.0 };
        self.state = ChartModalState::Open(ActiveChart::new(snap, vp, ChartSelection::Unselected, (mode, eff_accel)));
        surface.release_cursor();
        true
    }
}

impl OverlayInput for SolarChartOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.close_chart();
        surface.capture_cursor();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        match self.state {
            ChartModalState::Closed(ref mut pt) => *pt = point,
            ChartModalState::Open(ref mut active) => active.move_cursor(point, self.inv_aspect),
        }
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        let ChartModalState::Open(ref mut active) = self.state else {
            return;
        };
        if active.press_pointer(surface, avatar) {
            self.close_chart();
        }
    }

    fn release_mouse(&mut self) {
        if let ChartModalState::Open(ref mut active) = self.state {
            active.end_drag();
        }
    }

    fn handle_key(&mut self, code: KeyCode, _surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) {
        if self.bindings.matches(ControlAction::SystemMap, InputTrigger::Key(code)) {
            self.close_chart();
            return;
        }
        if let ChartModalState::Open(ref mut active) = self.state {
            active.handle_navigation_key(code, avatar);
        }
    }
}

impl OverlayStream for SolarChartOverlay {
    fn handle_trigger(&mut self, trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool {
        let ChartModalState::Open(ref mut active) = self.state else {
            return false;
        };
        match trigger {
            InputTrigger::WheelUp => {
                active.zoom_by(0.76);
                true
            }
            InputTrigger::WheelDown => {
                active.zoom_by(1.32);
                true
            }
            other if self.bindings.matches(ControlAction::SystemMap, other) => {
                self.close_chart();
                true
            }
            _ => false,
        }
    }

    fn sync_viewport(&mut self, frame: DisplayFrame) {
        self.inv_aspect = frame.inv_aspect();
    }

    fn apply_bindings(&mut self, bindings: ActionBindings) {
        self.bindings = bindings;
    }

    fn step(&mut self, dt: f32) {
        if let ChartModalState::Open(ref mut active) = self.state {
            active.step(dt);
        }
    }
}

impl OverlayWorldSync for SolarChartOverlay {
    fn sync_world(&mut self, avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        if let ChartModalState::Open(ref mut active) = self.state {
            let (snap, accel, _) = avatar.solar_chart_snapshot(world);
            active.sync_snapshot(snap, accel);
        }
    }
}

impl OverlayStage for SolarChartOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        _avatar: &dyn Avatar,
        frame: DisplayFrame,
        _backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        if let ChartModalState::Open(active) = self.state {
            let ux = frame.inv_aspect();
            let mut ui_batch = QuadBatch::with_quad_capacity(2_048);
            active.emit(ux, &mut ui_batch);
            pass.select_blend(BlendPassMode::OverlayHud);
            pass.bind_camera(Mat4::IDENTITY, Vec3::Z);
            pass.stream_quads(&ui_batch);
            pass.select_blend(BlendPassMode::OpaqueDepth);
        }
    }

    #[cfg(test)]
    fn emit_active_ui(
        &self,
        _avatar: &dyn Avatar,
        target: &mut dyn MeshTarget,
        _backdrop: &mut dyn FnMut(&mut dyn MeshTarget),
    ) {
        if let ChartModalState::Open(active) = self.state {
            active.emit(9.0 / 16.0, target);
        }
    }
}
