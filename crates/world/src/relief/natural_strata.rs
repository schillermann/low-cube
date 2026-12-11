use std::sync::OnceLock;
use crate::block::GridCell;
use super::corner::NaturalCrown;
use super::crust_vault::CrustVault;
use super::elevation::ReliefElevation;

const COMPACT_GRID_SPAN: i32 = 258;

/// Memoized natural planetary strata and inner crust vault geometry for a relief face (`3` fields).
pub struct NaturalStrata {
    origin: Box<dyn ReliefElevation>,
    grid: OnceLock<Vec<i16>>,
    half_span: i32,
}

/// Decorator evaluating continuous surface height through `NaturalStrata`'s memoized grid when covered (`2` fields).
struct MemoizedSurface<'a> {
    strata: &'a NaturalStrata,
    cell: GridCell,
}

impl<'a> MemoizedSurface<'a> {
    const fn new(strata: &'a NaturalStrata, cell: GridCell) -> Self {
        Self { strata, cell }
    }

    fn height_at(&self, u: f32, v: f32) -> f32 {
        let (cu, cv) = self.cell.feed_coordinates(|cu, cv| (cu, cv));
        let covered = cu.abs() + 1 <= self.strata.half_span && cv.abs() + 1 <= self.strata.half_span;
        if covered && (self.strata.grid.get().is_some() || self.strata.half_span <= COMPACT_GRID_SPAN) {
            let (fu, fv) = self.cell.local_fraction(u, v);
            self.strata.crown_at(cu, cv).surface_height(self.strata.elevation_at(cu, cv), fu, fv)
        } else {
            self.strata.origin.surface_height_at(u, v)
        }
    }
}

impl NaturalStrata {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: Box<dyn ReliefElevation>, grid: OnceLock<Vec<i16>>, half_span: i32) -> Self {
        Self { origin, grid, half_span }
    }

    /// Secondary constructor sizing the memoized natural grid for a face with `half_blocks` radius.
    pub fn in_span(origin: Box<dyn ReliefElevation>, half_blocks: i32) -> Self {
        Self::new(origin, OnceLock::new(), half_blocks + 2)
    }

    /// Inner planetary crust vault beneath this relief face.
    pub fn vault(&self) -> CrustVault {
        CrustVault::beneath(self.half_span - 2)
    }

    fn populate_grid(&self) -> &[i16] {
        let side = (self.half_span * 2 + 1) as usize;
        self.grid.get_or_init(|| {
            let mut cells = Vec::with_capacity(side * side);
            for gu in -self.half_span..=self.half_span {
                for gv in -self.half_span..=self.half_span {
                    cells.push(self.origin.elevation_at(gu, gv) as i16);
                }
            }
            cells
        })
    }

    /// Pristine discrete natural block elevation at (u, v) prior to any excavation.
    pub fn elevation_at(&self, u: i32, v: i32) -> i32 {
        if u.abs() <= self.half_span && v.abs() <= self.half_span {
            if let Some(table) = self.grid.get() {
                let side = (self.half_span * 2 + 1) as usize;
                return table[((u + self.half_span) as usize) * side + ((v + self.half_span) as usize)] as i32;
            }
        }
        self.origin.elevation_at(u, v)
    }

    /// Continuous natural surface elevation in meters at tangential coordinates (u, v).
    pub fn surface_height_at(&self, u: f32, v: f32) -> f32 {
        MemoizedSurface::new(self, GridCell::at_planar(u, v)).height_at(u, v)
    }

    /// Pristine `NaturalCrown` topology of the natural top layer at `(u, v)` without heap allocation.
    pub fn crown_at(&self, u: i32, v: i32) -> NaturalCrown {
        let _ = self.populate_grid();
        NaturalCrown::at(u, v, |gu, gv| self.elevation_at(gu, gv))
    }
}
