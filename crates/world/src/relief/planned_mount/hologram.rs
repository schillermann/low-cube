use glam::Vec3;
use crate::block::{BlockMedium, GridCell};
use crate::frame::SurfaceFrame;
use crate::{AtomMolding as _, HologramProjection, MeshTarget, Quad, RawAtom};
use super::{MountDomain, BLOCK_STEP};

/// `MeshTarget` decorator projecting solid block geometry into a translucent glowing hologram (`4` fields).
struct HologramTarget<'a> {
    inner: &'a mut dyn MeshTarget,
    center: Vec3,
    shift: Vec3,
    domain: MountDomain,
}

impl MeshTarget for HologramTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let raw_glow = quad.radiate(|g| g);
        if raw_glow > 1.5 || raw_glow < 0.0 {
            return;
        }
        let tint = self.domain.tint_color();
        let glow = self.domain.glow_strength();
        self.inner.push_quad(quad.transfer(|v0, v1, v2, v3, norm, col| {
            let holo_col = col.lerp(tint, 0.70);
            Quad::glowing(
                v0.lerp(self.center, 0.024) + self.shift,
                v1.lerp(self.center, 0.024) + self.shift,
                v2.lerp(self.center, 0.024) + self.shift,
                v3.lerp(self.center, 0.024) + self.shift,
                norm,
                holo_col,
                glow,
            )
        }));
    }
}

/// `MeshTarget` decorator translating and tinting luminous corner docking brackets (`3` fields).
struct BracketShiftTarget<'a> {
    shift: Vec3,
    col: Vec3,
    inner: &'a mut dyn MeshTarget,
}

impl MeshTarget for BracketShiftTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let (s, col) = (self.shift, self.col);
        self.inner.push_quad(quad.transfer(|v0, v1, v2, v3, norm, _| {
            Quad::glowing(v0 + s, v1 + s, v2 + s, v3 + s, norm, col, 0.94)
        }));
    }
}

/// Local surface-frame hologram projection canvas for `MountSite` (`3` private fields).
pub(super) struct SiteCanvas<'a> {
    frame: &'a SurfaceFrame,
    shift: Vec3,
    domain: MountDomain,
}

