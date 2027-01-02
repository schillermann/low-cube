use glam::Vec3;
use crate::block::{BlockMedium, GridCell};
use super::super::super::vehicle_assembly::VehiclePart;

const AABB_MARGIN: f32 = 1.25;

/// Immutable column-indexed spatial accelerator, wall-display index, and local AABB for a `CraftBlueprint` (`4` fields).
#[derive(Clone, Debug, PartialEq)]
pub struct HullGrid {
    bounds: (Vec3, Vec3),
    columns: Vec<((i32, i32), u16, u16)>,
    ordered_indices: Vec<u16>,
    display_indices: Vec<u16>,
}

impl HullGrid {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        bounds: (Vec3, Vec3),
        columns: Vec<((i32, i32), u16, u16)>,
        ordered_indices: Vec<u16>,
        display_indices: Vec<u16>,
    ) -> Self {
        Self { bounds, columns, ordered_indices, display_indices }
    }

    /// Secondary constructor indexing all parts by planar `(u, v)` column (lowest-floor sole first per column).
    pub fn of(parts: &[VehiclePart], wheel_lift: f32) -> Self {
        if parts.is_empty() {
            return Self::new((Vec3::ZERO, Vec3::ZERO), Vec::new(), Vec::new(), Vec::new());
        }
        let mut min_p = Vec3::splat(f32::INFINITY);
        let mut max_p = Vec3::splat(f32::NEG_INFINITY);
        let mut keyed: Vec<((i32, i32), f32, u16)> = Vec::with_capacity(parts.len());
        let mut display_indices = Vec::new();
        for (idx, part) in parts.iter().enumerate() {
            let (col, floor, _) = part.seat_slot();
            let cx = (col.0 as f32) * GridCell::SPAN;
            let cz = (col.1 as f32) * GridCell::SPAN;
            let cy = floor + wheel_lift;
            min_p = min_p.min(Vec3::new(cx, cy, cz));
            max_p = max_p.max(Vec3::new(cx, cy + GridCell::SPAN, cz));
            if let Ok(slot) = u16::try_from(idx) {
                keyed.push((col, floor, slot));
                if part.block_medium() == BlockMedium::WallDisplay {
                    display_indices.push(slot);
                }
            }
        }
        keyed.sort_unstable_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        let mut columns = Vec::new();
        let mut ordered_indices = Vec::with_capacity(keyed.len());
        let mut i = 0;
        while i < keyed.len() {
            let col = keyed[i].0;
            let start = ordered_indices.len() as u16;
            while i < keyed.len() && keyed[i].0 == col {
                ordered_indices.push(keyed[i].2);
                i += 1;
            }
            let len = (ordered_indices.len() as u16) - start;
            columns.push((col, start, len));
        }
        let margin = Vec3::new(AABB_MARGIN, AABB_MARGIN + 1.5, AABB_MARGIN);
        Self::new((min_p - margin, max_p + margin), columns, ordered_indices, display_indices)
    }

    pub fn encloses_point(&self, local: Vec3) -> bool {
        !self.columns.is_empty()
            && local.x >= self.bounds.0.x
            && local.x <= self.bounds.1.x
            && local.y >= self.bounds.0.y
            && local.y <= self.bounds.1.y
            && local.z >= self.bounds.0.z
            && local.z <= self.bounds.1.z
    }

    pub const fn max_y(&self) -> f32 {
        self.bounds.1.y
    }

    pub fn overlaps_box(&self, min_b: Vec3, max_b: Vec3) -> bool {
        !self.columns.is_empty()
            && max_b.x >= self.bounds.0.x
            && min_b.x <= self.bounds.1.x
            && max_b.y >= self.bounds.0.y
            && min_b.y <= self.bounds.1.y
            && max_b.z >= self.bounds.0.z
            && min_b.z <= self.bounds.1.z
    }

    pub fn visit_soles(&self, parts: &[VehiclePart], mut visitor: impl FnMut(&VehiclePart)) {
        for &(_, start, _) in &self.columns {
            if let Some(&idx) = self.ordered_indices.get(usize::from(start)) {
                if let Some(part) = parts.get(usize::from(idx)) {
                    visitor(part);
                }
            }
        }
    }

    pub fn displays_present(&self) -> bool {
        !self.display_indices.is_empty()
    }

    pub fn visit_displays(&self, parts: &[VehiclePart], mut visitor: impl FnMut(&VehiclePart)) {
        for &idx in &self.display_indices {
            if let Some(part) = parts.get(usize::from(idx)) {
                visitor(part);
            }
        }
    }

    pub fn visit_region(
        &self,
        parts: &[VehiclePart],
        u_range: (i32, i32),
        v_range: (i32, i32),
        mut visitor: impl FnMut(&VehiclePart) -> bool,
    ) {
        if self.columns.is_empty() {
            return;
        }
        let start_col = self.columns.partition_point(|&(col, _, _)| col.0 < u_range.0);
        for &(col, start, len) in &self.columns[start_col..] {
            if col.0 > u_range.1 {
                break;
            }
            if col.1 < v_range.0 || col.1 > v_range.1 {
                continue;
            }
            let s = usize::from(start);
            let e = s + usize::from(len);
            for &idx in &self.ordered_indices[s..e] {
                if let Some(part) = parts.get(usize::from(idx)) {
                    if visitor(part) {
                        return;
                    }
                }
            }
        }
    }
}
