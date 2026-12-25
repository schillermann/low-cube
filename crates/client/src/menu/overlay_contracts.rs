use winit::keyboard::KeyCode;
use engine::FramePass;
#[cfg(test)]
use world::MeshTarget;
use world::PlanetaryWorld;
use crate::avatar::Avatar;
use crate::controls::{ActionBindings, InputTrigger};
use crate::surface::{DisplayFrame, PlatformSurface};
use super::widget::ScreenPoint;

/// Focused open/close gate and gameplay activation contract for an in-world overlay (`4` methods).
pub trait OverlayGate {
    fn open(&self) -> bool;
    fn accepts_text(&self) -> bool { false }
    fn toggle_trigger(
        &mut self,
        _trigger: InputTrigger,
        _surface: &dyn PlatformSurface,
        _avatar: &mut dyn Avatar,
        _world: &dyn PlanetaryWorld,
    ) -> bool {
        false
    }
    fn interact_hand(
        &mut self,
        _side: f32,
        _surface: &dyn PlatformSurface,
        _avatar: &mut dyn Avatar,
        _world: &dyn PlanetaryWorld,
    ) -> bool {
        false
    }
}

/// Focused pointer, keyboard, and Escape-dismissal contract for an open in-world overlay (`5` methods).
pub trait OverlayInput {
    fn close_escape(&mut self, surface: &dyn PlatformSurface);
    fn move_cursor(&mut self, _point: ScreenPoint) {}
    fn press_mouse(&mut self, _surface: &dyn PlatformSurface, _avatar: &mut dyn Avatar) {}
    fn release_mouse(&mut self) {}
    fn handle_key(&mut self, _code: KeyCode, _surface: &dyn PlatformSurface, _avatar: &mut dyn Avatar) {}
}

/// Focused text, wheel, viewport, binding-sync, and tick contract for an in-world overlay (`5` methods).
pub trait OverlayStream {
    fn handle_text(&mut self, _text: &str) {}
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool { false }
    fn sync_viewport(&mut self, _frame: DisplayFrame) {}
    fn apply_bindings(&mut self, _bindings: ActionBindings) {}
    fn step(&mut self, _dt: f32) {}
}

/// Focused polymorphic world-sync contract for an in-world overlay (`1` method).
pub trait OverlayWorldSync {
    fn sync_world(&mut self, _avatar: &dyn Avatar, _world: &mut dyn PlanetaryWorld) {}
}

/// Focused Tell-Don't-Ask foreground rendering contract for an in-world overlay (`2` production methods).
pub trait OverlayStage {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        avatar: &dyn Avatar,
        frame: DisplayFrame,
        backdrop: &mut dyn FnMut(&mut dyn FramePass),
    );
    fn draw_passive(&self, _pass: &mut dyn FramePass, _avatar: &dyn Avatar, _frame: DisplayFrame) {}
    #[cfg(test)]
    fn emit_active_ui(
        &self,
        avatar: &dyn Avatar,
        target: &mut dyn MeshTarget,
        backdrop: &mut dyn FnMut(&mut dyn MeshTarget),
    );
    #[cfg(test)]
    fn emit_passive_ui(&self, _avatar: &dyn Avatar, _target: &mut dyn MeshTarget) {}
}

/// Composed narrow contract for in-world HUD and machine overlays housed inside `OverlayDeck`.
pub trait WorldOverlay:
    OverlayGate + OverlayInput + OverlayStream + OverlayWorldSync + OverlayStage
{
}

impl<T> WorldOverlay for T where
    T: OverlayGate + OverlayInput + OverlayStream + OverlayWorldSync + OverlayStage
{
}
