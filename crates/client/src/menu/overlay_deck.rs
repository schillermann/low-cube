use glam::Vec3;
use winit::keyboard::KeyCode;
use engine::FramePass;
use world::{MeshTarget, PlanetaryWorld};
use crate::avatar::Avatar;
use crate::controls::{ActionBindings, InputTrigger, KeyboardControls, LocomotionTarget};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use super::contracts::{
    ModalDirective, ModalFrame, ModalGameplay, ModalKeyboard, ModalPointer, ModalPortalLink,
    ModalStage, SessionModal,
};
use super::overlay_contracts::WorldOverlay;
use super::portal::PortalInvite;
use super::widget::ScreenPoint;

/// Tell-Don't-Ask `KeyboardControls` sink broadcasting updated keybindings to every overlay layer (`2` fields).
struct DeckBindingSink<'a> {
    target: &'a mut dyn KeyboardControls,
    layers: &'a mut [Box<dyn WorldOverlay>],
}

impl<'a> DeckBindingSink<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(target: &'a mut dyn KeyboardControls, layers: &'a mut [Box<dyn WorldOverlay>]) -> Self {
        Self { target, layers }
    }
}

impl KeyboardControls for DeckBindingSink<'_> {
    fn apply_bindings(&mut self, bindings: ActionBindings) {
        for layer in self.layers.iter_mut() {
            layer.apply_bindings(bindings);
        }
        self.target.apply_bindings(bindings);
    }

    fn drive_locomotion(&self, forward: Vec3, right: Vec3, target: &mut dyn LocomotionTarget) {
        self.target.drive_locomotion(forward, right, target);
    }
}

/// Pure-OOP Composite `SessionModal` pairing a primary menu with homogeneous in-world `WorldOverlay` layers (`2` fields).
pub struct OverlayDeck {
    origin: Box<dyn SessionModal>,
    layers: Vec<Box<dyn WorldOverlay>>,
}

impl OverlayDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: Box<dyn SessionModal>, layers: Vec<Box<dyn WorldOverlay>>) -> Self {
        Self { origin, layers }
    }

    /// Secondary constructor pairing a primary menu with a single `WorldOverlay` layer.
    #[cfg(test)]
    pub fn single(origin: Box<dyn SessionModal>, layer: Box<dyn WorldOverlay>) -> Self {
        Self::new(origin, vec![layer])
    }

    fn active_layer(&self) -> Option<&dyn WorldOverlay> {
        self.layers.iter().find(|layer| layer.open()).map(AsRef::as_ref)
    }

    fn active_layer_mut(&mut self) -> Option<&mut Box<dyn WorldOverlay>> {
        self.layers.iter_mut().find(|layer| layer.open())
    }
}

impl ModalFrame for OverlayDeck {
    fn open(&self) -> bool {
        self.active_layer().is_some() || self.origin.open()
    }

    fn accepts_text(&self) -> bool {
        match self.active_layer() {
            Some(layer) => layer.accepts_text(),
            None => self.origin.accepts_text(),
        }
    }

    fn focus_regained(&mut self) -> ModalDirective {
        self.origin.focus_regained()
    }

    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        for layer in &mut self.layers {
            layer.sync_viewport(frame);
        }
        self.origin.sync_viewport(frame, fullscreen, ui_scale);
    }

    fn step(&mut self, dt: f32) {
        for layer in &mut self.layers {
            layer.step(dt);
        }
        self.origin.step(dt);
    }

    #[cfg(test)]
    fn dialing_active(&self) -> bool {
        self.origin.dialing_active()
    }
}

impl ModalPointer for OverlayDeck {
    fn move_cursor(&mut self, point: ScreenPoint) {
        for layer in &mut self.layers {
            layer.move_cursor(point);
        }
        self.origin.move_cursor(point);
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        if let Some(layer) = self.active_layer_mut() {
            layer.press_mouse(surface, avatar);
            return ModalDirective::ContinueSession;
        }
        self.origin.press_mouse(surface, avatar)
    }

