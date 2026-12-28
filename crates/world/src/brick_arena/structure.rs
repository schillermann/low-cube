use glam::Vec3;
use crate::AtomMolding as _;
use crate::block::BlockMedium;
use crate::relief::TurfScars;
use crate::frame::SurfaceFrame;
use super::arena::BrickArena;
use super::atom::RawAtom;
use super::brick::BrickCell;
use super::colonize::{BrickColumnView, TurfColonization};
use super::coord::CellCoord;
use super::hatch_motion::ActiveHatches;
use super::inertia::{BrickVolume, DismantledSpan, InertialBricks};
use super::module_spec::ModuleSpec;
use super::sweep::{BrickSweep, MediumSiteScan};

const LAYER_FLOOR_MARGIN: f32 = 0.05;
const LAYER_CEILING_MARGIN: f32 = 0.48;

/// Unified 3D structure backed by `InertialBricks<BrickArena>` (`3` fields, `0` per-cell heap allocations).
#[derive(Clone)]
pub struct BrickStructure {
    bricks: InertialBricks<BrickArena>,
    datum: f32,
    hatches: ActiveHatches,
}

impl BrickStructure {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bricks: InertialBricks<BrickArena>, datum: f32, hatches: ActiveHatches) -> Self {
        Self { bricks, datum, hatches }
    }

    pub fn untouched() -> Self {
        Self::new(InertialBricks::wrapping(BrickArena::untouched()), 0.0, ActiveHatches::empty())
    }

    pub const fn bricks(&self) -> &InertialBricks<BrickArena> { &self.bricks }
    pub const fn datum(&self) -> f32 { self.datum }
    pub fn active_brick_count(&self) -> usize { self.bricks.inner().active_brick_count() }
    pub fn allocated_brick_bytes(&self) -> usize { self.bricks.inner().allocated_brick_bytes() }
    pub const fn total_mass_kg(&self) -> f64 { self.bricks.total_mass_kg() }
    pub fn center_of_mass(&self) -> glam::DVec3 { self.bricks.center_of_mass() }
    pub fn inertia_matrix(&self) -> glam::DMat3 { self.bricks.inertia_matrix() }

    pub(super) fn place_raw(&mut self, coord: CellCoord, atom: RawAtom) -> BrickCell {
        self.bricks.place_atom(coord, atom)
    }

    pub(super) fn dismantle_coord(&mut self, coord: CellCoord) -> DismantledSpan {
        self.hatches.cancel(coord);
        self.bricks.dismantle_at(coord)
    }

    pub fn insert_atom(&mut self, u: i32, v: i32, floor_elev: f32, mut atom: RawAtom) {
        let coord = CellCoord::from_floor(u, v, floor_elev, self.datum);
        if BrickColumnView::new(self, (u, v)).covered_above(coord) {
            atom = atom.smothered();
        }
        let _ = self.bricks.place_atom(coord, atom);
        if atom.at_floor(floor_elev).smothers_turf() {
            self.smother_below(coord);
        }
    }

    pub fn place_module_at(&mut self, anchor: CellCoord, spec: ModuleSpec) -> bool {
        if !self.bricks.place_module(anchor, spec) {
            return false;
        }
        let (du, dv, _) = spec.span().dimensions();
        for ov in 0..dv {
            for ou in 0..du {
                self.smother_below(anchor.shifted(ou as i32, ov as i32, 0));
            }
        }
        true
    }

    fn smother_below(&mut self, coord: CellCoord) {
        self.mutate_atom_at(coord.shifted(0, 0, -1), RawAtom::smothered);
    }

    pub(super) fn mutate_atom_at(&mut self, coord: CellCoord, f: impl FnOnce(RawAtom) -> RawAtom) -> bool {
        let BrickCell::RawAtom(prior) = self.bricks.cell_at(coord) else { return false };
        let next = f(prior);
        if next != prior {
            let _ = self.bricks.place_atom(coord, next);
        }
        true
    }

    pub(super) fn hit_coord_in_column(&self, u: i32, v: i32, layer_elev: f32) -> Option<CellCoord> {
        self.bricks.inner().find_in_column_rev(u, v, |coord, _| {
            let floor = coord.floor_elev(self.datum);
            (layer_elev >= floor - LAYER_FLOOR_MARGIN && layer_elev <= floor + LAYER_CEILING_MARGIN)
                .then_some(coord)
        })
    }

    pub fn remove_at(&mut self, u: i32, v: i32, layer_elev: f32) -> Option<(DismantledSpan, bool)> {
        let coord = self.hit_coord_in_column(u, v, layer_elev)?;
        self.hatches.cancel(coord);
        let dismantled = self.bricks.dismantle_at(coord);
        if matches!(dismantled, DismantledSpan::Vacant) {
            return None;
        }
        Some((dismantled, !self.bricks.inner().column_present(u, v)))
    }

    pub fn shift_elevation(&mut self, dz: f32) { self.datum += dz; }
    pub fn rotate_around(&mut self, piv_u: i32, piv_v: i32) { BrickSweep::new(self).rotate_around(piv_u, piv_v); }
    pub fn translate_by(&mut self, du: i32, dv: i32, dz: f32) -> Vec<(i32, i32, f32)> { BrickSweep::new(self).translate_by(du, dv, dz) }
    pub fn settle_gravity(&mut self, ground_fn: impl Fn(i32, i32) -> f32, scars: &mut TurfScars) -> Vec<(i32, i32)> { BrickSweep::new(self).settle_gravity(ground_fn, scars) }
    pub fn clear_in(&mut self, u_bounds: (i32, i32), v_bounds: (i32, i32)) { BrickSweep::new(self).clear_sector_rect(u_bounds, v_bounds); }
    pub fn collect_medium_sites(&self, medium: BlockMedium, frame: &SurfaceFrame, out: &mut Vec<(Vec3, Vec3)>) { MediumSiteScan::new(self).collect(medium, frame, out); }
    pub fn covers_ground_at(&self, u: i32, v: i32, ground_top: f32) -> bool { BrickColumnView::new(self, (u, v)).covers_ground(ground_top) }
    pub fn bare_surface_at(&self, u: i32, v: i32, ground_bare: bool) -> bool { BrickColumnView::new(self, (u, v)).bare_surface(ground_bare) }
    pub fn verdant_near_step(&self, u: i32, v: i32, target_step: i32) -> bool { BrickColumnView::new(self, (u, v)).verdant_near_step(target_step) }
    pub fn confine_niche(&self, u: i32, v: i32, ground_h: f32, elev: f32) -> Option<f32> { BrickColumnView::new(self, (u, v)).confine_niche(ground_h, elev) }

    pub fn colonize_turf(&mut self, dt: f32, verdant_neighbors: impl Fn(i32, i32, i32) -> u32) -> (Vec<(i32, i32)>, bool) {
        TurfColonization::new(self).advance(dt, verdant_neighbors)
    }

    pub fn step_camera_turn(&mut self, u: i32, v: i32, delta_steps: i32) -> Option<(i32, i32)> {
        let hit = self.bricks.inner().find_in_column_rev(u, v, |coord, cell| {
            let BrickCell::RawAtom(mut atom) = cell else { return None };
            atom.step_camera_turn(delta_steps).then_some((coord, atom))
        });
        if let Some((coord, atom)) = hit {
            let _ = self.bricks.place_atom(coord, atom);
            return Some((u, v));
        }
        let mut found = None;
        self.bricks.inner().visit_occupied_cells(|coord, cell| {
            if found.is_none() && matches!(cell, BrickCell::RawAtom(a) if a.medium() == BlockMedium::FieldCamera) {
                found = Some(coord);
            }
        });
        let coord = found?;
        if let BrickCell::RawAtom(mut atom) = self.bricks.cell_at(coord) {
            if atom.step_camera_turn(delta_steps) {
                let _ = self.bricks.place_atom(coord, atom);
                return Some(coord.planar());
            }
        }
        None
    }

    pub fn revise_atom_at(
        &mut self,
        u: i32,
        v: i32,
        layer_elev: f32,
        edit: impl FnOnce(RawAtom) -> Option<RawAtom>,
    ) -> Option<(i32, i32, RawAtom)> {
        let coord = self.hit_coord_in_column(u, v, layer_elev)?;
        match self.bricks.cell_at(coord) {
            BrickCell::RawAtom(atom) => {
                let next = edit(atom)?;
                let _ = self.bricks.place_atom(coord, next);
                Some((u, v, next))
            }
            BrickCell::ModuleAnchor(_) | BrickCell::ModuleProxy(_) => {
                let (anchor, spec) = self.bricks.resolve_module(coord)?;
                let probe = RawAtom::full_cube(spec.medium()).with_integrity(spec.integrity());
                let next = edit(probe)?;
                if next.integrity() == spec.integrity() {
                    return None;
                }
                let _ = self.bricks.dismantle_at(anchor);
                let _ = self.bricks.place_module(anchor, spec.with_hull_integrity(next.integrity()));
                Some((anchor.planar().0, anchor.planar().1, next))
            }
            BrickCell::Empty => None,
        }
    }

    pub fn coat_at(&mut self, u: i32, v: i32, layer_elev: f32, coat: crate::SurfaceCoat) -> Option<(i32, i32)> {
        self.revise_atom_at(u, v, layer_elev, |a| (a.paintable() && a.coat() != coat).then(|| a.with_coat(coat)))
            .map(|(cu, cv, _)| (cu, cv))
    }

    pub fn apply_signal_at(&mut self, u: i32, v: i32, layer_elev: f32, command: crate::SignalCommand) -> Option<bool> {
        let coord = self
            .hit_coord_in_column(u, v, layer_elev)
            .filter(|&c| {
                !matches!(self.bricks.cell_at(c), BrickCell::RawAtom(a) if a.medium().boarding_access())
            })
            .or_else(|| {
                super::atom_signal::HatchAnchorScan::new(self.bricks.inner(), self.datum)
                    .panel_anchor_at_layer(u, v, layer_elev)
            })?;
        let BrickCell::RawAtom(mut atom) = self.bricks.cell_at(coord) else { return None };
        let active = if command == crate::SignalCommand::Toggle && atom.medium() == BlockMedium::CockpitHatch {
            self.hatches.toggle(coord, &mut atom)?
        } else {
            self.hatches.cancel(coord);
            super::atom_signal::AtomSignal::new(&mut atom).apply(command)?
        };
        let _ = self.bricks.place_atom(coord, atom);
        Some(active)
    }

    pub fn hatches_active(&self) -> bool {
        self.hatches.active()
    }

    pub fn step_hatches(&mut self, dt: f32, on_changed: impl FnMut(CellCoord)) -> bool {
        self.hatches.step(dt, &mut self.bricks, on_changed)
    }
}
