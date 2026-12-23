use glam::{Mat4, Vec3};
use engine::{BlendPassMode, FramePass, QuadBatch};
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::menu::inspection_modal::TabletStage;
use crate::menu::pause_panel::MenuPosture;
use crate::menu::portal::{BeaconHud, PunchBeacon};
use crate::menu::terminal_dossier::MissionBrief;
use crate::menu::view::{MenuView, VersionedView};
use crate::surface::DisplayFrame;
use super::pause_deck::PauseDeck;
use super::phase::ModalPhase;

/// Null-Object `MenuView` emitting nothing when the foreground 3D glass tablet carries the panel content.
pub(super) struct SilentMenuView;

impl MenuView for SilentMenuView {
    fn emit(&self, _target: &mut dyn MeshTarget) {}
}

/// Phase-routed foreground renderer submitting 3D stages, modal canvas UI, and viewport-edge chrome (`2` fields).
pub(super) struct EscapeOverlay {
    phase: ModalPhase,
    frame: DisplayFrame,
}

impl EscapeOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(phase: ModalPhase, frame: DisplayFrame) -> Self {
        Self { phase, frame }
    }

    pub(super) fn emit_chrome(self, beacon: &PunchBeacon, target: &mut dyn MeshTarget) {
        let top_banner = BeaconHud::for_frame(beacon, self.frame, SilentMenuView);
        if matches!(self.phase, ModalPhase::Gameplay) {
            top_banner.emit(target);
        } else {
            VersionedView::for_frame(self.frame, top_banner).emit(target);
        }
    }

    pub(super) fn draw(
        self,
        pass: &mut dyn FramePass,
        stage_proj: Mat4,
        batches: (&QuadBatch, &QuadBatch, &QuadBatch),
        deck: (&PauseDeck, &MenuPosture, (bool, bool)),
        mission_brief: impl FnOnce() -> MissionBrief,
        emit_submenu: impl Fn(ModalPhase, &LimbFrame, &mut dyn MeshTarget),
    ) {
        let (stage_batch, ui_batch, chrome_batch) = batches;
        let (pause_deck, posture, flags) = deck;
        let canvas = self.frame.dialog_canvas();
        match self.phase {
            ModalPhase::CharacterWardrobe => {
                let light = Vec3::new(0.35, 0.55, 0.75).normalize();
                pass.clear_depth_layer();
                pass.select_blend(BlendPassMode::OpaqueDepth);
                pass.bind_camera(stage_proj, light);
                pass.stream_quads(stage_batch);
            }
            phase if phase.tablet_hosted() => {
                let brief = mission_brief();
                let scissor = pause_deck.inner_scissor(posture, flags.0, self.frame);
                TabletStage::human_eye(self.frame).render_clipped(
                    pass,
                    scissor,
                    |split| pause_deck.emit_shell(posture, flags.0, canvas, split),
                    |split| pause_deck.emit_pages(phase, posture, &brief, flags, canvas, &emit_submenu, split),
                );
            }
            _ => {}
        }
        pass.select_blend(BlendPassMode::OverlayHud);
        if !ui_batch.vacant() {
            let ui_proj = if matches!(self.phase, ModalPhase::Gameplay) {
                Mat4::IDENTITY
            } else {
                self.phase.canvas_for(self.frame).projection()
            };
            pass.bind_camera(ui_proj, Vec3::Z);
            pass.stream_quads(ui_batch);
        }
        if !chrome_batch.vacant() {
            pass.bind_camera(Mat4::IDENTITY, Vec3::Z);
            pass.stream_quads(chrome_batch);
        }
        pass.select_blend(BlendPassMode::OpaqueDepth);
    }
}
