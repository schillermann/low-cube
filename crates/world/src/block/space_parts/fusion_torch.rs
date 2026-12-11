use std::f32::consts::PI;
use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::mold::MoldArchetype;
use super::hollow_bell::HollowBell;

const REACTOR_DRUM: Vec3 = Vec3::new(0.16, 0.18, 0.23);
const TUNG_SHIELD: Vec3 = Vec3::new(0.28, 0.31, 0.37);
const MAG_COIL: Vec3 = Vec3::new(0.22, 0.86, 1.00);
const LINER_DARK: Vec3 = Vec3::new(0.11, 0.13, 0.17);
const RIM_ALLOY: Vec3 = Vec3::new(0.56, 0.62, 0.70);
const FUSION_PALETTE: (Vec3, Vec3, Vec3) = (
    Vec3::new(0.96, 0.99, 1.00),
    Vec3::new(0.28, 0.80, 1.00),
    Vec3::new(0.12, 0.42, 0.98),
);

/// Encapsulated cylindrical superconducting coil band along a thruster's exhaust axis (`4` fields).
struct MagneticCoil {
    center: Vec3,
    axes: (Vec3, Vec3, Vec3),
    span: (f32, f32, f32, f32),
    finish: (Vec3, f32, usize),
}

impl MagneticCoil {
    const fn new(
        center: Vec3,
        axes: (Vec3, Vec3, Vec3),
        span: (f32, f32, f32, f32),
        finish: (Vec3, f32, usize),
    ) -> Self {
        Self { center, axes, span, finish }
    }

    fn emit(&self, target: &mut dyn MeshTarget) {
        let (sa, sb, ex) = self.axes;
        let (z0, r0, z1, r1) = self.span;
        let (col, glow, segs) = self.finish;
        let step = (2.0 * PI) / (segs as f32);
        let (mid0, mid1) = (self.center + ex * z0, self.center + ex * z1);
        for i in 0..segs {
            let ((s0, c0), (s1, c1)) = (((i as f32) * step).sin_cos(), (((i + 1) as f32) * step).sin_cos());
            let (d0, d1) = (sa * c0 + sb * s0, sa * c1 + sb * s1);
            let [a0, a1] = [mid0 + d0 * r0, mid0 + d1 * r0];
            let [b0, b1] = [mid1 + d0 * r1, mid1 + d1 * r1];
            let norm = (a1 - a0).cross(b0 - a0).normalize_or_zero();
            target.push_quad(Quad::glowing(a0, a1, b1, b0, norm, col, glow));
        }
    }
}

/// Polymorphic Epstein torch assembly contract composed via decorators.
trait TorchAssembly {
    fn bell(&self, center: Vec3, axes: (Vec3, Vec3, Vec3)) -> HollowBell;
    fn plume_reach(&self) -> f32;
    fn emit_assembly(&self, center: Vec3, axes: (Vec3, Vec3, Vec3), plume_glow: f32, target: &mut dyn MeshTarget);
}

struct CompactTorch;

impl TorchAssembly for CompactTorch {
    fn bell(&self, center: Vec3, axes: (Vec3, Vec3, Vec3)) -> HollowBell {
        HollowBell::new(center - axes.2 * 0.04, (axes.2, axes.0), (0.29, 0.248), 8)
    }

    fn plume_reach(&self) -> f32 {
        2.85
    }

    fn emit_assembly(&self, center: Vec3, axes: (Vec3, Vec3, Vec3), plume_glow: f32, target: &mut dyn MeshTarget) {
        for (span, col, glow) in [
            ((-0.25, 0.22, -0.14, 0.21), REACTOR_DRUM, 0.0),
            ((-0.13, 0.225, -0.09, 0.225), MAG_COIL, 0.65),
            ((-0.09, 0.16, 0.01, 0.14), TUNG_SHIELD, 0.0),
            ((0.04, 0.205, 0.075, 0.215), MAG_COIL, 0.72),
            ((0.15, 0.238, 0.185, 0.246), MAG_COIL, 0.80),
        ] {
            MagneticCoil::new(center, axes, span, (col, glow, 8)).emit(target);
        }
        self.bell(center, axes).emit_hollow_shell(MAG_COIL, LINER_DARK, RIM_ALLOY, plume_glow, target);
    }
}

struct HullWidthTorch;

impl TorchAssembly for HullWidthTorch {
    fn bell(&self, center: Vec3, axes: (Vec3, Vec3, Vec3)) -> HollowBell {
        HollowBell::new(center - axes.2 * 0.25, (axes.2, axes.0), (1.18, 1.08), 16)
    }

    fn plume_reach(&self) -> f32 {
        5.40
    }

    fn emit_assembly(&self, center: Vec3, axes: (Vec3, Vec3, Vec3), plume_glow: f32, target: &mut dyn MeshTarget) {
        for (span, col, glow) in [
            ((-0.25, 0.96, -0.05, 0.86), REACTOR_DRUM, 0.0),
            ((-0.05, 0.88, 0.02, 0.88), MAG_COIL, 0.65),
            ((0.02, 0.74, 0.16, 0.66), TUNG_SHIELD, 0.0),
            ((0.30, 0.82, 0.36, 0.86), TUNG_SHIELD, 0.0),
            ((0.50, 0.94, 0.56, 0.98), MAG_COIL, 0.72),
            ((0.72, 1.04, 0.78, 1.07), TUNG_SHIELD, 0.0),
            ((0.84, 1.08, 0.90, 1.10), MAG_COIL, 0.80),
        ] {
            MagneticCoil::new(center, axes, span, (col, glow, 16)).emit(target);
        }
        self.bell(center, axes).emit_hollow_shell(TUNG_SHIELD, LINER_DARK, RIM_ALLOY, plume_glow, target);
    }
}

/// Pure-OOP `TorchAssembly` decorator appending the translucent Epstein plasma exhaust lance (`1` field).
struct PlumeVeil<T> {
    origin: T,
}

impl<T: TorchAssembly> PlumeVeil<T> {
    const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: TorchAssembly> TorchAssembly for PlumeVeil<T> {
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
            .emit_translucent_jet(plume_glow, FUSION_PALETTE, self.origin.plume_reach(), target);
    }
}

/// Sculpted Epstein-class magnetic-confinement `FusionTorch` composing `PlumeVeil` over compact or hull-width bells (`2` fields).
pub struct FusionTorchMesh {
    plume_glow: f32,
    archetype: MoldArchetype,
}

impl FusionTorchMesh {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn for_archetype(archetype: MoldArchetype, plume_glow: f32) -> Self {
        Self { plume_glow, archetype }
    }

    /// Secondary constructor for a standard 1-cell compact `FusionTorch`.
    pub const fn new(plume_glow: f32) -> Self {
        Self::for_archetype(MoldArchetype::FullCube, plume_glow)
    }

    pub fn emit(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let (uc, vc) = cell.center();
        let center = frame.point_at(uc, vc, floor_elev + 0.25);
        let ex = -frame.normal().normalize_or_zero();
        let sa = ex.cross(frame.tangent()).normalize_or_zero();
        let sb = ex.cross(sa).normalize_or_zero();
        let axes = (sa, sb, ex);
        match self.archetype {
            MoldArchetype::HalfSlab => PlumeVeil::new(HullWidthTorch).emit_assembly(center, axes, self.plume_glow, target),
            _ => PlumeVeil::new(CompactTorch).emit_assembly(center, axes, self.plume_glow, target),
        }
    }
}
