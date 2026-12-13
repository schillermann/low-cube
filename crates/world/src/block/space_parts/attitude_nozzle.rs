use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::mold::BlockMold;
use super::super::shape::VoxelShape;
use super::super::vertical_chamfer::VerticalChamfer;
use super::super::wedge::WedgeHeading;
use super::rcs_manifold::{RcsManifold, RcsMount};

/// Focused 1-method contract emitting sculpted 3D reaction-control thruster geometry.
pub trait RcsSculpture {
    fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget);
}

/// Oriented rectangular prism emitted in a local `(side, up, out)` thruster basis (`4` fields).
struct OrientedPrism {
    basis: (Vec3, Vec3, Vec3, Vec3),
    half_su: (f32, f32),
    z_span: (f32, f32),
    tones: (Vec3, Vec3),
}

impl OrientedPrism {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        basis: (Vec3, Vec3, Vec3, Vec3),
        half_su: (f32, f32),
        z_span: (f32, f32),
        tones: (Vec3, Vec3),
    ) -> Self {
        Self { basis, half_su, z_span, tones }
    }

    fn emit(&self, target: &mut dyn MeshTarget) {
        let (center, side, up, out) = self.basis;
        let (hs, hu) = self.half_su;
        let (z0, z1) = self.z_span;
        let (wall_col, face_col) = self.tones;
        let pt = |sx: f32, uy: f32, oz: f32| center + side * sx + up * uy + out * oz;
        let [a0, a1, a2, a3] = [pt(-hs, -hu, z0), pt(hs, -hu, z0), pt(hs, hu, z0), pt(-hs, hu, z0)];
        let [b0, b1, b2, b3] = [pt(-hs, -hu, z1), pt(hs, -hu, z1), pt(hs, hu, z1), pt(-hs, hu, z1)];
        target.push_quad(Quad::new(b0, b1, b2, b3, out, face_col));
        target.push_quad(Quad::new(a0, a3, a2, a1, -out, wall_col));
        for ([p0, p1, p2, p3], n) in [
            ([a0, a1, b1, b0], -up),
            ([a1, a2, b2, b1], side),
            ([a2, a3, b3, b2], up),
            ([a3, a0, b0, b3], -side),
        ] {
            target.push_quad(Quad::new(p0, p1, p2, p3, n, wall_col));
        }
    }
}

/// Immutable surface and cold-gas/vernier plume palette for a 5-horn `NozzleCluster` (`3` fields).
#[derive(Clone, Copy)]
pub struct BellFinish {
    shell: (Vec3, Vec3, Vec3),
    plume: (Vec3, Vec3, Vec3),
    jet_length: f32,
}

impl BellFinish {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(shell: (Vec3, Vec3, Vec3), plume: (Vec3, Vec3, Vec3), jet_length: f32) -> Self {
        Self { shell, plume, jet_length }
    }

    /// Classic protruding brass/titanium vernier bell finish for side-mounted pods.
    pub const fn vernier_brass() -> Self {
        Self::new(
            (Vec3::new(0.90, 0.72, 0.24), Vec3::new(0.16, 0.18, 0.24), Vec3::new(0.60, 0.66, 0.74)),
            (Vec3::new(0.98, 0.94, 0.80), Vec3::new(0.98, 0.62, 0.22), Vec3::new(0.42, 0.80, 1.00)),
            0.38,
        )
    }

    /// Flush dark gunmetal Expanse cold-gas thruster port finish with white-cyan steam jets.
    pub const fn expanse_steam() -> Self {
        Self::new(
            (Vec3::new(0.24, 0.27, 0.32), Vec3::new(0.02, 0.025, 0.03), Vec3::new(0.42, 0.46, 0.54)),
            (Vec3::new(0.95, 0.98, 1.00), Vec3::new(0.62, 0.88, 1.00), Vec3::new(0.28, 0.66, 0.96)),
            0.42,
        )
    }

    fn coat(self, bell: &super::hollow_bell::HollowBell, throttle: f32, target: &mut dyn MeshTarget) {
        let (outer, inner, rim) = self.shell;
        bell.emit_hollow_shell(outer, inner, rim, throttle, target);
        bell.emit_translucent_jet(throttle, self.plume, self.jet_length, target);
    }
}

/// Origin `RcsSculpture` emitting 5 hollow RCS thruster bells/ports and translucent jets (`3` fields).
pub struct NozzleCluster {
    manifold: RcsManifold,
    throttles: [f32; 5],
    finish: BellFinish,
}

impl NozzleCluster {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_finish(manifold: RcsManifold, throttles: [f32; 5], finish: BellFinish) -> Self {
        Self { manifold, throttles, finish }
    }

    /// Secondary constructor for classic protruding brass/titanium vernier pods.
    pub const fn new(manifold: RcsManifold, throttles: [f32; 5]) -> Self {
        Self::with_finish(manifold, throttles, BellFinish::vernier_brass())
    }

