use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;
use engine::{BlendPassMode, FramePass, QuadBatch, ScissorMask};
use world::{MeshTarget, Quad};
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::lens::{PerspectiveLens, ProjectionLens};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use super::portal::PortalInvite;
use super::widget::ScreenPoint;
use super::{
    ModalDirective, ModalFrame, ModalGameplay, ModalKeyboard, ModalPointer, ModalPortalLink,
    ModalStage, SessionModal,
};

const TRANSLUCENT_BAND_CEILING: f32 = -7.5;

/// Scoped `FramePass` decorator bracketing streamed batches inside a `ScissorMask` (`2` private fields).
struct ScissoredPass<'a> {
    origin: &'a mut dyn FramePass,
    mask: ScissorMask,
}

impl<'a> ScissoredPass<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(origin: &'a mut dyn FramePass, mask: ScissorMask) -> Self {
        Self { origin, mask }
    }

    fn stream_batch(&mut self, batch: &QuadBatch) {
        if batch.vacant() {
            return;
        }
        if self.mask.bounded() {
            self.origin.restrict_scissor(self.mask);
        }
        self.origin.stream_quads(batch);
        if self.mask.bounded() {
            self.origin.restrict_scissor(ScissorMask::Unrestricted);
        }
    }
}

/// Unified 3D hand-tablet render stage clearing foreground depth and submitting split opaque + glass passes (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct TabletStage {
    vp: Mat4,
    light: Vec3,
}

impl TabletStage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(vp: Mat4, light: Vec3) -> Self {
        Self { vp, light }
    }

    /// Secondary constructor framing a camera-origin 3D tablet under the natural 65° human-eye lens.
    pub(crate) fn human_eye(frame: DisplayFrame) -> Self {
        let vp = PerspectiveLens::human_eye().projection_matrix(frame.aspect());
        let light = Vec3::new(0.20, 0.55, 0.80).normalize();
        Self::new(vp, light)
    }

    /// Streams depth-tested opaque UI/diodes followed by depth-tested translucent glass and SDF ink.
    pub(crate) fn render(self, pass: &mut dyn FramePass, emit: impl FnOnce(&mut SplitStageTarget<'_>)) {
        self.render_clipped(pass, ScissorMask::Unrestricted, emit, |_| {});
    }

    /// Streams an unclipped 3D glass shell alongside pixel-exact GPU-scissored swiping page content.
    pub(crate) fn render_clipped(
        self,
        pass: &mut dyn FramePass,
        mask: ScissorMask,
        emit_shell: impl FnOnce(&mut SplitStageTarget<'_>),
        emit_pages: impl FnOnce(&mut SplitStageTarget<'_>),
    ) {
        let (mut shell_opaque, mut shell_glass) = (QuadBatch::empty(), QuadBatch::empty());
        let mut shell_split = SplitStageTarget::new(&mut shell_opaque, &mut shell_glass);
        emit_shell(&mut shell_split);

        let (mut page_opaque, mut page_glass) = (QuadBatch::empty(), QuadBatch::empty());
        let mut page_split = SplitStageTarget::new(&mut page_opaque, &mut page_glass);
        emit_pages(&mut page_split);

        if shell_opaque.vacant() && shell_glass.vacant() && page_opaque.vacant() && page_glass.vacant() {
            return;
        }
        pass.clear_depth_layer();
        pass.bind_camera(self.vp, self.light);
        pass.select_blend(BlendPassMode::OpaqueDepth);
        if !shell_opaque.vacant() {
            pass.stream_quads(&shell_opaque);
        }
        ScissoredPass::new(pass, mask).stream_batch(&page_opaque);
        if !shell_glass.vacant() || !page_glass.vacant() {
            pass.select_blend(BlendPassMode::TranslucentPlume);
            if !shell_glass.vacant() {
                pass.stream_quads(&shell_glass);
            }
            ScissoredPass::new(pass, mask).stream_batch(&page_glass);
            pass.select_blend(BlendPassMode::OpaqueDepth);
        }
    }
}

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

impl<M: SessionModal> ModalFrame for InspectionModal<M> {
    fn open(&self) -> bool { self.origin.open() }
    fn accepts_text(&self) -> bool { self.origin.accepts_text() }
    fn focus_regained(&mut self) -> ModalDirective { self.origin.focus_regained() }
    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        self.origin.sync_viewport(frame, fullscreen, ui_scale);
    }
    fn step(&mut self, dt: f32) { self.origin.step(dt); }
    #[cfg(test)]
    fn dialing_active(&self) -> bool { self.origin.dialing_active() }
}

impl<M: SessionModal> ModalPointer for InspectionModal<M> {
    fn move_cursor(&mut self, point: ScreenPoint) { self.origin.move_cursor(point); }
    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        self.origin.press_mouse(surface, avatar)
    }
    fn release_mouse(&mut self) { self.origin.release_mouse(); }
    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        self.origin.handle_trigger(trigger, avatar)
    }
}

impl<M: SessionModal> ModalKeyboard for InspectionModal<M> {
    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        self.origin.toggle_escape(surface)
    }
    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective {
        self.origin.handle_key(code, ctrl_held, surface, avatar)
    }
    fn handle_text(&mut self, text: &str) { self.origin.handle_text(text); }
    fn sync_controls(&mut self, controls: &mut dyn KeyboardControls) { self.origin.sync_controls(controls); }
}

impl<M: SessionModal> ModalGameplay for InspectionModal<M> {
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
    fn sync_world(&mut self, avatar: &dyn Avatar, world: &mut dyn world::PlanetaryWorld) {
        self.origin.sync_world(avatar, world);
    }
}

impl<M: SessionModal> ModalPortalLink for InspectionModal<M> {
    fn announce_portal(&mut self, invite: PortalInvite) { self.origin.announce_portal(invite); }
    fn announce_auto_punch(&mut self) { self.origin.announce_auto_punch(); }
    fn announce_punch_code(&mut self, punch_code: String) { self.origin.announce_punch_code(punch_code); }
    fn complete_join(&mut self, surface: &dyn PlatformSurface) { self.origin.complete_join(surface); }
    fn report_join_failure(&mut self) { self.origin.report_join_failure(); }
}

impl<M: SessionModal> ModalStage for InspectionModal<M> {
    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        if !self.origin.open() {
            let _ = avatar.emit_inspection_stage(DisplayFrame::hd(), target);
        }
        self.origin.emit_ui(avatar, target);
    }

    fn emit_studio(&self, target: &mut dyn MeshTarget) {
        self.origin.emit_studio(target);
    }

    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        if !self.origin.open() {
            let (mut opaque_batch, mut glass_batch) = (QuadBatch::empty(), QuadBatch::empty());
            let mut split = SplitStageTarget::new(&mut opaque_batch, &mut glass_batch);
            if let Some((vp, light)) = avatar.emit_inspection_stage(frame, &mut split) {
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
        self.origin.draw_layer(pass, avatar, frame);
    }
}
