mod panel;
#[cfg(test)]
mod tests;

use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;
use engine::{BlendPassMode, FramePass, QuadBatch};
#[cfg(test)]
use world::MeshTarget;
use world::{
    AimedFace, BlockMedium, CraftBlueprint, CraftPose, DisplayTone, HullVolume, PlanetaryWorld,
    SignAnchor, SignInscription, VesselSink, MAX_SIGN_CHARS, MAX_SIGN_LINES,
};
use crate::avatar::Avatar;
use crate::surface::{DisplayFrame, PlatformSurface};
use super::{
    OverlayGate, OverlayInput, OverlayStage, OverlayStream, OverlayWorldSync, ScreenPoint,
};
use self::panel::{SignAction, SignDialogPanel};

/// Target surface coordinates and resolved `SignAnchor` for an active wall-display inscription (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
struct SignTarget {
    probe: Vec3,
    anchor: SignAnchor,
}

impl SignTarget {
    const fn new(probe: Vec3, anchor: SignAnchor) -> Self {
        Self { probe, anchor }
    }

    fn resolve_in_world(face: AimedFace, world: &dyn PlanetaryWorld) -> Self {
        struct VesselSignProbe {
            world_pt: Vec3,
            found: Option<SignAnchor>,
        }
        impl VesselSink for VesselSignProbe {
            fn receive_vessel(&mut self, blueprint: &CraftBlueprint, pose: CraftPose) {
                if self.found.is_some() || !blueprint.identity().assigned() {
                    return;
                }
                let local = pose.local_point_of(self.world_pt);
                if HullVolume::new(blueprint).local_solid(local) {
                    self.found = Some(SignAnchor::on_vessel(blueprint.identity(), local));
                }
            }
        }
        let block_center = face.transfer(|center, normal, _, _| center - normal * AimedFace::HALF_SPAN);
        let mut probe = VesselSignProbe { world_pt: block_center, found: None };
        world.present_vessels_near(block_center, 32.0, &mut probe);
        let anchor = probe.found.unwrap_or_else(|| SignAnchor::from_world_point(block_center));
        Self::new(block_center, anchor)
    }
}

/// Polymorphic open/closed dialog state of `WallDisplayOverlay` without nullable fields.
#[derive(Clone, Debug, PartialEq)]
enum SignDialog {
    Closed(ScreenPoint),
    Open {
        target: SignTarget,
        draft: String,
        tone: DisplayTone,
        cursor: ScreenPoint,
    },
}

/// Pure-OOP `WorldOverlay` letting players write multi-line colored text onto any `WallDisplay` block (`3` fields).
pub struct WallDisplayOverlay {
    dialog: SignDialog,
    pending: Vec<(Vec3, SignAnchor, SignInscription)>,
    frame: DisplayFrame,
}

impl WallDisplayOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(
        dialog: SignDialog,
        pending: Vec<(Vec3, SignAnchor, SignInscription)>,
        frame: DisplayFrame,
    ) -> Self {
        Self { dialog, pending, frame }
    }

    pub fn closed() -> Self {
        Self::new(SignDialog::Closed(ScreenPoint::center()), Vec::new(), DisplayFrame::hd())
    }

    fn current_cursor(&self) -> ScreenPoint {
        match self.dialog {
            SignDialog::Closed(pt) | SignDialog::Open { cursor: pt, .. } => pt,
        }
    }

    fn close_discarding(&mut self) {
        let pt = self.current_cursor();
        self.dialog = SignDialog::Closed(pt);
    }

    fn commit_active(&mut self) {
        let pt = self.current_cursor();
        let prev = std::mem::replace(&mut self.dialog, SignDialog::Closed(pt));
        if let SignDialog::Open { target, draft, tone, .. } = prev {
            let inscription = SignInscription::sanitized(&draft, tone);
            self.pending.push((target.probe, target.anchor, inscription));
        }
    }

    fn append_newline(&mut self) {
        let SignDialog::Open { draft, .. } = &mut self.dialog else {
            return;
        };
        let lines = draft.chars().filter(|&c| c == '\n').count() + 1;
        if lines < MAX_SIGN_LINES && draft.chars().count() < MAX_SIGN_CHARS {
            draft.push('\n');
        }
    }

    fn draw_panel(&self, pass: &mut dyn FramePass, frame: DisplayFrame) {
        let SignDialog::Open { ref draft, tone, cursor, .. } = self.dialog else {
            return;
        };
        let mut batch = QuadBatch::with_quad_capacity(1_024);
        SignDialogPanel::new(draft, tone, cursor, frame).emit(&mut batch);
        pass.select_blend(BlendPassMode::OverlayHud);
        pass.bind_camera(Mat4::IDENTITY, Vec3::Z);
        pass.stream_quads(&batch);
        pass.select_blend(BlendPassMode::OpaqueDepth);
    }
}

