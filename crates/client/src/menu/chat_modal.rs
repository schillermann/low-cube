use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;
use engine::{BlendPassMode, FramePass, QuadBatch};
use world::{MeshTarget, PlanetaryWorld, ProximityUtterance, Quad};
use crate::avatar::Avatar;
use crate::controls::InputTrigger;
use crate::surface::{DisplayFrame, PlatformSurface};
use super::glyph::PixelStamp;
use super::{OverlayGate, OverlayInput, OverlayStage, OverlayStream, OverlayWorldSync};

const FEED_LINE_CAP: usize = 6;
const FEED_TTL_SECS: f32 = 12.0;
const DRAFT_CHAR_CAP: usize = 64;

/// Immutable single-row proximity chat banner pairing a translucent backdrop with left-aligned pixel ink (`4` fields).
struct ChatBanner<'a> {
    bounds: [f32; 4],
    backdrop: (Vec3, f32),
    ink: PixelStamp,
    text: &'a str,
}

impl<'a> ChatBanner<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(bounds: [f32; 4], backdrop: (Vec3, f32), ink: PixelStamp, text: &'a str) -> Self {
        Self { bounds, backdrop, ink, text }
    }

    fn emit(&self, text_left_x: f32, target: &mut dyn MeshTarget) {
        let [x0, y0, x1, y1] = self.bounds;
        let (color, alpha) = self.backdrop;
        target.push_quad(Quad::glowing(
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x1, y0, 0.0),
            Vec3::new(x1, y1, 0.0),
            Vec3::new(x0, y1, 0.0),
            Vec3::new(0.0, 0.0001, 1.0),
            color,
            -alpha.clamp(0.05, 0.95),
        ));
        if !self.text.is_empty() {
            self.ink.emit_left(self.text, text_left_x, (y0 + y1) * 0.5, target);
        }
    }
}

/// Polymorphic proximity chat input state avoiding `Option<String>` fields.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ChatCompose {
    Idle,
    Composing { draft: String, swallow_open_char: bool },
}

/// Pure-OOP `WorldOverlay` providing local proximity text chat (`Enter` / `T`) without global server spam (`3` fields).
pub struct ProximityChatOverlay {
    compose: ChatCompose,
    feed: Vec<(String, f32)>,
    outbox: Vec<String>,
}

impl ProximityChatOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(compose: ChatCompose, feed: Vec<(String, f32)>, outbox: Vec<String>) -> Self {
        Self { compose, feed, outbox }
    }

    pub const fn idle() -> Self {
        Self::new(ChatCompose::Idle, Vec::new(), Vec::new())
    }

    const fn composing(&self) -> bool {
        matches!(self.compose, ChatCompose::Composing { .. })
    }

    fn append_feed(&mut self, line: String) {
        if self.feed.len() >= FEED_LINE_CAP {
            self.feed.remove(0);
        }
        self.feed.push((line, FEED_TTL_SECS));
    }

    fn emit_overlay(&self, frame: DisplayFrame, target: &mut dyn MeshTarget) {
        let (sx, sy) = frame.dialog_canvas().scale();
        let box_x1 = -0.96 + 1.08 * sx;
        let text_x = -0.96 + 0.02 * sx;
        let mut y = -0.88 + 0.14 * sy;
        if let ChatCompose::Composing { ref draft, .. } = self.compose {
            let prompt = format!("NEARBY: {draft}_");
            ChatBanner::new(
                [-0.96, -0.88, box_x1, -0.88 + 0.08 * sy],
                (Vec3::new(0.05, 0.08, 0.12), 0.78),
                PixelStamp::new(0.0044 * sx, 0.0076 * sy, Vec3::new(0.42, 0.96, 0.88)),
                &prompt,
            )
            .emit(text_x, target);
        }
        for (line, ttl) in self.feed.iter().rev() {
            let fade = (*ttl / 2.5).clamp(0.25, 1.0);
            ChatBanner::new(
                [-0.96, y - 0.028 * sy, box_x1, y + 0.028 * sy],
                (Vec3::new(0.04, 0.06, 0.09), 0.48 * fade),
                PixelStamp::new(0.0044 * sx, 0.0076 * sy, Vec3::new(0.92, 0.95, 0.98) * fade),
                line,
            )
            .emit(text_x, target);
            y += 0.064 * sy;
        }
    }

    fn draw_hud(&self, pass: &mut dyn FramePass, frame: DisplayFrame) {
        if !self.composing() && self.feed.is_empty() {
            return;
        }
        let mut ui_batch = QuadBatch::with_quad_capacity(512);
        self.emit_overlay(frame, &mut ui_batch);
        pass.select_blend(BlendPassMode::OverlayHud);
        pass.bind_camera(Mat4::IDENTITY, Vec3::Z);
        pass.stream_quads(&ui_batch);
        pass.select_blend(BlendPassMode::OpaqueDepth);
    }
}