impl<'a> SiteCanvas<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(frame: &'a SurfaceFrame, shift: Vec3, domain: MountDomain) -> Self {
        Self { frame, shift, domain }
    }

    pub(super) fn emit_module(
        self,
        anchor: crate::CellCoord,
        spec: crate::ModuleSpec,
        center: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let mut projected = HologramProjection::new(target);
        {
            let mut holo = HologramTarget {
                inner: &mut projected,
                center,
                shift: self.shift,
                domain: self.domain,
            };
            crate::ModuleSculpture::new(anchor, spec, 0.0).emit(self.frame, &mut holo);
        }
        let mut shifted = BracketShiftTarget {
            shift: self.shift,
            col: self.domain.bracket_color(),
            inner: &mut projected,
        };
        crate::SpanHologram::new(anchor, spec, self.domain)
            .emit(0.0, self.frame, self.domain.obstructed(), &mut shifted);
    }

    pub(super) fn emit_span_brackets(
        self,
        anchor: crate::CellCoord,
        spec: crate::ModuleSpec,
        target: &mut dyn MeshTarget,
    ) {
        let mut projected = HologramProjection::new(target);
        let mut shifted = BracketShiftTarget {
            shift: self.shift,
            col: self.domain.bracket_color(),
            inner: &mut projected,
        };
        crate::SpanHologram::new(anchor, spec, self.domain)
            .emit(0.0, self.frame, self.domain.obstructed(), &mut shifted);
    }

    /// Emits austere Expanse construction-laser ground perimeter, `FRONT` arrow, and wireframe cage (amber/red, zero solid fill).
    pub(super) fn emit_alignment_only(
        self,
        cell: GridCell,
        floor_elev: f32,
        spec: Option<crate::ModuleSpec>,
        target: &mut dyn MeshTarget,
    ) {
        let col = if self.domain.obstructed() {
            Vec3::new(0.96, 0.24, 0.20)
        } else {
            Vec3::new(0.98, 0.62, 0.14)
        };
        if let Some(module_spec) = spec {
            let (u, v) = cell.feed_coordinates(|cu, cv| (cu, cv));
            let (du, dv, dw) = module_spec.span().dimensions();
            let step = GridCell::SPAN;
            let bounds = [
                (u as f32) * step,
                ((u + i32::from(du)) as f32) * step,
                (v as f32) * step,
                ((v + i32::from(dv)) as f32) * step,
                floor_elev,
                floor_elev + (dw as f32) * step,
            ];
            self.emit_laser_span(bounds, col, target);
            return;
        }
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let (z0, z1) = (floor_elev, floor_elev + BLOCK_STEP);
        let (arm, thick) = (0.105, 0.012);
        let mut rod = |au0: f32, au1: f32, av0: f32, av1: f32, az0: f32, az1: f32| {
            let mut shifted = BracketShiftTarget { shift: self.shift, col, inner: target };
            BlockMedium::emit_box(au0, au1, av0, av1, az0, az1, self.frame, col, col, false, &mut shifted);
        };
        for &(cu, su) in &[(u0, 1.0f32), (u1, -1.0f32)] {
            let (bu0, bu1) = if su > 0.0 { (cu, cu + arm) } else { (cu - arm, cu) };
            let (tu0, tu1) = if su > 0.0 { (cu, cu + thick) } else { (cu - thick, cu) };
            for &(cv, sv) in &[(v0, 1.0f32), (v1, -1.0f32)] {
                let (bv0, bv1) = if sv > 0.0 { (cv, cv + arm) } else { (cv - arm, cv) };
                let (tv0, tv1) = if sv > 0.0 { (cv, cv + thick) } else { (cv - thick, cv) };
                for &(cz, sz) in &[(z0, 1.0f32), (z1, -1.0f32)] {
                    let (bz0, bz1) = if sz > 0.0 { (cz, cz + arm) } else { (cz - arm, cz) };
                    let (tz0, tz1) = if sz > 0.0 { (cz, cz + thick) } else { (cz - thick, cz) };
                    rod(bu0, bu1, tv0, tv1, tz0, tz1);
                    rod(tu0, tu1, bv0, bv1, tz0, tz1);
                    rod(tu0, tu1, tv0, tv1, bz0, bz1);
                }
            }
        }
    }

    fn emit_laser_span(self, bounds: [f32; 6], col: Vec3, target: &mut dyn MeshTarget) {
        let [u0, u1, v0, v1, h0, h1] = bounds;
        let t = 0.014_f32;
        let mut rod = |au0: f32, au1: f32, av0: f32, av1: f32, az0: f32, az1: f32| {
            let mut shifted = BracketShiftTarget { shift: self.shift, col, inner: target };
            BlockMedium::emit_box(au0, au1, av0, av1, az0, az1, self.frame, col, col, false, &mut shifted);
        };
        // Ground & crown 12-edge austere laser wireframe cage
        for &(hz0, hz1) in &[(h0 + 0.008, h0 + 0.008 + t), (h1 - t, h1)] {
            rod(u0, u1, v0, v0 + t, hz0, hz1);
            rod(u0, u1, v1 - t, v1, hz0, hz1);
            rod(u0, u0 + t, v0, v1, hz0, hz1);
            rod(u1 - t, u1, v0, v1, hz0, hz1);
        }
        for &(cu0, cu1) in &[(u0, u0 + t), (u1 - t, u1)] {
            for &(cv0, cv1) in &[(v0, v0 + t), (v1 - t, v1)] {
                rod(cu0, cu1, cv0, cv1, h0, h1);
            }
        }
        // Ground FRONT directional chevron pointing outward from the machine's front console side (+V)
        let mid_u = (u0 + u1) * 0.5;
        let fz = h0 + 0.018;
        let tip = self.frame.point_at(mid_u, v1 + 0.24, fz) + self.shift;
        let left_w = self.frame.point_at(mid_u - 0.16, v1 + 0.08, fz) + self.shift;
        let right_w = self.frame.point_at(mid_u + 0.16, v1 + 0.08, fz) + self.shift;
        let inner = self.frame.point_at(mid_u, v1 + 0.15, fz) + self.shift;
        let n = self.frame.normal();
        target.push_quad(Quad::glowing(left_w, inner, tip, tip.lerp(left_w, 0.15), n, col, 0.94));
        target.push_quad(Quad::glowing(inner, right_w, tip.lerp(right_w, 0.15), tip, n, col, 0.94));
    }

    pub(super) fn emit_atom(
        self,
        atom: RawAtom,
        cell: GridCell,
        floor_elev: f32,
        center: Vec3,
        target: &mut dyn MeshTarget,
    ) {
        let mut projected = HologramProjection::new(target);
        let tint = self.domain.tint_color();
        {
            let mut holo = HologramTarget {
                inner: &mut projected,
                center,
                shift: self.shift,
                domain: self.domain,
            };
            atom.at_floor(floor_elev)
                .with_shape(|s| s.emit_shape(cell, floor_elev, self.frame, tint, &mut holo));
        }
        self.emit_cell_brackets(cell, floor_elev, &mut projected);
    }

    fn emit_cell_brackets(self, cell: GridCell, floor_elev: f32, target: &mut dyn MeshTarget) {
        let ((u0, u1), (v0, v1)) = (cell.u_bounds(), cell.v_bounds());
        let (z0, z1) = (floor_elev, floor_elev + BLOCK_STEP);
        let (arm, thick) = (0.105, 0.014);
        let col = self.domain.bracket_color();
        let mut rod = |au0: f32, au1: f32, av0: f32, av1: f32, az0: f32, az1: f32| {
            let mut shifted = BracketShiftTarget { shift: self.shift, col, inner: target };
            BlockMedium::emit_box(au0, au1, av0, av1, az0, az1, self.frame, col, col, false, &mut shifted);
        };
        for &(cu, su) in &[(u0, 1.0f32), (u1, -1.0f32)] {
            let (bu0, bu1) = if su > 0.0 { (cu, cu + arm) } else { (cu - arm, cu) };
            let (tu0, tu1) = if su > 0.0 { (cu, cu + thick) } else { (cu - thick, cu) };
            for &(cv, sv) in &[(v0, 1.0f32), (v1, -1.0f32)] {
                let (bv0, bv1) = if sv > 0.0 { (cv, cv + arm) } else { (cv - arm, cv) };
                let (tv0, tv1) = if sv > 0.0 { (cv, cv + thick) } else { (cv - thick, cv) };
                for &(cz, sz) in &[(z0, 1.0f32), (z1, -1.0f32)] {
                    let (bz0, bz1) = if sz > 0.0 { (cz, cz + arm) } else { (cz - arm, cz) };
                    let (tz0, tz1) = if sz > 0.0 { (cz, cz + thick) } else { (cz - thick, cz) };
                    rod(bu0, bu1, tv0, tv1, tz0, tz1);
                    rod(tu0, tu1, bv0, bv1, tz0, tz1);
                    rod(tu0, tu1, tv0, tv1, bz0, bz1);
                }
            }
        }
    }
}
