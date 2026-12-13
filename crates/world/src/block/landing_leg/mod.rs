mod kinematics;
#[cfg(test)]
mod tests;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::cell::GridCell;
use super::mold::MoldArchetype;
use super::wedge::WedgeHeading;
use self::kinematics::{StrutKinematics, StrutRod};

pub use self::kinematics::{GearFold, StrutMount, LANDING_LEG_DROP};

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.18, 0.20, 0.23);
const STEEL_ROD: Vec3 = Vec3::new(0.62, 0.66, 0.72);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);

/// Polymorphic landing-gear strut geometry contract composed via decorators.
pub trait StrutAssembly {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

/// Origin `StrutAssembly` emitting the armored MCRN gear fairing pod aligned to `StrutMount` (`1` field).
pub struct StrutHousing {
    mount: StrutMount,
}

impl StrutHousing {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(mount: StrutMount) -> Self {
        Self { mount }
    }
}

impl StrutAssembly for StrutHousing {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((uc, vc), top) = (cell.center(), floor_elev + GridCell::SPAN);
        let (du, dv) = self.mount.planar_axis();
        let hub = (uc - du * 0.06, vc - dv * 0.06);
        self.mount.emit_oriented_box(hub, (0.16, 0.16), (floor_elev + 0.14, top + 0.58), (CHARCOAL, GUNMETAL), frame, target);
        self.mount.emit_oriented_box(hub, (0.13, 0.13), (top + 0.58, top + 0.80), (GUNMETAL, CHARCOAL), frame, target);
        self.mount.emit_oriented_box(hub, (0.17, 0.17), (floor_elev + 0.22, floor_elev + 0.30), (MCRN_ORANGE, MCRN_ORANGE), frame, target);
    }
}

/// `StrutAssembly` decorator adding the lower gunmetal clevis yoke clamping the twin truss braces (`2` fields).
struct ClevisYoke<S> {
    inner: S,
    mount: StrutMount,
}

impl<S: StrutAssembly> ClevisYoke<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(inner: S, mount: StrutMount) -> Self {
        Self { inner, mount }
    }
}

impl<S: StrutAssembly> StrutAssembly for ClevisYoke<S> {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_gear(cell, floor_elev, frame, target);
        let (uc, vc) = cell.center();
        let (du, dv) = self.mount.planar_axis();
        let hub = (uc - du * 0.06, vc - dv * 0.06);
        self.mount.emit_oriented_box(
            hub,
            (0.12, 0.15),
            (floor_elev + 0.08, floor_elev + 0.14),
            (GUNMETAL, CHARCOAL),
            frame,
            target,
        );
    }
}

/// `StrutAssembly` decorator emitting the upper hydraulic cylinder and telescoping lower chrome piston (`2` fields).
struct TelescopicPiston<S> {
    inner: S,
    kinematics: StrutKinematics,
}

impl<S: StrutAssembly> TelescopicPiston<S> {
    const fn new(inner: S, kinematics: StrutKinematics) -> Self {
        Self { inner, kinematics }
    }
}

impl<S: StrutAssembly> StrutAssembly for TelescopicPiston<S> {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_gear(cell, floor_elev, frame, target);
        let (hub, mid, foot) = self.kinematics.joints(cell, floor_elev);
        let t = self.kinematics.fold().eased();
        let upper_r = 0.082 * (1.0 - t) + 0.064 * t;
        StrutRod::new(
            frame.point_at(hub.0, hub.1, hub.2),
            frame.point_at(mid.0, mid.1, mid.2),
            upper_r,
            GUNMETAL,
        ).emit(frame, target);
        StrutRod::new(
            frame.point_at(mid.0, mid.1, mid.2 + 0.05 * (1.0 - t)),
            frame.point_at(foot.0, foot.1, foot.2 + 0.07),
            0.052 * (1.0 - t) + 0.058 * t,
            if self.kinematics.fold().stowed_flush() { GUNMETAL } else { STEEL_ROD },
        ).emit(frame, target);
    }
}

/// `StrutAssembly` decorator emitting twin A-frame truss struts folding flush during ascent (`2` fields).
struct TrussBraces<S> {
    inner: S,
    kinematics: StrutKinematics,
}

impl<S: StrutAssembly> TrussBraces<S> {
    const fn new(inner: S, kinematics: StrutKinematics) -> Self {
        Self { inner, kinematics }
    }
}

impl<S: StrutAssembly> StrutAssembly for TrussBraces<S> {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_gear(cell, floor_elev, frame, target);
        self.kinematics.emit_truss_braces(cell, floor_elev, frame, STEEL_ROD, target);
    }
}

/// `StrutAssembly` decorator emitting the articulated MCRN landing footpad aligned to `StrutMount` (`2` fields).
struct LandingFootpad<S> {
    inner: S,
    kinematics: StrutKinematics,
}

impl<S: StrutAssembly> LandingFootpad<S> {
    const fn new(inner: S, kinematics: StrutKinematics) -> Self {
        Self { inner, kinematics }
    }
}

impl<S: StrutAssembly> StrutAssembly for LandingFootpad<S> {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.inner.emit_gear(cell, floor_elev, frame, target);
        let (_, _, foot) = self.kinematics.joints(cell, floor_elev);
        let t = self.kinematics.fold().eased();
        let pad_half = 0.19 * (1.0 - t) + 0.14 * t;
        self.kinematics.mount().emit_oriented_box(
            (foot.0, foot.1),
            (pad_half, pad_half),
            (foot.2, foot.2 + 0.075),
            (CHARCOAL, GUNMETAL),
            frame,
            target,
        );
        if !self.kinematics.fold().stowed_flush() {
            let cap_half = 0.09 * (1.0 - t) + 0.06 * t;
            self.kinematics.mount().emit_oriented_box(
                (foot.0, foot.1),
                (cap_half, cap_half),
                (foot.2 + 0.075, foot.2 + 0.15),
                (GUNMETAL, MCRN_ORANGE),
                frame,
                target,
            );
        }
    }
}

/// Sculpted MCRN landing leg composing `StrutHousing`, `ClevisYoke`, `TelescopicPiston`, `TrussBraces`, and `LandingFootpad` (`2` fields).
pub struct LandingLegMesh {
    mount: StrutMount,
    fold: GearFold,
}

impl LandingLegMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_fold(mount: StrutMount, fold: GearFold) -> Self {
        Self { mount, fold }
    }

    pub const fn new(archetype: MoldArchetype, heading: WedgeHeading) -> Self {
        Self::with_fold(StrutMount::from_mold(archetype, heading), GearFold::deployed())
    }

    pub fn from_flight_channel(archetype: MoldArchetype, heading: WedgeHeading, steer_angle: f32) -> Self {
        Self::with_fold(
            StrutMount::from_mold(archetype, heading),
            GearFold::from_steer_channel(steer_angle),
        )
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let kinematics = StrutKinematics::new(self.mount, self.fold);
        LandingFootpad::new(
            TrussBraces::new(
                TelescopicPiston::new(
                    ClevisYoke::new(StrutHousing::new(self.mount), self.mount),
                    kinematics,
                ),
                kinematics,
            ),
            kinematics,
        ).emit_gear(cell, floor_elev, frame, target);
    }
}