impl OverlayGate for ProximityChatOverlay {
    fn open(&self) -> bool { self.composing() }
    fn accepts_text(&self) -> bool { self.composing() }

    fn toggle_trigger(
        &mut self,
        trigger: InputTrigger,
        _surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        _world: &dyn PlanetaryWorld,
    ) -> bool {
        if self.composing() || avatar.satchel_open() || avatar.typing_text() {
            return false;
        }
        if matches!(trigger, InputTrigger::Key(KeyCode::Enter | KeyCode::KeyT)) {
            let swallow = matches!(trigger, InputTrigger::Key(KeyCode::KeyT));
            self.compose = ChatCompose::Composing { draft: String::new(), swallow_open_char: swallow };
            return true;
        }
        false
    }
}

impl OverlayInput for ProximityChatOverlay {
    fn close_escape(&mut self, surface: &dyn PlatformSurface) {
        self.compose = ChatCompose::Idle;
        surface.capture_cursor();
    }

    fn handle_key(&mut self, code: KeyCode, _surface: &dyn PlatformSurface, _avatar: &mut dyn Avatar) {
        let ChatCompose::Composing { ref mut draft, ref mut swallow_open_char } = self.compose else {
            return;
        };
        *swallow_open_char = false;
        match code {
            KeyCode::Backspace => {
                let _ = draft.pop();
            }
            KeyCode::Enter | KeyCode::NumpadEnter => {
                let trimmed = draft.trim().to_string();
                self.compose = ChatCompose::Idle;
                if !trimmed.is_empty() {
                    self.append_feed(format!("YOU: {trimmed}"));
                    self.outbox.push(trimmed);
                }
            }
            KeyCode::Escape => {
                self.compose = ChatCompose::Idle;
            }
            _ => {}
        }
    }
}

impl OverlayStream for ProximityChatOverlay {
    fn handle_text(&mut self, text: &str) {
        let ChatCompose::Composing { ref mut draft, ref mut swallow_open_char } = self.compose else {
            return;
        };
        if *swallow_open_char {
            *swallow_open_char = false;
            if text.eq_ignore_ascii_case("t") {
                return;
            }
        }
        for ch in text.chars() {
            if !ch.is_control() && draft.chars().count() < DRAFT_CHAR_CAP {
                draft.push(ch);
            }
        }
    }

    fn step(&mut self, dt: f32) {
        for (_, ttl) in &mut self.feed {
            *ttl -= dt.max(0.0);
        }
        self.feed.retain(|(_, ttl)| *ttl > 0.0);
    }
}

impl OverlayWorldSync for ProximityChatOverlay {
    fn sync_world(&mut self, _avatar: &dyn Avatar, world: &mut dyn PlanetaryWorld) {
        for msg in self.outbox.drain(..) {
            world.utter_nearby(&msg);
        }
        let mut incoming: Vec<ProximityUtterance> = Vec::new();
        world.drain_utterances(&mut incoming);
        for utterance in incoming {
            self.append_feed(utterance.formatted_line());
        }
    }
}

impl OverlayStage for ProximityChatOverlay {
    fn draw_active(
        &self,
        pass: &mut dyn FramePass,
        _avatar: &dyn Avatar,
        frame: DisplayFrame,
        backdrop: &mut dyn FnMut(&mut dyn FramePass),
    ) {
        backdrop(pass);
        self.draw_hud(pass, frame);
    }

    fn draw_passive(&self, pass: &mut dyn FramePass, _avatar: &dyn Avatar, frame: DisplayFrame) {
        self.draw_hud(pass, frame);
    }

    #[cfg(test)]
    fn emit_active_ui(
        &self,
        _avatar: &dyn Avatar,
        target: &mut dyn MeshTarget,
        backdrop: &mut dyn FnMut(&mut dyn MeshTarget),
    ) {
        backdrop(target);
        self.emit_overlay(DisplayFrame::hd(), target);
    }

    #[cfg(test)]
    fn emit_passive_ui(&self, _avatar: &dyn Avatar, target: &mut dyn MeshTarget) {
        if !self.feed.is_empty() {
            self.emit_overlay(DisplayFrame::hd(), target);
        }
    }
}
