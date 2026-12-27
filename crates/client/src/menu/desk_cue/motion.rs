use glam::{Vec2, Vec3};
use world::{DeskControlCue, MeshTarget};
use crate::surface::DisplayFrame;
use super::super::glyph::{FittedInk, PixelStamp, TextInk};
use super::super::orrery_hud::HudPen;
use super::super::visor_box::{CalloutWash, VisorAperture, VisorBox, VisorContent, VisorSkin, VisorSpan};
use super::visor_ink::{AxisEmblem, VisorInk, SHADOW_INK};

const SUB_INK: Vec3 = Vec3::new(0.88, 0.95, 1.00);
const TAG_INK: Vec3 = Vec3::new(0.36, 0.94, 1.00);
const AMBER_INK: Vec3 = Vec3::new(1.00, 0.78, 0.24);
const CYAN_INK: Vec3 = Vec3::new(0.36, 0.94, 1.00);
const EMERALD_INK: Vec3 = Vec3::new(0.34, 0.96, 0.64);
const MUTED_INK: Vec3 = Vec3::new(0.58, 0.72, 0.84);
const LOCK_HALF: f32 = 0.044;

/// Declarative telemetry copy and optical styling for one crane console control (`4` fields).
#[derive(Clone, Copy)]
pub(super) struct CalloutProfile {
    title: &'static str,
    hint: &'static str,
    status: &'static str,
    emblem: (Vec3, AxisEmblem),
}

impl CalloutProfile {
    pub(super) const fn for_cue(cue: DeskControlCue) -> Self {
        match cue {
            DeskControlCue::HoistStick => Self {
                title: "HOIST JOYSTICK",
                hint: "CLICK / WHEEL: UP / DOWN",
                status: "AXIS: VERTICAL LIFT",
                emblem: (AMBER_INK, AxisEmblem::VerticalLift),
            },
            DeskControlCue::ReachStick => Self {
                title: "REACH JOYSTICK",
                hint: "CLICK / WHEEL: EXTEND / RETRACT",
                status: "AXIS: BOOM EXTENSION",
                emblem: (CYAN_INK, AxisEmblem::HorizontalReach),
            },
            DeskControlCue::SlewStick => Self {
                title: "SLEW JOYSTICK",
                hint: "CLICK / WHEEL: ROTATE 90 DEG",
                status: "AXIS: 90 DEG TURNTABLE",
                emblem: (EMERALD_INK, AxisEmblem::SlewTurn),
            },
            DeskControlCue::MagLockDock => Self {
                title: "DOCK BUTTON",
                hint: "CLICK: DOCK CRAFT TO CRANE",
                status: "MAG-LOCK: TARGET IN RANGE",
                emblem: (EMERALD_INK, AxisEmblem::ClampIn),
            },
            DeskControlCue::MagLockUndock => Self {
                title: "UNDOCK BUTTON",
                hint: "CLICK: RELEASE CRAFT FROM CRANE",
                status: "MAG-LOCK: CRAFT CLAMPED",
                emblem: (AMBER_INK, AxisEmblem::ClampOut),
            },
            DeskControlCue::MagLockNoTarget => Self {
                title: "DOCK BUTTON",
                hint: "NO CRAFT WITHIN 8.5M",
                status: "MAG-LOCK: STANDBY",
                emblem: (MUTED_INK, AxisEmblem::StandbyPip),
            },
        }
    }
}

/// `VisorSkin` decorator adding 3D-anchored lock-on brackets and a 45° diagonal tether around `CalloutWash` (`4` fields).
#[derive(Clone, Copy)]
struct TetheredCalloutSkin {
    inner: CalloutWash,
    origin: Vec2,
    knee_y: f32,
    accent: Vec3,
}

impl TetheredCalloutSkin {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(inner: CalloutWash, origin: Vec2, knee_y: f32, accent: Vec3) -> Self {
        Self { inner, origin, knee_y, accent }
    }
}

impl VisorSkin for TetheredCalloutSkin {
    fn emit_backdrop(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        content: &dyn VisorContent,
        target: &mut dyn MeshTarget,
    ) {
        let pen = HudPen::new(self.origin, inv_aspect);
        let ink = VisorInk::new(pen, self.accent, 0.96);
        let start = pen.step_ndc(self.origin, Vec2::new(LOCK_HALF, LOCK_HALF));
        ink.lock_brackets(self.origin, LOCK_HALF, 0.017, target);
        ink.beam(start, aperture.scale_span(span).left_anchor_at(self.knee_y), 0.0020, target);
        self.inner.emit_backdrop(span, aperture, inv_aspect, content, target);
    }