    fn release_mouse(&mut self) {
        for layer in &mut self.layers {
            layer.release_mouse();
        }
        self.origin.release_mouse();
    }

    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        if let Some(layer) = self.active_layer_mut() {
            return layer.handle_trigger(trigger, avatar);
        }
        self.origin.handle_trigger(trigger, avatar)
    }
}

impl ModalKeyboard for OverlayDeck {
    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        if let Some(layer) = self.active_layer_mut() {
            layer.close_escape(surface);
            return ModalDirective::ContinueSession;
        }
        self.origin.toggle_escape(surface)
    }

    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective {
        if let Some(layer) = self.active_layer_mut() {
            layer.handle_key(code, surface, avatar);
            return ModalDirective::ContinueSession;
        }
        self.origin.handle_key(code, ctrl_held, surface, avatar)
    }

    fn handle_text(&mut self, text: &str) {
        if let Some(layer) = self.active_layer_mut() {
            layer.handle_text(text);
            return;
        }
        self.origin.handle_text(text);
    }

    fn sync_controls(&mut self, controls: &mut dyn KeyboardControls) {
        let mut sink = DeckBindingSink::new(controls, &mut self.layers);
        self.origin.sync_controls(&mut sink);
    }
}

impl ModalGameplay for OverlayDeck {
    fn toggle_gameplay_trigger(
        &mut self,
        trigger: InputTrigger,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        if self.origin.open() {
            return self.origin.toggle_gameplay_trigger(trigger, surface, avatar, world);
        }
        if let Some(layer) = self.active_layer_mut() {
            return layer.toggle_trigger(trigger, surface, avatar, world);
        }
        for layer in &mut self.layers {
            if layer.toggle_trigger(trigger, surface, avatar, world) {
                return true;
            }
        }
        self.origin.toggle_gameplay_trigger(trigger, surface, avatar, world)
    }

    fn interact_hand(
        &mut self,
        side: f32,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn PlanetaryWorld,
    ) -> bool {
        if self.origin.open() || self.active_layer().is_some() {
            return false;
        }
        for layer in &mut self.layers {
            if layer.interact_hand(side, surface, avatar, world) {
                return true;
            }
        }
        self.origin.interact_hand(side, surface, avatar, world)
    }

    fn sync_world(&mut self, avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        for layer in &mut self.layers {
            layer.sync_world(avatar, world);
        }
        self.origin.sync_world(avatar, world);
    }
}

impl ModalPortalLink for OverlayDeck {
    fn announce_portal(&mut self, invite: PortalInvite) { self.origin.announce_portal(invite); }
    fn announce_auto_punch(&mut self) { self.origin.announce_auto_punch(); }
    fn announce_punch_code(&mut self, punch_code: String) { self.origin.announce_punch_code(punch_code); }
    fn complete_join(&mut self, surface: &dyn PlatformSurface) { self.origin.complete_join(surface); }
    fn report_join_failure(&mut self) { self.origin.report_join_failure(); }
}

impl ModalStage for OverlayDeck {
    fn emit_studio(&self, target: &mut dyn MeshTarget) {
        if self.active_layer().is_none() {
            self.origin.emit_studio(target);
        }
    }

    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        if let Some(layer) = self.active_layer() {
            let mut backdrop = |p: &mut dyn FramePass| self.origin.draw_layer(p, avatar, frame);
            layer.draw_active(pass, avatar, frame, &mut backdrop);
            return;
        }
        self.origin.draw_layer(pass, avatar, frame);
        if !self.origin.open() {
            for layer in &self.layers {
                layer.draw_passive(pass, avatar, frame);
            }
        }
    }

    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        if let Some(layer) = self.active_layer() {
            let mut backdrop = |t: &mut dyn MeshTarget| self.origin.emit_ui(avatar, t);
            layer.emit_active_ui(avatar, target, &mut backdrop);
            return;
        }
        self.origin.emit_ui(avatar, target);
        if !self.origin.open() {
            for layer in &self.layers {
                layer.emit_passive_ui(avatar, target);
            }
        }
    }
}
