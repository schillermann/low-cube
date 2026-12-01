use std::collections::BTreeSet;
use glam::Vec3;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use super::super::part::VehiclePart;
use super::{CockpitAxes, ImpulseStage, PilotOrder, RigidImpulse};

const SCALABLE_THRUST_PER_CELL: f32 = 24.0;

/// Deterministic connected-component scan grouping `PropulsionBell` cells into `(lo, hi)` `B × T × H` spans (`1` field).
struct BellClusterScan<'a> {
    parts: &'a [VehiclePart],
}

impl<'a> BellClusterScan<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(parts: &'a [VehiclePart]) -> Self {
        Self { parts }
    }

    fn visit_bounds(&self, mut sink: impl FnMut((i32, i32, i32), (i32, i32, i32))) {
        let mut remaining: BTreeSet<(i32, i32, i32)> = self
            .parts
            .iter()
            .filter_map(VehiclePart::bell_cell)
            .collect();
        while let Some(seed) = remaining.pop_first() {
            let mut stack = vec![seed];
            let (mut lo, mut hi) = (seed, seed);
            while let Some((u, v, w)) = stack.pop() {
                lo = (lo.0.min(u), lo.1.min(v), lo.2.min(w));
                hi = (hi.0.max(u), hi.1.max(v), hi.2.max(w));
                for (du, dv, dw) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                    let nb = (u + du, v + dv, w + dw);
                    if remaining.remove(&nb) {
                        stack.push(nb);
                    }
                }
            }
            sink(lo, hi);
        }
    }
}

/// `ImpulseStage` decorator clustering contiguous `B × T × H` `PropulsionBell` cells and firing cross-section thrust (`4` fields).
pub struct ScalableBellStage<'a, S> {
    origin: S,
    hull: (&'a [VehiclePart], &'a SurfaceFrame),
    trim: (f32, Vec3),
    command: (PilotOrder, CockpitAxes),
}

impl<'a, S> ScalableBellStage<'a, S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        origin: S,
        hull: (&'a [VehiclePart], &'a SurfaceFrame),
        trim: (f32, Vec3),
        command: (PilotOrder, CockpitAxes),
    ) -> Self {
        Self { origin, hull, trim, command }
    }
}

impl<S: ImpulseStage> ImpulseStage for ScalableBellStage<'_, S> {
    fn resolve(&self) -> RigidImpulse {
        let mut imp = self.origin.resolve();
        let (parts, frame) = self.hull;
        let (lift, com) = self.trim;
        let (order, axes) = self.command;
        let thrust_dir = frame.normal().normalize_or_zero();
        let throttle = order.bell_throttle(thrust_dir, axes);
        if throttle <= 0.01 {
            return imp;
        }
        let step = GridCell::SPAN;
        BellClusterScan::new(parts).visit_bounds(|lo, hi| {
            let b = (hi.0 - lo.0 + 1).max(1) as f32;
            let t = (hi.1 - lo.1 + 1).max(1) as f32;
            let h = (hi.2 - lo.2 + 1).max(1) as f32;
            let uc = (lo.0 as f32 + 0.5 * b) * step;
            let vc = (lo.1 as f32 + 0.5 * t) * step;
            let wc = (lo.2 as f32 + 0.5 * h) * step + lift;
            let center = frame.point_at(uc, vc, wc);
            let peak_thrust = b * t * SCALABLE_THRUST_PER_CELL;
            imp = imp.with_scaled_bell_burn(center - com, thrust_dir, peak_thrust, throttle);
        });
        imp
    }
}
