use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::super::cell::GridCell;
use super::super::cuboid::CuboidShape;
use super::super::diagonal_slope::DiagonalSlope;
use super::super::fin_plate::{FinPlate, FinWedge};
use super::super::gentle_ridge::GentleRidge;
use super::super::gentle_valley::GentleValley;
use super::super::gentle_wedge::GentleWedge;
use super::super::hull_plate::HullPlate;
use super::super::inverted_ridge::InvertedRidge;
use super::super::inverted_wedge::InvertedWedge;
use super::super::pyramid::PyramidPeak;
use super::super::ridge::RidgeCorner;
use super::super::shape::VoxelShape;
use super::super::stair::StairFlight;
use super::super::stair_corner::StairCorner;
use super::super::steep_wedge::{SteepCornerWedge, SteepWedge};
use super::super::timber_grain::MediumShape;
use super::super::valley::ValleyCorner;
use super::super::vertical_chamfer::VerticalChamfer;
use super::super::wedge::RampWedge;
use super::{BlockMold, MoldArchetype};

struct MiniatureBasis {
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    back: Vec3,
}

struct MiniatureTarget<'a> {
    basis: MiniatureBasis,
    center_xz: (f32, f32),
    scale: f32,
    out: &'a mut dyn MeshTarget,
}

impl MeshTarget for MiniatureTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let (b, (cx, cz), s) = (&self.basis, self.center_xz, self.scale);
        let map_pt = |p: Vec3| b.origin + b.right * ((p.x - cx) * s) + b.up * (p.y * s) + b.back * ((p.z - cz) * s);
        let map_n = |n: Vec3| (b.right * n.x + b.up * n.y + b.back * n.z).normalize_or_zero();
        let glow = quad.radiate(|g| g);
        let mapped = quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(map_pt(v0), map_pt(v1), map_pt(v2), map_pt(v3), map_n(n), col, glow)
        });
        self.out.push_quad(mapped);
    }
}

/// Handheld miniature 3D sculptor projecting a `BlockMold` into a palm basis (`2` fields).
pub(super) struct MoldMiniature {
    mold: BlockMold,
    side_color: Vec3,
}

impl MoldMiniature {
    pub(super) const fn new(mold: BlockMold, side_color: Vec3) -> Self {
        Self { mold, side_color }
    }

    pub(super) fn emit(
        self,
        origin: Vec3,
        right: Vec3,
        up: Vec3,
        forward: Vec3,
        scale: f32,
        target: &mut dyn MeshTarget,
    ) {
        let unit_frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        if let Some(spec) = self.mold.module_spec() {
            let (du, dv, dw) = spec.span().dimensions();
            let fit = scale / (du.max(dv).max(dw).max(1) as f32);
            let mut mini = MiniatureTarget {
                basis: MiniatureBasis { origin, right, up, back: -forward },
                center_xz: ((du as f32) * 0.25, (dv as f32) * 0.25),
                scale: fit,
                out: target,
            };
            crate::ModuleSculpture::new(crate::CellCoord::new(0, 0, 0), spec, 0.0).emit(&unit_frame, &mut mini);
            return;
        }
        let (arch, wedge, corner) = self.mold.resolve_orientation(Vec3::NEG_Z, &unit_frame);
        let mut mini = MiniatureTarget {
            basis: MiniatureBasis { origin, right, up, back: -forward },
            center_xz: (0.25, 0.25),
            scale,
            out: target,
        };
        let medium = self.mold.medium();
        let side_color = self.side_color;
        let mut emit = |raw: &dyn VoxelShape| {
            struct RefShape<'a>(&'a dyn VoxelShape);
            impl VoxelShape for RefShape<'_> {
                fn elevation_at(&self, u: f32, v: f32) -> f32 { self.0.elevation_at(u, v) }
                fn shape_color(&self) -> Vec3 { self.0.shape_color() }
                fn flat_base_envelope(&self) -> bool { self.0.flat_base_envelope() }
                fn emit_shape(&self, c: GridCell, b: f32, f: &SurfaceFrame, col: Vec3, t: &mut dyn MeshTarget) {
                    self.0.emit_shape(c, b, f, col, t);
                }
            }
            MediumShape::with_archetype(RefShape(raw), medium, arch, wedge)
                .emit_shape(GridCell::new(0, 0), 0.0, &unit_frame, side_color, &mut mini);
        };
        match arch {
            MoldArchetype::FullCube => emit(&CuboidShape::full_cube()),
            MoldArchetype::HalfSlab => emit(&CuboidShape::half_slab()),
            MoldArchetype::RampWedge => emit(&RampWedge::new(wedge)),
            MoldArchetype::SteppedStair => emit(&StairFlight::new(wedge)),
            MoldArchetype::PyramidApex => emit(&PyramidPeak::slope_aligned()),
            MoldArchetype::ConvexRidge => emit(&RidgeCorner::new(corner)),
            MoldArchetype::ConcaveValley => emit(&ValleyCorner::new(corner)),
            MoldArchetype::DiagonalRamp => emit(&DiagonalSlope::new(corner)),
            MoldArchetype::GentleLowerWedge => emit(&GentleWedge::lower(wedge)),
            MoldArchetype::GentleUpperWedge => emit(&GentleWedge::upper(wedge)),
            MoldArchetype::GentleLowerRidge => emit(&GentleRidge::lower(corner)),
            MoldArchetype::GentleUpperRidge => emit(&GentleRidge::upper(corner)),
            MoldArchetype::GentleLowerValley => emit(&GentleValley::lower(corner)),
            MoldArchetype::GentleUpperValley => emit(&GentleValley::upper(corner)),
            MoldArchetype::ConvexStairCorner => emit(&StairCorner::convex(corner)),
            MoldArchetype::ConcaveStairCorner => emit(&StairCorner::concave(corner)),
            MoldArchetype::InvertedWedge => emit(&InvertedWedge::new(wedge)),
            MoldArchetype::InvertedRidge => emit(&InvertedRidge::new(corner)),
            MoldArchetype::VerticalChamfer => emit(&VerticalChamfer::new(corner)),
            MoldArchetype::HullPlate => emit(&HullPlate::new(wedge)),
            MoldArchetype::SteepLowerWedge => emit(&SteepWedge::lower(wedge)),
            MoldArchetype::SteepUpperWedge => emit(&SteepWedge::upper(wedge)),
            MoldArchetype::FinPlate => emit(&FinPlate::new(wedge)),
            MoldArchetype::FinWedge => emit(&FinWedge::leading(wedge)),
            MoldArchetype::InvertedFinWedge => emit(&FinWedge::trailing(wedge)),
            MoldArchetype::SteepCornerWedge => emit(&SteepCornerWedge::new(corner)),
        }
    }
}
