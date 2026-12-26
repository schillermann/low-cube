use std::f32::consts::PI;
use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::mold::MoldArchetype;
use super::hollow_bell::HollowBell;
use super::NozzleAxis;

const BULKHEAD_STEEL: Vec3 = Vec3::new(0.28, 0.31, 0.38);
const CHAMBER_SLATE: Vec3 = Vec3::new(0.20, 0.22, 0.28);
const BELL_GRAPHITE: Vec3 = Vec3::new(0.14, 0.15, 0.19);
const BRASS_RING: Vec3 = Vec3::new(0.88, 0.68, 0.22);
const TITANIUM_RIM: Vec3 = Vec3::new(0.46, 0.50, 0.58);
const FLAME_PALETTE: (Vec3, Vec3, Vec3) = (
    Vec3::new(1.00, 0.96, 0.76),
    Vec3::new(1.00, 0.52, 0.14),
    Vec3::new(0.96, 0.24, 0.06),
);

/// Encapsulated cylindrical mounting or regenerative-cooling collar along a nozzle exhaust axis (`4` fields).
struct NozzleCollar {
    center: Vec3,
    axes: (Vec3, Vec3, Vec3),
    span: (f32, f32, f32, f32),
    finish: (Vec3, (bool, bool), usize),
}

impl NozzleCollar {
    const fn new(
        center: Vec3,
        axes: (Vec3, Vec3, Vec3),
        span: (f32, f32, f32, f32),
        finish: (Vec3, (bool, bool), usize),
    ) -> Self {
        Self { center, axes, span, finish }
    }

    fn emit(&self, target: &mut dyn MeshTarget) {
        let (sa, sb, ex) = self.axes;
        let (z0, r0, z1, r1) = self.span;
        let (col, caps, segs) = self.finish;
        let step = (2.0 * PI) / (segs as f32);
        let (mid0, mid1) = (self.center + ex * z0, self.center + ex * z1);
        for i in 0..segs {
            let ((s0, c0), (s1, c1)) = (((i as f32) * step).sin_cos(), (((i + 1) as f32) * step).sin_cos());
            let (d0, d1) = (sa * c0 + sb * s0, sa * c1 + sb * s1);
            let [a0, a1] = [mid0 + d0 * r0, mid0 + d1 * r0];
            let [b0, b1] = [mid1 + d0 * r1, mid1 + d1 * r1];
            let norm = (a1 - a0).cross(b0 - a0).normalize_or_zero();
            target.push_quad(Quad::new(a0, a1, b1, b0, norm, col));
            if caps.0 {
                target.push_quad(Quad::new(mid0, a1, a0, a0, -ex, col));
            }
            if caps.1 {
                target.push_quad(Quad::new(mid1, b0, b1, b1, ex, col));
            }
        }
    }
}

/// Polymorphic chemical De Laval bell assembly contract composed via decorators.
trait NozzleAssembly {
    fn bell(&self, center: Vec3, axes: (Vec3, Vec3, Vec3)) -> HollowBell;
    fn plume_reach(&self) -> f32;
    fn emit_assembly(&self, center: Vec3, axes: (Vec3, Vec3, Vec3), plume_glow: f32, target: &mut dyn MeshTarget);
}

struct CompactNozzle;

impl NozzleAssembly for CompactNozzle {
    fn bell(&self, center: Vec3, axes: (Vec3, Vec3, Vec3)) -> HollowBell {
        HollowBell::new(center - axes.2 * 0.03, (axes.2, axes.0), (0.275, 0.238), 8)
    }

    fn plume_reach(&self) -> f32 {
        0.88
    }

    fn emit_assembly(&self, center: Vec3, axes: (Vec3, Vec3, Vec3), plume_glow: f32, target: &mut dyn MeshTarget) {
        for (span, col, caps) in [
            ((-0.25, 0.18, -0.19, 0.18), BULKHEAD_STEEL, (true, true)),
            ((-0.255, 0.09, -0.245, 0.09), BRASS_RING, (true, false)),
            ((-0.19, 0.125, -0.06, 0.105), CHAMBER_SLATE, (false, false)),
            ((-0.08, 0.122, -0.03, 0.098), BRASS_RING, (true, true)),
            ((0.08, 0.186, 0.105, 0.196), BRASS_RING, (true, true)),
            ((0.175, 0.218, 0.198, 0.228), BRASS_RING, (true, true)),
        ] {
            NozzleCollar::new(center, axes, span, (col, caps, 8)).emit(target);
        }
        self.bell(center, axes).emit_hollow_shell(BRASS_RING, BELL_GRAPHITE, TITANIUM_RIM, plume_glow, target);
    }
}

