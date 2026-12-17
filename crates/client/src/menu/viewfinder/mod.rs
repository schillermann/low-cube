mod strip;

use glam::Vec3;
use world::{MeshTarget, OpticMount};
use super::glyph::PixelStamp;
use super::widget::ScreenBounds;

pub use self::strip::{
    BoundStrip, IntercomPortrait, PreviewStripLayout, StripDeck, StripSlot,
};

/// Polymorphic active channel selection across cockpit sight and hull camera pods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveChannel {
    Cockpit,
    Camera(u8, OpticMount),
}

impl ActiveChannel {
    const fn slot_index(self) -> u8 {
        match self {
            Self::Cockpit => 0,
            Self::Camera(index, _) => index,
        }
    }
}

/// Polymorphic flight-guidance telemetry state displayed in the rocket nose camera viewfinder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidanceReadout {
    Absent,
    Engaged,
    Manual,
}

/// Multi-camera viewfinder frame renderer delegating slot layout to any `StripDeck` (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct ViewfinderHud<D> {
    deck: D,
    active: ActiveChannel,
    guidance: GuidanceReadout,
    inv_aspect: f32,
}

impl<D> ViewfinderHud<D> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(
        deck: D,
        active: ActiveChannel,
        guidance: GuidanceReadout,
        inv_aspect: f32,
    ) -> Self {
        Self { deck, active, guidance, inv_aspect }
    }

    pub fn new(deck: D, active: ActiveChannel, guidance: GuidanceReadout, aspect: f32) -> Self {
        Self::from_parts(deck, active, guidance, PreviewStripLayout::inv_aspect(aspect))
    }
}

impl<D: StripDeck> ViewfinderHud<D> {
    pub fn emit(&self, target: &mut dyn MeshTarget) {
        let active_slot = self.active.slot_index();
        let mut emitted = false;
        self.deck.present_slots(self.inv_aspect, &mut |slot, bounds| {
            emitted = true;
            match slot {
                StripSlot::Intercom => self.emit_intercom_frame(bounds, active_slot == 0, target),
                StripSlot::Camera(cam_index) => {
                    if cam_index == active_slot {
                        self.emit_active_camera_badge(bounds, target);
                    } else {
                        self.emit_inactive_window(bounds, Vec3::new(0.26, 0.36, 0.48), target);
                    }
                }
            }
        });
        if emitted && matches!(self.active, ActiveChannel::Camera(_, OpticMount::RocketNose)) {
            self.emit_nose_guidance_hud(target);
        }
    }

    fn emit_nose_guidance_hud(&self, target: &mut dyn MeshTarget) {
        let engaged = match self.guidance {
            GuidanceReadout::Absent => return,
            GuidanceReadout::Engaged => true,
            GuidanceReadout::Manual => false,
        };
        let ux = self.inv_aspect;
        let (x0, y0, x1, y1) = (-0.385 * ux, 0.852, 0.385 * ux, 0.932);
        let cy = (y0 + y1) * 0.5;
        let (rim, lamp, lamp_rim, text_col, label) = if engaged {
            (
                Vec3::new(0.24, 0.94, 0.68),
                Vec3::new(0.18, 0.98, 0.56),
                Vec3::new(0.05, 0.24, 0.14),
                Vec3::new(0.66, 1.00, 0.84),
                "FLIGHT COMPUTER: ON",
            )
        } else {
            (
                Vec3::new(0.98, 0.46, 0.18),
                Vec3::new(0.98, 0.26, 0.18),
                Vec3::new(0.26, 0.06, 0.05),
                Vec3::new(1.00, 0.70, 0.34),
                "FLIGHT COMPUTER: OFF",
            )
        };
        ScreenBounds::new(x0, y0, x1, y1).emit_fill(Vec3::new(0.04, 0.09, 0.15), target);
        ScreenBounds::new(x0, y0, x1, y1).emit_outline(rim, 0.0042 * ux, 0.0042, target);
        let dot_x = x0 + 0.036 * ux;
        ScreenBounds::new(dot_x - 0.011 * ux, cy - 0.011, dot_x + 0.011 * ux, cy + 0.011)
            .emit_framed(lamp, lamp_rim, 0.0020, target);
        PixelStamp::new(0.0062 * ux, 0.0086, text_col).emit_centered(label, 0.020 * ux, cy, target);
    }

    fn emit_intercom_frame(
        &self,
        (x0, y0, x1, y1): (f32, f32, f32, f32),
        selected: bool,
        target: &mut dyn MeshTarget,
    ) {
        if !selected {
            self.emit_inactive_window((x0, y0, x1, y1), Vec3::new(0.24, 0.44, 0.56), target);
            return;
        }
        let ux = self.inv_aspect;
        let (bx, by) = (0.0048 * ux, 0.0048);
        ScreenBounds::new(x0, y0, x1, y1).emit_outline(Vec3::new(0.76, 0.94, 1.00), bx, by, target);
        ScreenBounds::new(x0 - bx, y0 - by, x1 + bx, y1 + by).emit_outline(
            Vec3::new(0.04, 0.08, 0.14),
            0.0024 * ux,
            0.0024,
            target,
        );
        ScreenBounds::new(x0, y0 - by - 0.007, x1, y0 - by - 0.002)
            .emit_fill(Vec3::new(0.98, 0.84, 0.28), target);
    }

