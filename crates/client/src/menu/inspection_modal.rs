use winit::keyboard::KeyCode;
use engine::{BlendPassMode, FramePass, QuadBatch};
use world::{MeshTarget, Quad};
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use super::portal::PortalInvite;
use super::widget::ScreenPoint;
use super::{ModalDirective, SessionModal};

const TRANSLUCENT_BAND_CEILING: f32 = -7.5;

/// Pure-OOP `MeshTarget` decorator routing translucent glass quads separately from depth-writing opaque quads (`2` fields).
pub struct SplitStageTarget<'a> {
    opaque: &'a mut dyn MeshTarget,
    translucent: &'a mut dyn MeshTarget,
}

impl<'a> SplitStageTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(opaque: &'a mut dyn MeshTarget, translucent: &'a mut dyn MeshTarget) -> Self {
        Self { opaque, translucent }
    }
}

impl<'a> MeshTarget for SplitStageTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|glow| glow < TRANSLUCENT_BAND_CEILING) {
            self.translucent.push_quad(quad);
        } else {
            self.opaque.push_quad(quad);
        }
    }
}

/// Decorator over any `SessionModal` rendering open 3D satchel, crafting tome, and blueprint stages over a cleared depth buffer.
pub struct InspectionModal<M> {
    origin: M,
}

impl<M> InspectionModal<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: M) -> Self {
        Self { origin }
    }
}

impl<M: SessionModal> SessionModal for InspectionModal<M> {
    fn open(&self) -> bool {
        self.origin.open()
    }

    #[cfg(test)]
    fn dialing_active(&self) -> bool {
        self.origin.dialing_active()
    }

    fn toggle_gameplay_trigger(
        &mut self,
        trigger: InputTrigger,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn world::PlanetaryWorld,
    ) -> bool {
        self.origin.toggle_gameplay_trigger(trigger, surface, avatar, world)
    }

    fn interact_hand(
        &mut self,
        side: f32,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn world::PlanetaryWorld,
    ) -> bool {
        self.origin.interact_hand(side, surface, avatar, world)
    }

    fn sync_world_chart(&mut self, avatar: &dyn Avatar, world: &dyn world::PlanetaryWorld) {
        self.origin.sync_world_chart(avatar, world);
    }

    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        self.origin.toggle_escape(surface)
    }

    fn focus_regained(&mut self) -> ModalDirective {
        self.origin.focus_regained()
    }

    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        self.origin.sync_viewport(frame, fullscreen, ui_scale);
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        self.origin.move_cursor(point)
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        self.origin.press_mouse(surface, avatar)
    }

    fn release_mouse(&mut self) {
        self.origin.release_mouse()
    }

    fn handle_key(&mut self, code: KeyCode, ctrl_held: bool, avatar: &mut dyn Avatar) -> ModalDirective {
        self.origin.handle_key(code, ctrl_held, avatar)
    }

    fn handle_text(&mut self, text: &str) {
        self.origin.handle_text(text);
    }

    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        self.origin.handle_trigger(trigger, avatar)
    }

    fn sync_controls(&self, controls: &mut dyn KeyboardControls) {
        self.origin.sync_controls(controls);
    }

    fn announce_portal(&mut self, invite: PortalInvite) {
        self.origin.announce_portal(invite);
    }

    fn announce_auto_punch(&mut self) {
        self.origin.announce_auto_punch();
    }

    fn announce_punch_code(&mut self, punch_code: String) {
        self.origin.announce_punch_code(punch_code);
    }

    fn complete_join(&mut self, surface: &dyn PlatformSurface) {
        self.origin.complete_join(surface);
    }

    fn report_join_failure(&mut self) {
        self.origin.report_join_failure();
    }

    fn step(&mut self, dt: f32) {
        self.origin.step(dt);
    }

    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        if !self.origin.open() {
            let _ = avatar.emit_inspection_stage(16.0 / 9.0, target);
        }
        self.origin.emit_ui(avatar, target);
    }

    fn emit_studio(&self, target: &mut dyn MeshTarget) {
        self.origin.emit_studio(target);
    }

    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, aspect: f32) {
        if !self.origin.open() {
            let (mut opaque_batch, mut glass_batch) = (QuadBatch::empty(), QuadBatch::empty());
            let mut split = SplitStageTarget::new(&mut opaque_batch, &mut glass_batch);
            if let Some((vp, light)) = avatar.emit_inspection_stage(aspect, &mut split) {
                pass.clear_depth_layer();
                pass.bind_camera(vp, light);
                if !opaque_batch.vacant() {
                    pass.select_blend(BlendPassMode::OpaqueDepth);
                    pass.stream_quads(&opaque_batch);
                }
                if !glass_batch.vacant() {
                    pass.select_blend(BlendPassMode::TranslucentPlume);
                    pass.stream_quads(&glass_batch);
                    pass.select_blend(BlendPassMode::OpaqueDepth);
                }
            }
        }
        self.origin.draw_layer(pass, avatar, aspect);
    }
}