struct HullWidthNozzle;

impl NozzleAssembly for HullWidthNozzle {
    fn bell(&self, center: Vec3, axes: (Vec3, Vec3, Vec3)) -> HollowBell {
        HollowBell::new(center - axes.2 * 0.25, (axes.2, axes.0), (1.18, 1.08), 16)
    }

    fn plume_reach(&self) -> f32 {
        3.60
    }

    fn emit_assembly(&self, center: Vec3, axes: (Vec3, Vec3, Vec3), plume_glow: f32, target: &mut dyn MeshTarget) {
        for (span, col, caps) in [
            ((-0.25, 0.96, -0.05, 0.86), BULKHEAD_STEEL, (true, true)),
            ((-0.05, 0.88, 0.02, 0.88), TITANIUM_RIM, (true, true)),
            ((0.02, 0.74, 0.16, 0.66), CHAMBER_SLATE, (false, false)),
            ((0.30, 0.87, 0.36, 0.91), TITANIUM_RIM, (true, true)),
            ((0.52, 0.95, 0.58, 0.98), BRASS_RING, (true, true)),
            ((0.74, 1.03, 0.80, 1.06), TITANIUM_RIM, (true, true)),
            ((0.86, 1.07, 0.92, 1.09), BRASS_RING, (true, true)),
        ] {
            NozzleCollar::new(center, axes, span, (col, caps, 16)).emit(target);
        }
        self.bell(center, axes).emit_hollow_shell(CHAMBER_SLATE, BELL_GRAPHITE, TITANIUM_RIM, plume_glow, target);
    }
}

/// Pure-OOP `NozzleAssembly` decorator appending the translucent chemical exhaust flame (`1` field).
struct ChemicalPlume<T> {
    origin: T,
}

impl<T: NozzleAssembly> ChemicalPlume<T> {
    const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: NozzleAssembly> NozzleAssembly for ChemicalPlume<T> {
    fn bell(&self, center: Vec3, axes: (Vec3, Vec3, Vec3)) -> HollowBell {
        self.origin.bell(center, axes)
    }

    fn plume_reach(&self) -> f32 {
        self.origin.plume_reach()
    }

    fn emit_assembly(&self, center: Vec3, axes: (Vec3, Vec3, Vec3), plume_glow: f32, target: &mut dyn MeshTarget) {
        self.origin.emit_assembly(center, axes, plume_glow, target);
        self.origin
            .bell(center, axes)
            .emit_translucent_jet(plume_glow, FLAME_PALETTE, self.origin.plume_reach(), target);
    }
}

/// Sculpted hollow De Laval main rocket bell nozzle composing `ChemicalPlume` over compact or hull-width bells (`3` fields).
pub struct RocketNozzleMesh {
    axis: NozzleAxis,
    plume_glow: f32,
    archetype: MoldArchetype,
}

impl RocketNozzleMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn for_archetype(archetype: MoldArchetype, axis: NozzleAxis, plume_glow: f32) -> Self {
        Self { axis, plume_glow, archetype }
    }

    /// Secondary constructor for a compact 1-cell De Laval main rocket bell.
    pub const fn new(axis: NozzleAxis, plume_glow: f32) -> Self {
        Self::for_archetype(MoldArchetype::FullCube, axis, plume_glow)
    }

    fn axis_frame(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame) -> (Vec3, (Vec3, Vec3, Vec3)) {
        let (uc, vc) = cell.center();
        let center = frame.point_at(uc, vc, floor_elev + 0.25);
        let exhaust = self.axis.exhaust_vector(frame).normalize_or_zero();
        let ref_vec = if exhaust.dot(frame.normal()).abs() > 0.9 {
            frame.tangent()
        } else {
            frame.normal()
        };
        let side_a = exhaust.cross(ref_vec).normalize_or_zero();
        let side_b = exhaust.cross(side_a).normalize_or_zero();
        (center, (side_a, side_b, exhaust))
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (center, axes) = self.axis_frame(cell, floor_elev, frame);
        match self.archetype {
            MoldArchetype::HullPlate => {
                ChemicalPlume::new(HullWidthNozzle).emit_assembly(center, axes, self.plume_glow, target);
            }
            _ => {
                ChemicalPlume::new(CompactNozzle).emit_assembly(center, axes, self.plume_glow, target);
            }
        }
    }
}
