use std::collections::HashMap;
use glam::Vec3;
use crate::block::{GridCell, SurfaceCoat};
use crate::brick_arena::{BrickCell, CellCoord};
use crate::frame::SurfaceFrame;
use crate::grid_body::GridBody;
use crate::HullIntegrity;
use super::super::super::MoldedStructure;
use super::dock_query::mast_world_point;

const SHIPYARD_LINK_RADIUS: f32 = 12.0;

/// Shipyard crane batch operations for whole-hull livery spraying and automated layer-by-layer welding (`1` field).
pub(super) struct ShipyardCraneOps<'a> {
    rigs: &'a mut HashMap<(i32, i32), GridBody>,
}

impl<'a> ShipyardCraneOps<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(rigs: &'a mut HashMap<(i32, i32), GridBody>) -> Self {
        Self { rigs }
    }

    fn nearest_occupied_mast(
        rigs: &HashMap<(i32, i32), GridBody>,
        frame: &SurfaceFrame,
        probe: Vec3,
    ) -> Option<((i32, i32), Vec3)> {
        let (pu, pv) = frame.decompose(probe);
        rigs.iter()
            .filter_map(|(&mast, rig)| {
                if rig.structure().vacant() {
                    return None;
                }
                let arm = rig.rig_arm()?;
                let mw = mast_world_point(mast, arm.ground_top(), frame);
                let (mu, mv) = frame.decompose(mw);
                let dist = (pu - mu).hypot(pv - mv);
                (dist <= SHIPYARD_LINK_RADIUS).then_some((dist, mast, mw))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, mast, mw)| (mast, mw))
    }

    pub(super) fn nearby_occupied(
        rigs: &HashMap<(i32, i32), GridBody>,
        frame: &SurfaceFrame,
        probe: Vec3,
    ) -> Option<(Vec3, u32, u32)> {
        let (mast, mw) = Self::nearest_occupied_mast(rigs, frame, probe)?;
        let rig = rigs.get(&mast)?;
        let (mut paintable, mut frames) = (0u32, 0u32);
        rig.structure().bricks().inner().visit_occupied_cells(|_, cell| match cell {
            BrickCell::RawAtom(atom) => {
                if atom.integrity().frame() {
                    frames = frames.saturating_add(1);
                } else if atom.paintable() {
                    paintable = paintable.saturating_add(1);
                }
            }
            BrickCell::ModuleAnchor(spec) if spec.integrity().frame() => {
                frames = frames.saturating_add(1);
            }
            _ => {}
        });
        Some((mw, paintable, frames))
    }

    pub(super) fn weld_next_layer(self, frame: &SurfaceFrame, mast_world: Vec3) -> Option<(u32, Vec3, (i32, i32))> {
        let (mast, _) = Self::nearest_occupied_mast(self.rigs, frame, mast_world)?;
        let rig = self.rigs.get_mut(&mast)?;
        let datum = rig.structure().datum();
        let mut lowest_w: Option<i32> = None;
        let mut candidates: Vec<(CellCoord, BrickCell)> = Vec::new();
        rig.structure().bricks().inner().visit_occupied_cells(|coord, cell| {
            let is_frame = match cell {
                BrickCell::RawAtom(a) => a.integrity().frame(),
                BrickCell::ModuleAnchor(s) => s.integrity().frame(),
                _ => false,
            };
            if is_frame {
                let (_, _, w) = coord.components();
                lowest_w = Some(lowest_w.map_or(w, |cur| cur.min(w)));
                candidates.push((coord, cell));
            }
        });
        let target_w = lowest_w?;
        let (mut sum_u, mut sum_v, mut welded_n, mut remaining) = (0.0f32, 0.0f32, 0u32, 0u32);
        for (coord, cell) in candidates {
            let (u, v, w) = coord.components();
            if w != target_w {
                remaining = remaining.saturating_add(1);
                continue;
            }
            let floor = coord.floor_elev(datum);
            match cell {
                BrickCell::RawAtom(_) => {
                    let _ = rig.revise_atom_at(u, v, floor + 0.05, |a| Some(a.welded()));
                }
                BrickCell::ModuleAnchor(_) => {
                    let _ = rig.revise_atom_at(u, v, floor + 0.05, |a| Some(a.with_integrity(HullIntegrity::Intact)));
                }
                _ => continue,
            }
            let (cu, cv) = GridCell::new(u, v).center();
            sum_u += cu;
            sum_v += cv;
            welded_n = welded_n.saturating_add(1);
        }
        let inv = 1.0 / (welded_n.max(1) as f32);
        let layer_elev = (target_w as f32) * GridCell::SPAN + datum + GridCell::SPAN * 0.5;
        let layer_world = frame.point_at(sum_u * inv, sum_v * inv, layer_elev);
        Some((remaining, layer_world, mast))
    }

    pub(super) fn coat_docked_hull(
        self,
        frame: &SurfaceFrame,
        mast_world: Vec3,
        coat: SurfaceCoat,
    ) -> Option<(u32, Vec3, (i32, i32))> {
        let (mast, mw) = Self::nearest_occupied_mast(self.rigs, frame, mast_world)?;
        let rig = self.rigs.get_mut(&mast)?;
        let datum = rig.structure().datum();
        let mut targets: Vec<(i32, i32, f32)> = Vec::new();
        rig.structure().bricks().inner().visit_occupied_cells(|coord, cell| {
            if let BrickCell::RawAtom(atom) = cell {
                if atom.paintable() {
                    let (u, v, _) = coord.components();
                    targets.push((u, v, coord.floor_elev(datum) + 0.05));
                }
            }
        });
        let mut painted = 0u32;
        for (u, v, elev) in targets {
            if rig.revise_atom_at(u, v, elev, |a| a.paintable().then(|| a.with_coat(coat))).is_some() {
                painted = painted.saturating_add(1);
            }
        }
        (painted > 0).then_some((painted, mw, mast))
    }

    pub(super) fn board_clamped_by_id(
        rigs: &HashMap<(i32, i32), GridBody>,
        frame: &SurfaceFrame,
        craft: crate::CraftIdentity,
    ) -> Option<crate::VehicleAssembly> {
        if !craft.assigned() {
            return None;
        }
        for (&mast, rig) in rigs {
            let Some(arm) = rig.rig_arm() else { continue };
            if rig.structure().vacant() || arm.slewing() {
                continue;
            }
            let probe = crate::relief::craft_cluster::CraftCluster::new(rig.structure().clone());
            if !probe.spacefaring() {
                continue;
            }
            let mw = mast_world_point(mast, arm.ground_top(), frame);
            let ray = crate::relief::SurfaceSightRay::new(mw, frame.tangent());
            if let Some(assembly) = probe.into_clamped_vehicle(mw, ray, frame) {
                if assembly.identity() == craft {
                    return Some(assembly);
                }
            }
        }
        None
    }

    pub(super) fn capture_sector(rigs: &HashMap<(i32, i32), GridBody>, gsu: i32, gsv: i32) -> Vec<crate::RigSnapshot> {
        let (u0, v0) = (gsu * 8, gsv * 8);
        let mut out: Vec<_> = rigs
            .iter()
            .filter(|&(&(u, v), _)| u >= u0 && u < u0 + 8 && v >= v0 && v < v0 + 8)
            .filter_map(|(&(u, v), r)| r.flange().map(|f| f.snapshot_at(u, v, gsu, gsv)))
            .collect();
        out.sort_unstable_by_key(crate::RigSnapshot::local_uv);
        out
    }

    pub(super) fn apply_sector(self, gsu: i32, gsv: i32, snaps: &[crate::RigSnapshot]) {
        let (u0, v0) = (gsu * 8, gsv * 8);
        self.rigs.retain(|&(u, v), _| u < u0 || u >= u0 + 8 || v < v0 || v >= v0 + 8);
        for snap in snaps {
            let (mast, body) = GridBody::flange_from_snapshot(gsu, gsv, snap);
            self.rigs.insert(mast, body);
        }
    }

    pub(super) fn step_slews(self, dt: f32) -> (Vec<(i32, i32)>, bool) {
        let mut dirty = Vec::new();
        let mut active = false;
        for (&mast, rig) in self.rigs.iter_mut() {
            let (changed, still) = rig.with_flange_mut(|mut f| f.step_slew(dt)).unwrap_or((false, false));
            if changed {
                dirty.push(mast);
            }
            active |= still;
        }
        (dirty, active)
    }
}