    fn emit_corners(
        &self,
        span: VisorSpan,
        aperture: VisorAperture,
        inv_aspect: f32,
        target: &mut dyn MeshTarget,
    ) {
        self.inner.emit_corners(span, aperture, inv_aspect, target);
    }
}

/// Named `VisorContent` object rendering the crane divider beam, accent bar, emblem, and cascading telemetry (`4` fields).
#[derive(Clone, Copy)]
struct CalloutReadout {
    cue: DeskControlCue,
    knee: Vec2,
    end_x: f32,
    frame: DisplayFrame,
}

impl CalloutReadout {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(cue: DeskControlCue, knee: Vec2, end_x: f32, frame: DisplayFrame) -> Self {
        Self { cue, knee, end_x, frame }
    }
}

impl VisorContent for CalloutReadout {
    fn emit(&self, aperture: VisorAperture, target: &mut dyn MeshTarget) {
        let profile = CalloutProfile::for_cue(self.cue);
        let (accent, emblem) = profile.emblem;
        let ux = self.frame.inv_aspect();
        let gain = self.frame.hud_text_gain(0.0054, 12.0);
        let pen = HudPen::with_gain(self.knee, ux, gain);
        let content_ink = VisorInk::new(pen, accent, aperture.content_fade());

        content_ink.beam(self.knee, Vec2::new(self.end_x, self.knee.y), 0.0020, target);
        content_ink.pip(self.knee, 0.0046, target);

        let bar_x = self.knee.x + 0.015 * ux;
        content_ink.beam(Vec2::new(bar_x, self.knee.y + 0.014), Vec2::new(bar_x, self.knee.y + 0.056), 0.0032, target);

        let title_x = self.knee.x + 0.032 * ux;
        let emblem_center = Vec2::new((self.end_x - 0.026 * ux).max(title_x + 0.06 * ux), self.knee.y + 0.035);
        let title_fade = aperture.cascade_fade(0.12, 0.36);
        if title_fade > 0.0 {
            let title_avail = (emblem_center.x - title_x - 0.026 * ux).max(0.08);
            FittedInk::new(PixelStamp::metric(0.0054 * gain, ux, accent * title_fade), title_avail)
                .emit_left(profile.title, title_x, self.knee.y + 0.036, target);
            emblem.emit(emblem_center, VisorInk::new(pen, accent, title_fade), target);
        }

        let hint_x = self.knee.x + 0.018 * ux;
        let hint_avail = (self.end_x - hint_x - 0.010 * ux).max(0.08);
        let hint_fade = aperture.cascade_fade(0.34, 0.36);
        if hint_fade > 0.0 {
            FittedInk::new(PixelStamp::metric(0.0041 * gain, ux, SUB_INK * hint_fade), hint_avail)
                .emit_left(profile.hint, hint_x, self.knee.y - 0.028, target);
        }

        let status_fade = aperture.cascade_fade(0.56, 0.36);
        if status_fade > 0.0 {
            let tag_col = if matches!(self.cue, DeskControlCue::MagLockNoTarget) { MUTED_INK } else { TAG_INK };
            FittedInk::new(PixelStamp::metric(0.0033 * gain, ux, tag_col * status_fade), hint_avail)
                .emit_left(profile.status, hint_x, self.knee.y - 0.064, target);
        }
    }
}

/// World-anchored crane callout assembling `TetheredCalloutSkin`, `CalloutReadout`, and `VisorBox` (`3` fields).
#[derive(Clone, Copy)]
pub(super) struct CalloutMotion {
    cue: DeskControlCue,
    phase: f32,
    frame: DisplayFrame,
}

impl CalloutMotion {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(cue: DeskControlCue, phase: f32, frame: DisplayFrame) -> Self {
        Self { cue, phase, frame }
    }

    pub(super) fn emit(self, origin: Vec2, target: &mut dyn MeshTarget) {
        let aperture = VisorAperture::callout(self.phase);
        let accent = CalloutProfile::for_cue(self.cue).emblem.0;
        let ux = self.frame.inv_aspect();
        let pen = HudPen::new(origin, ux);
        let raw_knee = pen.step_ndc(origin, Vec2::new(0.145, 0.145));
        let knee = Vec2::new(raw_knee.x.min(0.46), raw_knee.y.clamp(-0.74, 0.84));
        let end_x = (knee.x + 0.58 * ux).min(0.95);
        let span = VisorSpan::from_edges(knee.x, knee.y - 0.088, end_x, knee.y + 0.068);
        let skin = TetheredCalloutSkin::new(CalloutWash::new(SHADOW_INK, accent), origin, knee.y, accent);
        let content = CalloutReadout::new(self.cue, knee, end_x, self.frame);
        VisorBox::new(span, aperture, &skin, ux).emit(&content, target);
    }
}
