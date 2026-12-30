use glam::Vec3;
use crate::MeshTarget;
use super::super::walkway::{ARM_INNER_HALF, TOWER_INNER};
use super::rig_frame::{RigFrame, RigPart, TRUSS_ALLOY, TRUSS_DARK};

const TOWER_FACE_MID: f32 = TOWER_INNER + 0.06;
const BOOM_FACE_MID: f32 = ARM_INNER_HALF + 0.06;
const CHORD_HALF: f32 = 0.04;
const STRUT_STAGGER: f32 = 0.005;

/// Vertical perimeter plane of a crane tower or boom expressed by its outward planar normal and offset (`2` fields).
#[derive(Clone, Copy)]
pub(super) struct WallPlane {
    normal: (f32, f32),
    offset: f32,
}

impl WallPlane {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(normal: (f32, f32), offset: f32) -> Self {
        Self { normal, offset }
    }

    pub(super) const fn tower(nx: f32, ny: f32) -> Self {
        Self::new((nx, ny), TOWER_FACE_MID)
    }

    pub(super) const fn boom(side: f32) -> Self {
        Self::new((0.0, side), BOOM_FACE_MID)
    }

    const fn point(self, along: f32, depth: f32, z: f32) -> (f32, f32, f32) {
        let (tx, ty) = (self.normal.1.abs(), self.normal.0.abs());
        (
            self.normal.0 * self.offset + ty * depth + tx * along,
            self.normal.1 * self.offset + tx * depth + ty * along,
            z,
        )
    }

    pub(super) fn emit_chord(
        self,
        rig: &RigFrame<'_>,
        along: (f32, f32),
        elev: (f32, f32),
        tones: (Vec3, Vec3),
        target: &mut dyn MeshTarget,
    ) {
        let (tx, ty) = (self.normal.1.abs(), self.normal.0.abs());
        let fwd = (
            self.normal.0 * self.offset - ty * CHORD_HALF + tx * along.0,
            self.normal.0 * self.offset + ty * CHORD_HALF + tx * along.1,
        );
        let lat = (
            self.normal.1 * self.offset - tx * CHORD_HALF + ty * along.0,
            self.normal.1 * self.offset + tx * CHORD_HALF + ty * along.1,
        );
        rig.emit_prism(fwd, lat, elev, tones.0, tones.1, target);
    }

    pub(super) fn emit_strut(
        self,
        rig: &RigFrame<'_>,
        a: (f32, f32),
        b: (f32, f32),
        depth: f32,
        half_w: f32,
        target: &mut dyn MeshTarget,
    ) {
        rig.emit_strut(self.point(a.0, depth, a.1), self.point(b.0, depth, b.1), half_w, (TRUSS_ALLOY, TRUSS_DARK), target);
    }

    pub(super) fn emit_cross(
        self,
        rig: &RigFrame<'_>,
        along: (f32, f32),
        elev: (f32, f32),
        half_w: f32,
        target: &mut dyn MeshTarget,
    ) {
        if elev.1 <= elev.0 + 0.04 {
            return;
        }
        self.emit_strut(rig, (along.0, elev.0), (along.1, elev.1), -STRUT_STAGGER, half_w, target);
        self.emit_strut(rig, (along.1, elev.0), (along.0, elev.1), STRUT_STAGGER, half_w, target);
    }
}

/// Vertical stack of open X-braced steel lattice bays on a crane tower face (`3` fields).
pub(super) struct LatticeStack {
    plane: WallPlane,
    along: (f32, f32),
    elev: (f32, f32),
}

impl LatticeStack {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(plane: WallPlane, along: (f32, f32), elev: (f32, f32)) -> Self {
        Self { plane, along, elev }
    }

    pub(super) const fn tower(plane: WallPlane, elev: (f32, f32)) -> Self {
        Self::new(plane, (-TOWER_INNER, TOWER_INNER), elev)
    }
}

impl RigPart for LatticeStack {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let span = self.elev.1 - self.elev.0;
        if span <= 0.14 {
            return;
        }
        let bays = ((span / 0.90).round() as i32).max(1);
        let step = span / (bays as f32);
        for idx in 0..bays {
            let z0 = self.elev.0 + (idx as f32) * step;
            let z1 = z0 + step;
            self.plane.emit_cross(rig, self.along, (z0 + 0.02, z1 - 0.04), 0.030, target);
            self.plane.emit_chord(rig, self.along, (z1 - 0.06, z1), (TRUSS_ALLOY, TRUSS_DARK), target);
        }
    }
}

/// Pair of diagonal corner knee struts framing an open portal or observation opening (`4` fields).
pub(super) struct PortalKnees {
    plane: WallPlane,
    edge_z: f32,
    rise: f32,
    clear_half: f32,
}

impl PortalKnees {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(plane: WallPlane, edge_z: f32, rise: f32, clear_half: f32) -> Self {
        Self { plane, edge_z, rise, clear_half }
    }
}

impl RigPart for PortalKnees {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let inset = self.rise.signum() * 0.04;
        for sign in [-1.0_f32, 1.0] {
            self.plane.emit_strut(
                rig,
                (sign * TOWER_INNER, self.edge_z + self.rise),
                (sign * self.clear_half, self.edge_z + inset),
                0.0,
                0.030,
                target,
            );
        }
    }
}
