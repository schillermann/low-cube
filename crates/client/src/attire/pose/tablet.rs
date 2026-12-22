use glam::Vec3;
use super::super::limb::LimbFrame;

const STOW_SPLIT: f32 = 0.45;
const TRANSITION_RATE: f32 = 3.0;

/// Normalized two-phase tablet animation state: Phase 1 (`0.0..0.45`) stows the right hand, Phase 2 (`0.45..1.0`) lifts the tablet (`1` field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabletPresentation {
    progress: f32,
}

impl TabletPresentation {
    /// Primary constructor doing nothing except assigning the progress field.
    pub const fn new(progress: f32) -> Self {
        Self { progress }
    }

    pub const fn clamped(progress: f32) -> Self {
        let bounded = if progress < 0.0 {
            0.0
        } else if progress > 1.0 {
            1.0
        } else {
            progress
        };
        Self::new(bounded)
    }

    pub const fn stowed() -> Self {
        Self::new(0.0)
    }

    pub const fn raised() -> Self {
        Self::new(1.0)
    }

    pub fn step_toward(self, open: bool, dt: f32) -> Self {
        let step = dt.max(0.0) * TRANSITION_RATE;
        let next = if open {
            (self.progress + step).min(1.0)
        } else {
            (self.progress - step).max(0.0)
        };
        Self::clamped(next)
    }

    pub const fn dominant(self, other: Self) -> Self {
        if other.progress > self.progress { other } else { self }
    }

    pub const fn active(self) -> bool {
        self.progress > 0.001
    }

    pub const fn right_hand_stowed(self) -> bool {
        self.progress >= STOW_SPLIT
    }

    pub const fn tablet_visible(self, open: bool) -> bool {
        open || self.progress > STOW_SPLIT
    }

    pub fn stow_weight(self) -> f32 {
        smoothstep((self.progress / STOW_SPLIT).clamp(0.0, 1.0))
    }

    pub fn raise_weight(self) -> f32 {
        smoothstep(((self.progress - STOW_SPLIT) / (1.0 - STOW_SPLIT)).clamp(0.0, 1.0))
    }
}

/// Polymorphic contract resolving the 3D `LimbFrame` of a handheld glass tablet.
pub trait TabletFrame {
    fn frame(&self) -> LimbFrame;
}

/// Leaf `TabletFrame` anchoring a glass tablet at its resting eye-level reading offset (`2` fields).
#[derive(Clone, Copy)]
pub struct ReadingTabletFrame {
    view_frame: LimbFrame,
    offset: Vec3,
}

impl ReadingTabletFrame {
    pub const BASE_DISTANCE: f32 = 0.44;
    pub const CAMERA_FOV_DEG: f32 = 65.0;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(view_frame: LimbFrame, offset: Vec3) -> Self {
        Self { view_frame, offset }
    }

    /// Physical reading distance placing any 3D hand-tablet at consistent logical screen size under the 65° human-eye lens.
    pub fn reading_distance(canvas: crate::menu::AspectCanvas) -> f32 {
        let (_, sy) = canvas.scale();
        Self::BASE_DISTANCE / sy
    }

    /// Resting `(half_width, half_height)` in meters on the 720p reference tablet plane under the 65° human-eye lens.
    pub fn reference_half_extents() -> (f32, f32) {
        let half_h = Self::BASE_DISTANCE * (Self::CAMERA_FOV_DEG.to_radians() * 0.5).tan();
        (half_h * crate::menu::AspectCanvas::REFERENCE_ASPECT, half_h)
    }

    /// Unified handheld eye-level reading anchor adjusted to `canvas` so every 3D tablet keeps exact physical size across monitors.
    pub fn handheld_for(view_frame: LimbFrame, canvas: crate::menu::AspectCanvas) -> Self {
        const GLASS_FRONT_Z: f32 = 0.0170;
        let (_, sy) = canvas.scale();
        let distance = (Self::BASE_DISTANCE + GLASS_FRONT_Z) / sy - GLASS_FRONT_Z;
        Self::new(view_frame, Vec3::new(0.0, 0.005, distance))
    }

    /// Centered reading anchor aligning an interactive tablet plane (`plane_z`) exactly at `reading_distance(canvas)`.
    pub fn centered_for(view_frame: LimbFrame, canvas: crate::menu::AspectCanvas, plane_z: f32) -> Self {
        Self::new(view_frame, Vec3::new(0.0, 0.0, Self::reading_distance(canvas) - plane_z))
    }
}

impl TabletFrame for ReadingTabletFrame {
    fn frame(&self) -> LimbFrame {
        self.view_frame.shifted(self.offset.x, self.offset.y, self.offset.z)
    }
}

/// Pure-OOP `TabletFrame` decorator lifting a glass tablet from below along an upward arc into reading position (`2` fields).
#[derive(Clone, Copy)]
pub struct LiftedTabletFrame<F: TabletFrame> {
    origin: F,
    presentation: TabletPresentation,
}

impl<F: TabletFrame> LiftedTabletFrame<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: F, presentation: TabletPresentation) -> Self {
        Self { origin, presentation }
    }
}

impl<F: TabletFrame> TabletFrame for LiftedTabletFrame<F> {
    fn frame(&self) -> LimbFrame {
        let drop = 1.0 - self.presentation.raise_weight();
        self.origin
            .frame()
            .shifted(0.0, -0.68 * drop, -0.08 * drop)
            .pitched(0.62 * drop)
    }
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
