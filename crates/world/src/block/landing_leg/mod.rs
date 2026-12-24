mod fold;
mod kinematics;
#[cfg(test)]
mod tests;

use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::cell::GridCell;
use super::mold::MoldArchetype;
use super::wedge::WedgeHeading;
use self::kinematics::{StrutKinematics, StrutPrism, StrutRod, TelescopingPiston};

pub use self::fold::GearFold;
pub use self::kinematics::{StrutMount, LANDING_LEG_DROP};

const CHARCOAL: Vec3 = Vec3::new(0.11, 0.12, 0.14);
const GUNMETAL: Vec3 = Vec3::new(0.18, 0.20, 0.23);
const STEEL_ROD: Vec3 = Vec3::new(0.62, 0.66, 0.72);
const MCRN_ORANGE: Vec3 = Vec3::new(0.84, 0.28, 0.11);

/// Polymorphic landing-gear strut geometry contract composed via ordered parts.
pub trait StrutAssembly {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

/// `StrutAssembly` part emitting the armored MCRN gear fairing pod aligned to `StrutMount` (`1` field).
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

/// `StrutAssembly` part adding the lower gunmetal clevis yoke clamping the twin truss braces (`1` field).
struct ClevisYoke {
    mount: StrutMount,
}

impl ClevisYoke {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(mount: StrutMount) -> Self {
        Self { mount }
    }
}

impl StrutAssembly for ClevisYoke {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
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

/// `StrutAssembly` part emitting the upper hydraulic cylinder and telescoping lower chrome piston (`1` field).
struct TelescopicPiston {
    kinematics: StrutKinematics,
}

impl TelescopicPiston {
    const fn new(kinematics: StrutKinematics) -> Self {
        Self { kinematics }
    }
}

impl StrutAssembly for TelescopicPiston {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (hub, foot) = self.kinematics.joints(cell, floor_elev);
        let anchor = frame.point_at(hub.0, hub.1, hub.2);
        let tip = frame.point_at(foot.0, foot.1, foot.2 + 0.07);
        TelescopingPiston::around(
            StrutRod::barrel(anchor, tip, 0.74, 0.084, CHARCOAL),
            (anchor, tip),
            (0.050, 0.74),
            STEEL_ROD,
        )
        .emit_prism(frame, target);
    }
}

/// `StrutAssembly` part emitting twin telescoping hydraulic struts folding flush during ascent (`1` field).
struct TrussBraces {
    kinematics: StrutKinematics,
}

impl TrussBraces {
    const fn new(kinematics: StrutKinematics) -> Self {
        Self { kinematics }
    }
}

impl StrutAssembly for TrussBraces {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        self.kinematics.emit_truss_braces(cell, floor_elev, frame, CHARCOAL, STEEL_ROD, target);
    }
}

/// `StrutAssembly` part emitting the articulated MCRN landing footpad aligned to `StrutMount` (`1` field).
struct LandingFootpad {
    kinematics: StrutKinematics,
}

impl LandingFootpad {
    const fn new(kinematics: StrutKinematics) -> Self {
        Self { kinematics }
    }
}

impl StrutAssembly for LandingFootpad {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (_, foot) = self.kinematics.joints(cell, floor_elev);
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

/// Composite `StrutAssembly` emitting an ordered slice of landing-gear components (`1` field).
struct StrutParts<'a> {
    parts: &'a [&'a dyn StrutAssembly],
}

impl<'a> StrutParts<'a> {
    const fn new(parts: &'a [&'a dyn StrutAssembly]) -> Self {
        Self { parts }
    }
}

impl StrutAssembly for StrutParts<'_> {
    fn emit_gear(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        for part in self.parts {
            part.emit_gear(cell, floor_elev, frame, target);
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
        let housing = StrutHousing::new(self.mount);
        let yoke = ClevisYoke::new(self.mount);
        let piston = TelescopicPiston::new(kinematics);
        let braces = TrussBraces::new(kinematics);
        let footpad = LandingFootpad::new(kinematics);
        let parts: [&dyn StrutAssembly; 5] = [&housing, &yoke, &piston, &braces, &footpad];
        StrutParts::new(&parts).emit_gear(cell, floor_elev, frame, target);
    }
}