    /// Secondary constructor for flush dark Expanse cold-gas thruster ports.
    pub const fn recessed_ports(manifold: RcsManifold, throttles: [f32; 5]) -> Self {
        Self::with_finish(manifold, throttles, BellFinish::expanse_steam())
    }
}

impl RcsSculpture for NozzleCluster {
    fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        for (horn, &throttle) in self.manifold.horns(cell, floor_elev, frame).iter().zip(self.throttles.iter()) {
            self.finish.coat(&horn.hollow_bell(), throttle, target);
        }
    }
}

/// `RcsSculpture` decorator seating a `NozzleCluster` on a flat cardinal flank flange (`2` fields).
pub struct SideFlangePod<S> {
    origin: S,
    heading: WedgeHeading,
}

impl<S> SideFlangePod<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, heading: WedgeHeading) -> Self {
        Self { origin, heading }
    }
}

impl<S: RcsSculpture> RcsSculpture for SideFlangePod<S> {
    fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let basis = RcsMount::Side(self.heading).local_basis(cell, floor_elev, frame);
        let slate = Vec3::new(0.24, 0.27, 0.34);
        let titanium = Vec3::new(0.60, 0.66, 0.74);
        let brass = Vec3::new(0.90, 0.72, 0.24);

        OrientedPrism::new(basis, (0.185, 0.185), (-0.25, -0.175), (slate, brass)).emit(target);
        OrientedPrism::new(basis, (0.148, 0.056), (-0.175, -0.020), (slate, titanium)).emit(target);
        OrientedPrism::new(basis, (0.056, 0.148), (-0.175, -0.020), (slate, titanium)).emit(target);
        OrientedPrism::new(basis, (0.096, 0.096), (-0.175, 0.022), (titanium, brass)).emit(target);
        self.origin.emit(cell, floor_elev, frame, target);
    }
}

/// `RcsSculpture` decorator embedding a `NozzleCluster` flush into a 45° `VerticalChamfer` hull corner (`2` fields).
pub struct FlushCornerPod<S> {
    origin: S,
    heading: WedgeHeading,
}

impl<S> FlushCornerPod<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, heading: WedgeHeading) -> Self {
        Self { origin, heading }
    }
}

impl<S: RcsSculpture> RcsSculpture for FlushCornerPod<S> {
    fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let corner = BlockMold::corner_for(self.heading);
        let stealth_armor = Vec3::new(0.13, 0.14, 0.16);
        VerticalChamfer::new(corner).emit_shape(cell, floor_elev, frame, stealth_armor, target);

        let basis = RcsMount::Corner(self.heading).local_basis(cell, floor_elev, frame);
        let bezel_frame = Vec3::new(0.24, 0.27, 0.32);
        let recessed_plate = Vec3::new(0.015, 0.018, 0.024);
        let seam_trim = Vec3::new(0.14, 0.16, 0.20);

        OrientedPrism::new(basis, (0.185, 0.175), (-0.014, 0.004), (seam_trim, bezel_frame)).emit(target);
        OrientedPrism::new(basis, (0.155, 0.145), (0.002, 0.007), (recessed_plate, recessed_plate)).emit(target);
        self.origin.emit(cell, floor_elev, frame, target);
    }
}

/// Composed 5-nozzle spacecraft RCS manifold sculpture dispatching side-flange vs. flush 45° Expanse corner pods (`2` fields).
pub struct AttitudeNozzleMesh {
    mount: RcsMount,
    throttles: [f32; 5],
}

impl AttitudeNozzleMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_throttles(mount: RcsMount, throttles: [f32; 5]) -> Self {
        Self { mount, throttles }
    }

    /// Secondary constructor projecting `(vertical_burn, planar_burn)` channels onto the 5-horn manifold.
    pub fn with_motion(mount: RcsMount, motion: (f32, f32)) -> Self {
        let dorsal = (-motion.0).clamp(0.0, 1.2);
        let ventral = motion.0.clamp(0.0, 1.2);
        let port = (-motion.1).clamp(0.0, 1.2);
        let starboard = motion.1.clamp(0.0, 1.2);
        let outward = if motion.1.abs() > 0.04 { motion.1.abs().clamp(0.0, 1.2) } else { 0.0 };
        Self::with_throttles(mount, [outward, dorsal, ventral, port, starboard])
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        RcsSculpture::emit(self, cell, floor_elev, frame, target);
    }
}

impl RcsSculpture for AttitudeNozzleMesh {
    fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let manifold = RcsManifold::new(self.mount);
        match self.mount {
            RcsMount::Side(heading) => {
                SideFlangePod::new(NozzleCluster::new(manifold, self.throttles), heading)
                    .emit(cell, floor_elev, frame, target);
            }
            RcsMount::Corner(heading) => {
                FlushCornerPod::new(NozzleCluster::recessed_ports(manifold, self.throttles), heading)
                    .emit(cell, floor_elev, frame, target);
            }
        }
    }
}
