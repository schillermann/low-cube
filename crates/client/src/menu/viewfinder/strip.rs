use glam::Mat4;

/// Polymorphic slot identity within a top-right multi-camera preview strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripSlot {
    Intercom,
    Camera(u8),
}

/// Polymorphic Intercom portrait state distinguishing absent, cockpit-gaze, and gimbal-tracked busts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IntercomPortrait {
    Absent,
    CockpitGaze,
    Gimbal(f32, f32),
}

impl IntercomPortrait {
    pub fn project(
        self,
        gaze_angles: impl FnOnce() -> (f32, f32),
        emit: impl FnOnce((f32, f32)) -> Mat4,
    ) -> Option<Mat4> {
        match self {
            Self::Absent => None,
            Self::CockpitGaze => Some(emit(gaze_angles())),
            Self::Gimbal(yaw, pitch) => Some(emit((yaw, pitch))),
        }
    }
}

/// Shared NDC geometry for the top-right multi-camera preview strip (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct PreviewStripLayout {
    slot_count: u8,
    inv_aspect: f32,
}

impl PreviewStripLayout {
    pub const MAX_CAMERAS: u8 = 8;
    pub const MAX_SLOTS: u8 = Self::MAX_CAMERAS + 1;
    pub const TILE_ASPECT: f32 = 1.62;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(slot_count: u8, inv_aspect: f32) -> Self {
        Self { slot_count, inv_aspect }
    }

    pub fn inv_aspect(aspect: f32) -> f32 {
        (1.0 / aspect.max(0.5)).clamp(0.25, 1.5)
    }

    pub fn slot_bounds(self, slot: u8) -> (f32, f32, f32, f32) {
        let ux = self.inv_aspect;
        let tile_h = 0.096;
        let tile_w = tile_h * Self::TILE_ASPECT * ux;
        let gap_x = 0.020 * ux;
        let gap_y = 0.024;
        let max_cols = 4u8;
        let total = self.slot_count.max(1);
        let row = slot / max_cols;
        let col = slot % max_cols;
        let cols_in_row = (total - row * max_cols).min(max_cols);
        let row_w = f32::from(cols_in_row) * tile_w + f32::from(cols_in_row.saturating_sub(1)) * gap_x;
        let x0 = 0.968 - row_w + f32::from(col) * (tile_w + gap_x);
        let bar_y = 0.892 - f32::from(row) * (tile_h + gap_y);
        (x0, bar_y - tile_h * 0.5, x0 + tile_w, bar_y + tile_h * 0.5)
    }
}

/// Focused contract for composable camera-strip slot layouts and channel cycling.
pub trait StripDeck {
    fn slot_count(&self) -> u8;
    fn next_channel(&self, current: u8, forward: bool) -> u8;
    fn visit_slots(
        &self,
        first_slot: u8,
        layout: PreviewStripLayout,
        visit: &mut dyn FnMut(StripSlot, (f32, f32, f32, f32)),
    );

    fn present_slots(
        &self,
        inv_aspect: f32,
        visit: &mut dyn FnMut(StripSlot, (f32, f32, f32, f32)),
    ) {
        let slots = self.slot_count();
        if slots > 0 {
            self.visit_slots(0, PreviewStripLayout::from_parts(slots, inv_aspect), visit);
        }
    }
}

/// Exterior-only multi-camera strip covering physical hull cameras `1..=cameras` (`1` private field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraStrip {
    cameras: u8,
}

impl CameraStrip {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(cameras: u8) -> Self {
        Self { cameras }
    }
}

impl StripDeck for CameraStrip {
    fn slot_count(&self) -> u8 {
        self.cameras.min(PreviewStripLayout::MAX_CAMERAS)
    }

    fn next_channel(&self, current: u8, forward: bool) -> u8 {
        let count = self.slot_count();
        if count == 0 {
            return 0;
        }
        let cur = current.saturating_sub(1) % count;
        let next = if forward { (cur + 1) % count } else { (cur + count - 1) % count };
        next + 1
    }

    fn visit_slots(
        &self,
        first_slot: u8,
        layout: PreviewStripLayout,
        visit: &mut dyn FnMut(StripSlot, (f32, f32, f32, f32)),
    ) {
        for idx in 0..self.slot_count() {
            visit(StripSlot::Camera(idx + 1), layout.slot_bounds(first_slot + idx));
        }
    }
}

/// `StripDeck` decorator prepending the Slot-0 3D Intercom portrait before an inner strip (`1` private field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntercomStrip<S> {
    origin: S,
}

impl<S> IntercomStrip<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S) -> Self {
        Self { origin }
    }
}

impl<S: StripDeck> StripDeck for IntercomStrip<S> {
    fn slot_count(&self) -> u8 {
        let inner = self.origin.slot_count();
        if inner == 0 { 0 } else { inner.saturating_add(1).min(PreviewStripLayout::MAX_SLOTS) }
    }

    fn next_channel(&self, current: u8, forward: bool) -> u8 {
        let total = self.slot_count();
        if total == 0 {
            return 0;
        }
        if forward { (current + 1) % total } else { (current + total - 1) % total }
    }

    fn visit_slots(
        &self,
        first_slot: u8,
        layout: PreviewStripLayout,
        visit: &mut dyn FnMut(StripSlot, (f32, f32, f32, f32)),
    ) {
        if self.origin.slot_count() == 0 {
            return;
        }
        visit(StripSlot::Intercom, layout.slot_bounds(first_slot));
        self.origin.visit_slots(first_slot + 1, layout, visit);
    }
}

/// Stack-allocated `StripDeck` dispatch uniting exterior-only `CameraStrip` and decorated `IntercomStrip`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundStrip {
    Exterior(CameraStrip),
    Intercom(IntercomStrip<CameraStrip>),
}

impl BoundStrip {
    pub const fn exterior(cameras: u8) -> Self {
        Self::Exterior(CameraStrip::new(cameras))
    }

    pub const fn with_intercom(cameras: u8) -> Self {
        Self::Intercom(IntercomStrip::new(CameraStrip::new(cameras)))
    }

    pub const fn portrait(self, gimbal: Option<(f32, f32)>) -> IntercomPortrait {
        match self {
            Self::Exterior(_) => IntercomPortrait::Absent,
            Self::Intercom(_) => match gimbal {
                Some((yaw, pitch)) => IntercomPortrait::Gimbal(yaw, pitch),
                None => IntercomPortrait::CockpitGaze,
            },
        }
    }
}

impl StripDeck for BoundStrip {
    fn slot_count(&self) -> u8 {
        match self {
            Self::Exterior(strip) => strip.slot_count(),
            Self::Intercom(strip) => strip.slot_count(),
        }
    }

    fn next_channel(&self, current: u8, forward: bool) -> u8 {
        match self {
            Self::Exterior(strip) => strip.next_channel(current, forward),
            Self::Intercom(strip) => strip.next_channel(current, forward),
        }
    }

    fn visit_slots(
        &self,
        first_slot: u8,
        layout: PreviewStripLayout,
        visit: &mut dyn FnMut(StripSlot, (f32, f32, f32, f32)),
    ) {
        match self {
            Self::Exterior(strip) => strip.visit_slots(first_slot, layout, visit),
            Self::Intercom(strip) => strip.visit_slots(first_slot, layout, visit),
        }
    }
}