impl OverlayGate for WallDisplayOverlay {
    fn open(&self) -> bool {
        matches!(self.dialog, SignDialog::Open { .. })
    }

    fn accepts_text(&self) -> bool {
        self.open()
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
        let aimed = avatar
            .sight_cone()
            .gaze(|eye, dir| world.aimed_surface_face(eye, dir))
            .filter(|f| f.medium() == BlockMedium::WallDisplay);
        let Some(face) = aimed else {
            return false;
        };
        let target = SignTarget::resolve_in_world(face, world);
        let (draft, tone) = world.display_inscription(target.anchor).present(|t, c| (t.to_owned(), c));
        self.dialog = SignDialog::Open {
            target,
            draft,
            tone,
            cursor: self.current_cursor(),
        };
        surface.release_cursor();
        true
    }
}

impl OverlayInput for WallDisplayOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.close_discarding();
        surface.capture_cursor();
    }

    fn move_cursor(&mut self, point: ScreenPoint) {
        match &mut self.dialog {
            SignDialog::Closed(pt) | SignDialog::Open { cursor: pt, .. } => *pt = point,
        }
    }

    fn press_mouse(&mut self, surface: &dyn PlatformSurface, _avatar: &mut dyn Avatar) {
        let SignDialog::Open { ref draft, tone, cursor, .. } = self.dialog else {
            return;
        };
        let action = SignDialogPanel::new(draft, tone, cursor, self.frame).hit_action();
        match action {
            SignAction::Idle => {}
            SignAction::SelectTone(next) => {
                if let SignDialog::Open { tone, .. } = &mut self.dialog {
                    *tone = next;
                }
            }
            SignAction::Clear => {
                if let SignDialog::Open { draft, .. } = &mut self.dialog {
                    draft.clear();
                }
            }
            SignAction::Save => {
                self.commit_active();
                surface.capture_cursor();
            }
            SignAction::Cancel => {
                self.close_discarding();
                surface.capture_cursor();
            }
        }
    }

    fn handle_key(&mut self, code: KeyCode, surface: &dyn PlatformSurface, _avatar: &mut dyn Avatar) {
        match code {
            KeyCode::Escape => self.close_escape(surface),
            KeyCode::Backspace => {
                if let SignDialog::Open { draft, .. } = &mut self.dialog {
                    draft.pop();
                }
            }
            KeyCode::Enter | KeyCode::NumpadEnter => self.append_newline(),
            KeyCode::Tab => {
                if let SignDialog::Open { tone, .. } = &mut self.dialog {
                    *tone = tone.next();
                }
            }
            KeyCode::F2 => {
                self.commit_active();
                surface.capture_cursor();
            }
            _ => {}
        }
    }
}

impl OverlayStream for WallDisplayOverlay {
    fn handle_text(&mut self, text: &str) {
        let SignDialog::Open { draft, .. } = &mut self.dialog else {
            return;
        };
        for ch in text.chars() {
            if draft.chars().count() >= MAX_SIGN_CHARS {
                break;
            }
            if SignInscription::printable(ch) {
                draft.push(ch);
            }
        }
    }

    fn sync_viewport(&mut self, frame: DisplayFrame) {
        self.frame = frame;
    }
}

impl OverlayWorldSync for WallDisplayOverlay {
    fn sync_world(&mut self, _avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        for (probe, anchor, inscription) in self.pending.drain(..) {
            let _ = world.inscribe_display(probe, anchor, inscription);
        }
    }
}

impl OverlayStage for WallDisplayOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        _avatar: &dyn Avatar,
        frame: DisplayFrame,
        backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        backdrop(pass);
        self.draw_panel(pass, frame);
    }

    #[cfg(test)]
    fn emit_active_ui(
        &self,
        _avatar: &dyn Avatar,
        target: &mut dyn MeshTarget,
        backdrop: &mut dyn FnMut(&mut dyn MeshTarget),
    ) {
        backdrop(target);
        if let SignDialog::Open { ref draft, tone, cursor, .. } = self.dialog {
            SignDialogPanel::new(draft, tone, cursor, self.frame).emit(target);
        }
    }
}