    fn emit_inactive_window(
        &self,
        (x0, y0, x1, y1): (f32, f32, f32, f32),
        rim_color: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let ux = self.inv_aspect;
        let (bx, by) = (0.0028 * ux, 0.0028);
        ScreenBounds::new(x0, y0, x1, y1).emit_outline(rim_color, bx, by, target);
        ScreenBounds::new(x0 - bx, y0 - by, x1 + bx, y1 + by).emit_outline(
            Vec3::new(0.03, 0.05, 0.09),
            0.0018 * ux,
            0.0018,
            target,
        );
    }

    fn emit_active_camera_badge(&self, (x0, y0, x1, y1): (f32, f32, f32, f32), target: &mut dyn MeshTarget) {
        let ActiveChannel::Camera(index, mount) = self.active else {
            return;
        };
        let ux = self.inv_aspect;
        let inner = ScreenBounds::new(x0, y0, x1, y1);
        let (bx, by) = (0.0048 * ux, 0.0048);
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);

        inner.emit_fill(Vec3::new(0.05, 0.11, 0.18), target);
        inner.emit_outline(Vec3::new(0.38, 0.94, 1.00), bx, by, target);
        ScreenBounds::new(x0 - bx, y0 - by, x1 + bx, y1 + by).emit_outline(
            Vec3::new(0.04, 0.08, 0.14),
            0.0024 * ux,
            0.0024,
            target,
        );
        ScreenBounds::new(x0, y0 - by - 0.007, x1, y0 - by - 0.002)
            .emit_fill(Vec3::new(0.98, 0.84, 0.28), target);

        let top_y = cy + 0.020;
        let dot_x = x0 + 0.025 * ux;
        ScreenBounds::new(dot_x - 0.007 * ux, top_y - 0.007, dot_x + 0.007 * ux, top_y + 0.007)
            .emit_framed(Vec3::new(0.98, 0.22, 0.20), Vec3::new(0.24, 0.05, 0.06), 0.0016, target);
        let cam_label = format!("CAM {index}");
        PixelStamp::new(0.0052 * ux, 0.0064, Vec3::new(0.76, 0.90, 0.98))
            .emit_centered(&cam_label, cx + 0.015 * ux, top_y, target);
        PixelStamp::new(0.0056 * ux, 0.0072, Vec3::new(0.42, 0.94, 1.00))
            .emit_centered(mount.label(), cx, cy - 0.019, target);
    }
}

#[cfg(test)]
mod tests {
    use world::{MeshTarget, OpticMount, Quad};
    use super::strip::{CameraStrip, IntercomStrip};
    use super::*;

    struct StripBoundsProbe(Vec<(f32, f32)>);

    impl MeshTarget for StripBoundsProbe {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, _, v2, _, _, _| self.0.push(((v0.x + v2.x) * 0.5, (v0.y + v2.y) * 0.5)));
        }
    }

    #[test]
    fn camera_strip_omits_intercom_and_intercom_decorator_prepends_slot_zero() {
        let aspect = 16.0 / 9.0;
        let exterior = CameraStrip::new(2);
        let intercom = IntercomStrip::new(exterior);
        assert_eq!(exterior.slot_count(), 2);
        assert_eq!(intercom.slot_count(), 3);
        assert_eq!(exterior.next_channel(1, true), 2);
        assert_eq!(exterior.next_channel(2, true), 1);
        assert_eq!(intercom.next_channel(2, true), 0);
        assert_eq!(intercom.next_channel(0, true), 1);

        let leftmost_x = PreviewStripLayout::from_parts(2, PreviewStripLayout::inv_aspect(aspect))
            .slot_bounds(0)
            .0;
        let mut cam_only = StripBoundsProbe(Vec::new());
        ViewfinderHud::new(exterior, ActiveChannel::Camera(1, OpticMount::RocketNose), GuidanceReadout::Absent, aspect)
            .emit(&mut cam_only);
        assert!(
            cam_only.0.iter().all(|(x, _)| *x >= leftmost_x - 0.01),
            "CameraStrip(2) must not emit an Intercom slot to the left of slot 0"
        );

        let mut decorated = StripBoundsProbe(Vec::new());
        ViewfinderHud::new(intercom, ActiveChannel::Camera(1, OpticMount::RocketNose), GuidanceReadout::Absent, aspect)
            .emit(&mut decorated);
        assert!(
            decorated.0.iter().any(|(x, _)| *x < leftmost_x - 0.02),
            "IntercomStrip decorator must prepend Slot 0 to the left of the camera strip"
        );
    }
}
