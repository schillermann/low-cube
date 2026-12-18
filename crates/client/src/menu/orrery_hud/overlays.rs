use glam::{Mat4, Vec3};
use world::MeshTarget;
use crate::drive::FlipBurnReadout;
use crate::menu::glyph::PixelStamp;
use crate::menu::viewfinder::{StripDeck, ViewfinderHud};
use crate::menu::widget::ScreenBounds;
use super::phosphor::PhosphorTone;
use super::spine::RangeScale;

/// Focused spacecraft hull-camera HUD layer contract supporting decorator composition.
pub trait OpticOverlay {
    fn emit(&self, target: &mut dyn MeshTarget);
}

/// Null-Object `OpticOverlay` emitted when no spacecraft hull-optic telemetry is active.
#[derive(Clone, Copy, Debug)]
pub struct SilentOverlay;

impl OpticOverlay for SilentOverlay {
    fn emit(&self, _target: &mut dyn MeshTarget) {}
}

/// `OpticOverlay` decorator projecting `[ + ]` surface target-lock brackets onto the active hull camera.
#[derive(Clone, Copy, Debug)]
pub struct TargetLockOverlay<T> {
    origin: T,
    target_world: Vec3,
    view_proj: Mat4,
    inv_aspect: f32,
}

impl<T> TargetLockOverlay<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T, target_world: Vec3, view_proj: Mat4, inv_aspect: f32) -> Self {
        Self { origin, target_world, view_proj, inv_aspect }
    }
}

impl<T: OpticOverlay> OpticOverlay for TargetLockOverlay<T> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        let clip = self.view_proj * self.target_world.extend(1.0);
        if clip.w <= 0.15 {
            return;
        }
        let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
        if nx.abs() > 1.06 || ny.abs() > 1.06 {
            return;
        }
        let ux = self.inv_aspect;
        let (rx, ry) = (0.056 * ux, 0.056);
        let (ax, ay) = (0.021 * ux, 0.021);
        let (tx, ty) = (0.0034 * ux, 0.0034);
        let bracket_col = PhosphorTone::NominalBeam.color();
        let cross_col = PhosphorTone::PeakPhosphor.color();
        for sx in [-1.0_f32, 1.0_f32] {
            for sy in [-1.0_f32, 1.0_f32] {
                let (cx, cy) = (nx + sx * rx, ny + sy * ry);
                let (hx0, hx1) = if sx < 0.0 { (cx, cx + ax) } else { (cx - ax, cx) };
                let (vy0, vy1) = if sy < 0.0 { (cy, cy + ay) } else { (cy - ay, cy) };
                ScreenBounds::new(hx0, cy - ty, hx1, cy + ty).emit_fill(bracket_col, target);
                ScreenBounds::new(cx - tx, vy0, cx + tx, vy1).emit_fill(bracket_col, target);
            }
        }
        ScreenBounds::new(nx - 0.013 * ux, ny - 0.0022, nx + 0.013 * ux, ny + 0.0022)
            .emit_fill(cross_col, target);
        ScreenBounds::new(nx - 0.0022 * ux, ny - 0.013, nx + 0.0022 * ux, ny + 0.013)
            .emit_fill(cross_col, target);
    }
}

/// `OpticOverlay` decorator uniting an inner HUD overlay with a decorated `RangeScale` spine.
#[derive(Clone, Copy, Debug)]
pub struct RangeTapeOverlay<O, S> {
    origin: O,
    scale: S,
}

impl<O, S> RangeTapeOverlay<O, S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: O, scale: S) -> Self {
        Self { origin, scale }
    }
}

impl<O: OpticOverlay, S: RangeScale> OpticOverlay for RangeTapeOverlay<O, S> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        self.scale.emit_scale(target);
    }
}

/// `OpticOverlay` decorator layering the Flip-and-Burn countdown banner over an inner HUD overlay (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub struct FlipBurnOverlay<O> {
    origin: O,
    readout: FlipBurnReadout,
    inv_aspect: f32,
}

impl<O> FlipBurnOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(origin: O, readout: FlipBurnReadout, inv_aspect: f32) -> Self {
        Self { origin, readout, inv_aspect }
    }

    pub fn new(origin: O, readout: FlipBurnReadout, aspect: f32) -> Self {
        Self::from_parts(origin, readout, (1.0 / aspect.max(0.5)).clamp(0.25, 1.5))
    }
}

impl<O: OpticOverlay> OpticOverlay for FlipBurnOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        let (rim, text_col, label) = match self.readout {
            FlipBurnReadout::Inactive => return,
            FlipBurnReadout::TimeToFlip(secs) => {
                let s = secs.round().max(0.0) as u32;
                (
                    PhosphorTone::NominalBeam.color(),
                    PhosphorTone::PeakPhosphor.color(),
                    format!("TIME TO FLIP {:02}:{:02}", s / 60, s % 60),
                )
            }
            FlipBurnReadout::FlipNow => (
                Vec3::new(1.00, 0.78, 0.22),
                Vec3::new(1.00, 0.92, 0.42),
                "RETRO FLIP NOW [R]".to_string(),
            ),
            FlipBurnReadout::BrakeBurn(secs) => {
                let s = secs.round().max(0.0) as u32;
                (
                    Vec3::new(1.00, 0.42, 0.20),
                    Vec3::new(1.00, 0.74, 0.46),
                    format!("BRAKE BURN {:02}:{:02}", s / 60, s % 60),
                )
            }
        };
        let ux = self.inv_aspect;
        let (x0, y0, x1, y1) = (-0.365 * ux, 0.758, 0.365 * ux, 0.834);
        ScreenBounds::new(x0, y0, x1, y1).emit_fill(PhosphorTone::GlassTint.color(), target);
        ScreenBounds::new(x0, y0, x1, y1).emit_outline(rim, 0.0038 * ux, 0.0038, target);
        PixelStamp::new(0.0058 * ux, 0.0080, text_col).emit_centered(&label, 0.0, (y0 + y1) * 0.5, target);
    }
}

/// `OpticOverlay` decorator layering the multi-camera viewfinder strip over an inner HUD overlay (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct ChannelStripOverlay<O, D> {
    origin: O,
    hud: ViewfinderHud<D>,
}

impl<O, D> ChannelStripOverlay<O, D> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: O, hud: ViewfinderHud<D>) -> Self {
        Self { origin, hud }
    }
}

impl<O: OpticOverlay, D: StripDeck> OpticOverlay for ChannelStripOverlay<O, D> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        self.hud.emit(target);
    }
}
