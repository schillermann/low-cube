use glam::Vec3;
use crate::frame::SurfaceFrame;
use crate::{MeshTarget, Quad};
use super::cell::GridCell;
use super::hex_shield::HexShieldCladding;
use super::shape::VoxelShape;
use super::timber_grain::BlockMedium;

/// Sculpted 3D Expanse-class titanium keel plating and hexagonal carbon-silicate heatshield cladding.
#[derive(Clone, Copy, Debug)]
pub struct AerospacePlating {
    medium: BlockMedium,
    cross_grain: bool,
}

impl AerospacePlating {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(medium: BlockMedium, cross_grain: bool) -> Self {
        Self { medium, cross_grain }
    }

    pub const fn sculpted_tones(medium: BlockMedium) -> (Vec3, Vec3) {
        match medium {
            BlockMedium::CarbonSilicate => HexShieldCladding::new(false).matte_tones(),
            _ => (Vec3::new(0.58, 0.63, 0.70), Vec3::new(0.42, 0.47, 0.54)),
        }
    }

    pub fn emit_cube(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        match self.medium {
            BlockMedium::CarbonSilicate => HexShieldCladding::new(self.cross_grain).emit_cube(cell, floor_elev, frame, target),
            _ => self.emit_titanium_cube(cell, floor_elev, frame, target),
        }
    }

    pub fn emit_shaped(
        &self,
        inner: &dyn VoxelShape,
        cell: GridCell,
        floor_elev: f32,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) {
        if matches!(self.medium, BlockMedium::CarbonSilicate) {
            HexShieldCladding::new(self.cross_grain).emit_shaped(inner, cell, floor_elev, frame, target);
            return;
        }
        let (cap, wall) = Self::sculpted_tones(self.medium);
        let glow = 0.03;
        let corners = cell.corner_points(frame, floor_elev);
        let mut coated = AerospaceFacetTarget {
            inner: target,
            up: frame.normal(),
            tones: (cap, wall, glow),
        };
        inner.emit_shape(cell, floor_elev, frame, wall, &mut coated);
        if inner.flat_base_envelope() {
            let [b0, b1, b2, b3] = corners;
            target.push_quad(Quad::glowing(b0, b3, b2, b1, -frame.normal(), wall * 0.88, glow * 0.5));
        }
    }

    fn emit_titanium_cube(&self, cell: GridCell, floor_elev: f32, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1), top) = (cell.u_bounds(), cell.v_bounds(), floor_elev + 0.5);
        let seam = Vec3::new(0.19, 0.22, 0.27);
        let plate_a = Vec3::new(0.58, 0.63, 0.70);
        let plate_b = Vec3::new(0.49, 0.54, 0.61);
        let rivet = Vec3::new(0.77, 0.82, 0.89);

        BlockMedium::emit_box(
            u0 + 0.014, u1 - 0.014, v0 + 0.014, v1 - 0.014,
            floor_elev + 0.008, top - 0.004, frame, seam, seam, true, target,
        );
        let mid_h = floor_elev + 0.25;
        BlockMedium::emit_box(u0, u1, v0, v1, floor_elev + 0.012, mid_h - 0.010, frame, plate_b, plate_b, true, target);
        BlockMedium::emit_box(u0, u1, v0, v1, mid_h + 0.010, top - 0.008, frame, plate_a, plate_a, false, target);

        let (um, vm, pad) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5, 0.012);
        if self.cross_grain {
            BlockMedium::emit_box(u0 + pad, u1 - pad, v0 + pad, vm - 0.009, top - 0.006, top + 0.008, frame, plate_a, plate_a, false, target);
            BlockMedium::emit_box(u0 + pad, u1 - pad, vm + 0.009, v1 - pad, top - 0.006, top + 0.008, frame, plate_b, plate_b, false, target);
        } else {
            BlockMedium::emit_box(u0 + pad, um - 0.009, v0 + pad, v1 - pad, top - 0.006, top + 0.008, frame, plate_a, plate_a, false, target);
            BlockMedium::emit_box(um + 0.009, u1 - pad, v0 + pad, v1 - pad, top - 0.006, top + 0.008, frame, plate_b, plate_b, false, target);
        }
        for (ru, rv) in [(u0 + 0.055, v0 + 0.055), (u1 - 0.055, v0 + 0.055), (u1 - 0.055, v1 - 0.055), (u0 + 0.055, v1 - 0.055)] {
            BlockMedium::emit_box(ru - 0.016, ru + 0.016, rv - 0.016, rv + 0.016, top + 0.006, top + 0.014, frame, rivet, rivet, false, target);
        }
    }
}

struct AerospaceFacetTarget<'a> {
    inner: &'a mut dyn MeshTarget,
    up: Vec3,
    tones: (Vec3, Vec3, f32),
}

impl MeshTarget for AerospaceFacetTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let (cap, wall, glow) = self.tones;
        let up = self.up;
        self.inner.push_quad(quad.transfer(|v0, v1, v2, v3, norm, _| {
            let tone = if norm.dot(up) > 0.25 { cap } else { wall };
            Quad::glowing(v0, v1, v2, v3, norm, tone, glow)
        }));
    }
}
