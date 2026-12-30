use glam::Vec3;
use voxel_prism::BrickVolume as _;
use crate::{AtomMolding as _, MeshTarget};
use crate::block::{BlockMedium, GridCell};
use crate::frame::SurfaceFrame;
use crate::relief::{MoldedStructure, PerchSite, TurfScars, VehicleAssembly};
use super::atom::RawAtom;
use super::brick::BrickCell;
use super::colonize::BrickColumnView;
use super::structure::BrickStructure;

const LAYER_FLOOR_MARGIN: f32 = 0.05;

impl MoldedStructure for BrickStructure {
    fn vacant(&self) -> bool { self.bricks().vacant() }
    fn present_at(&self, u: i32, v: i32) -> bool { self.bricks().inner().column_present(u, v) }

    fn top_steps_at(&self, u: i32, v: i32, floor_steps: i32) -> i32 {
        self.bricks()
            .inner()
            .find_in_column_rev(u, v, |coord, _| {
                Some(((coord.ceiling_elev(self.datum()) / GridCell::SPAN).round() as i32).max(floor_steps))
            })
            .unwrap_or(floor_steps)
    }

    fn constrain_support(&self, cell: GridCell, planar: (f32, f32), mut h: f32, span: (f32, f32)) -> f32 {
        let (cu, cv) = cell.feed_coordinates(|gu, gv| (gu, gv));
        if !self.bricks().inner().column_present(cu, cv) { return h; }
        let ((u, v), (foot_elev, body_span)) = (planar, span);
        let (fu, fv) = cell.local_fraction(u, v);
        let view = BrickColumnView::new(self, (cu, cv));
        self.bricks().inner().visit_column(cu, cv, |coord, bcell| {
            let floor = coord.floor_elev(self.datum());
            match bcell {
                BrickCell::Empty => {}
                BrickCell::RawAtom(atom) => h = atom.at_floor(floor).constrain_support(fu, fv, h, foot_elev, body_span),
                BrickCell::ModuleAnchor(_) | BrickCell::ModuleProxy(_) => {
                    if view.airlock_open_passage(coord, bcell) != Some(true) {
                        h = RawAtom::full_cube(BlockMedium::TitaniumHull).at_floor(floor).constrain_support(fu, fv, h, foot_elev, body_span);
                    }
                }
            }
        });
        h
    }

    fn layer_occupied_at(&self, u: i32, v: i32, layer_elev: f32) -> bool { self.hit_coord_in_column(u, v, layer_elev).is_some() }
    fn locked_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> bool { false }

    fn medium_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        let Some(coord) = self.hit_coord_in_column(u, v, layer_elev) else {
            return super::atom_signal::HatchAnchorScan::new(self.bricks().inner(), self.datum())
                .anchor_at_layer(u, v, layer_elev)
                .and_then(|c| match self.bricks().cell_at(c) {
                    BrickCell::RawAtom(atom) => Some(atom.medium()),
                    _ => None,
                });
        };
        match self.bricks().cell_at(coord) {
            BrickCell::Empty => None,
            BrickCell::RawAtom(atom) => Some(atom.medium()),
            BrickCell::ModuleAnchor(spec) => Some(spec.medium()),
            BrickCell::ModuleProxy(_) => self.bricks().resolve_module(coord).map(|(_, s)| s.medium()),
        }
    }

    fn surface_coat_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::SurfaceCoat> {
        let coord = self.hit_coord_in_column(u, v, layer_elev)?;
        match self.bricks().cell_at(coord) { BrickCell::RawAtom(atom) => Some(atom.coat()), _ => None }
    }

    fn hull_integrity_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::HullIntegrity> {
        let coord = self.hit_coord_in_column(u, v, layer_elev)?;
        match self.bricks().cell_at(coord) {
            BrickCell::RawAtom(atom) => Some(atom.integrity()),
            BrickCell::ModuleAnchor(spec) => Some(spec.integrity()),
            BrickCell::ModuleProxy(_) => self.bricks().resolve_module(coord).map(|(_, s)| s.integrity()),
            BrickCell::Empty => None,
        }
    }

    fn hit_top_at(&self, cu: i32, cv: i32, u: f32, v: f32, ray_elev: f32) -> Option<f32> {
        let (fu, fv) = GridCell::new(cu, cv).local_fraction(u, v);
        self.bricks().inner().find_in_column_rev(cu, cv, |coord, bcell| {
            let floor = coord.floor_elev(self.datum());
            let hit = match bcell {
                BrickCell::Empty => false,
                BrickCell::RawAtom(atom) => atom.at_floor(floor).intercepts(fu, fv, ray_elev),
                BrickCell::ModuleAnchor(_) | BrickCell::ModuleProxy(_) => {
                    ray_elev >= floor - 0.02 && ray_elev <= floor + GridCell::SPAN + 0.02
                }
            };
            hit.then_some(coord.ceiling_elev(self.datum()))
        })
        .or_else(|| {
            super::atom_signal::HatchAnchorScan::new(self.bricks().inner(), self.datum())
                .ray_layer_top(cu, cv, u, v, ray_elev)
        })
    }

    fn perch_at(&self, u: i32, v: i32, layer_elev: f32, eu: f32, ev: f32, frame: &SurfaceFrame) -> Option<VehicleAssembly> {
        let coord = self.hit_coord_in_column(u, v, layer_elev)?;
        if matches!(self.bricks().cell_at(coord), BrickCell::Empty) {
            return None;
        }
        let seat_floor = coord.floor_elev(self.datum());
        if self.layer_occupied_at(u, v, seat_floor + GridCell::SPAN + LAYER_FLOOR_MARGIN)
            || self.layer_occupied_at(u, v, seat_floor + GridCell::SPAN * 2.0 + LAYER_FLOOR_MARGIN)
        {
            return None;
        }
        Some(PerchSite::new((u, v), seat_floor, frame).facing_eye((eu, ev)))
    }

    fn tripod_hub(&self, frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        let (mut hub, datum) = (None, self.datum());
        self.bricks().inner().visit_occupied_cells(|coord, cell| {
            if hub.is_none() {
                if let BrickCell::RawAtom(atom) = cell {
                    hub = atom.at_floor(coord.floor_elev(datum)).camera_tripod_hub(coord.grid_cell(), frame);
                }
            }
        });
        hub
    }

    fn emit_at(&self, cell: GridCell, frame: &SurfaceFrame, colors: (Vec3, Vec3), scars: &TurfScars, target: &mut dyn MeshTarget) -> bool {
        let (u, v) = cell.feed_coordinates(|gu, gv| (gu, gv));
        BrickColumnView::new(self, (u, v)).emit(cell, frame, colors, scars, target)
    }
}
