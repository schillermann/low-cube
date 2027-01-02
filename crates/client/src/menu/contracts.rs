use std::net::SocketAddr;
use sanctuary::JoinTarget;
use winit::keyboard::KeyCode;
use engine::FramePass;
use world::{FactionOrigin, MeshTarget, PlanetaryWorld};
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use crate::world_vault::{WorldSlug, WorldSpec};
use super::portal::PortalInvite;
use super::widget::ScreenPoint;

/// Directive returned when interacting with the Escape menu, Character studio, Settings, Worlds, or Portal panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModalDirective {
    ContinueSession,
    ActivateWorld(WorldSpec),
    EvictWorld(WorldSlug),
    OpenPortal,
    JoinPortal(JoinTarget, FactionOrigin),
    CancelJoin,
    PunchGuest(SocketAddr),
    ExitGame,
}

/// Focused modal lifecycle, focus, viewport, and tick contract (`5` production methods).
pub trait ModalFrame {
    fn open(&self) -> bool;
    fn accepts_text(&self) -> bool { false }
    fn focus_regained(&mut self) -> ModalDirective { ModalDirective::ContinueSession }
    fn sync_viewport(&mut self, _frame: DisplayFrame, _fullscreen: bool, _ui_scale: UiScale) {}
    fn step(&mut self, dt: f32);
    #[cfg(test)]
    fn dialing_active(&self) -> bool { false }
}

/// Focused modal pointer and scroll-wheel interaction contract (`4` methods).
pub trait ModalPointer {
    fn move_cursor(&mut self, point: ScreenPoint);
    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective;
    fn release_mouse(&mut self);
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool { false }
}

/// Focused modal keyboard, escape, text-entry, and control-binding contract (`4` methods).
pub trait ModalKeyboard {
    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective;
    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective;
    fn handle_text(&mut self, _text: &str) {}
    fn sync_controls(&mut self, _controls: &mut dyn KeyboardControls) {}
}

/// Focused in-world gameplay trigger, machine interaction, and world-sync contract (`3` methods).
pub trait ModalGameplay {
    fn toggle_gameplay_trigger(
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
    fn sync_world(&mut self, _avatar: &dyn Avatar, _world: &mut dyn PlanetaryWorld) {}
}

/// Focused P2P co-op portal notification contract (`5` methods).
pub trait ModalPortalLink {
    fn announce_portal(&mut self, _invite: PortalInvite) {}
    fn announce_auto_punch(&mut self) {}
    fn announce_punch_code(&mut self, _punch_code: String) {}
    fn complete_join(&mut self, _surface: &dyn PlatformSurface) {}
    fn report_join_failure(&mut self) {}
}

/// Focused modal rendering and 3D stage emission contract (`2` production methods).
pub trait ModalStage {
    fn emit_studio(&self, target: &mut dyn MeshTarget);
    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame);
    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget);
}

/// Composed coarse-seam contract for session modal overlays and menus.
pub trait SessionModal:
    ModalFrame + ModalPointer + ModalKeyboard + ModalGameplay + ModalPortalLink + ModalStage
{
}

impl<T> SessionModal for T where
    T: ModalFrame + ModalPointer + ModalKeyboard + ModalGameplay + ModalPortalLink + ModalStage
{
}

impl ModalFrame for Box<dyn SessionModal> {
    fn open(&self) -> bool { (**self).open() }
    fn accepts_text(&self) -> bool { (**self).accepts_text() }
    fn focus_regained(&mut self) -> ModalDirective { (**self).focus_regained() }
    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        (**self).sync_viewport(frame, fullscreen, ui_scale);
    }
    fn step(&mut self, dt: f32) { (**self).step(dt); }
    #[cfg(test)]
    fn dialing_active(&self) -> bool { (**self).dialing_active() }
}

impl ModalPointer for Box<dyn SessionModal> {
    fn move_cursor(&mut self, point: ScreenPoint) { (**self).move_cursor(point); }
    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        (**self).press_mouse(surface, avatar)
    }
    fn release_mouse(&mut self) { (**self).release_mouse(); }
    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        (**self).handle_trigger(trigger, avatar)
    }
}

impl ModalKeyboard for Box<dyn SessionModal> {
    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        (**self).toggle_escape(surface)
    }
    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective {
        (**self).handle_key(code, ctrl_held, surface, avatar)
    }
    fn handle_text(&mut self, text: &str) { (**self).handle_text(text); }
    fn sync_controls(&mut self, controls: &mut dyn KeyboardControls) { (**self).sync_controls(controls); }
}

impl ModalGameplay for Box<dyn SessionModal> {
    fn toggle_gameplay_trigger(
        &mut self,
        trigger: InputTrigger,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        (**self).toggle_gameplay_trigger(trigger, surface, avatar, world)
    }
    fn interact_hand(
        &mut self,
        side: f32,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        (**self).interact_hand(side, surface, avatar, world)
    }
    fn sync_world(&mut self, avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        (**self).sync_world(avatar, world);
    }
}

impl ModalPortalLink for Box<dyn SessionModal> {
    fn announce_portal(&mut self, invite: PortalInvite) { (**self).announce_portal(invite); }
    fn announce_auto_punch(&mut self) { (**self).announce_auto_punch(); }
    fn announce_punch_code(&mut self, punch_code: String) { (**self).announce_punch_code(punch_code); }
    fn complete_join(&mut self, surface: &dyn PlatformSurface) { (**self).complete_join(surface); }
    fn report_join_failure(&mut self) { (**self).report_join_failure(); }
}

impl ModalStage for Box<dyn SessionModal> {
    fn emit_studio(&self, target: &mut dyn MeshTarget) { (**self).emit_studio(target); }
    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        (**self).draw_layer(pass, avatar, frame);
    }
    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        (**self).emit_ui(avatar, target);
    }
}
