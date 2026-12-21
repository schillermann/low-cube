use glam::{Mat4, Vec3};
use engine::{BlendPassMode, FramePass, QuadBatch};
use world::MeshTarget;
use crate::menu::pause_tablet::MainMenuTablet;
use crate::menu::view::MenuView;
use crate::menu::widget::AspectCanvas;
use super::phase::ModalPhase;

/// Null-Object `MenuView` emitting nothing when the foreground 3D glass tablet carries the panel content.
pub(super) struct SilentMenuView;

impl MenuView for SilentMenuView {
    fn emit(&self, _target: &mut dyn MeshTarget) {}
}

/// Phase-routed foreground renderer submitting 3D studio / glass-tablet stages before the 2D HUD overlay (`2` fields).
pub(super) struct EscapeOverlay {
    phase: ModalPhase,
    aspect: f32,
}

impl EscapeOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(phase: ModalPhase, aspect: f32) -> Self {
        Self { phase, aspect }
    }

    pub(super) fn draw(
        self,
        pass: &mut dyn FramePass,
        stage_proj: Mat4,
        stage_batch: &QuadBatch,
        ui_batch: &QuadBatch,
    ) {
        match self.phase {
            ModalPhase::CharacterWardrobe => {
                let light = Vec3::new(0.35, 0.55, 0.75).normalize();
                pass.clear_depth_layer();
                pass.select_blend(BlendPassMode::OpaqueDepth);
                pass.bind_camera(stage_proj, light);
                pass.stream_quads(stage_batch);
            }
            ModalPhase::EscapePause => {
                pass.select_blend(BlendPassMode::OverlayHud);
                pass.bind_camera(MainMenuTablet::projection(self.aspect), Vec3::Z);
                pass.stream_quads(stage_batch);
            }
            _ => {}
        }
        pass.select_blend(BlendPassMode::OverlayHud);
        let ui_proj = if matches!(self.phase, ModalPhase::Gameplay) {
            Mat4::IDENTITY
        } else {
            AspectCanvas::new(self.aspect).projection()
        };
        pass.bind_camera(ui_proj, Vec3::Z);
        pass.stream_quads(ui_batch);
        pass.select_blend(BlendPassMode::OpaqueDepth);
    }
}
