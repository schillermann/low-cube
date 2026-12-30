use glam::Vec3;
use crate::MeshTarget;
use crate::block::{BlockMedium, GridCell};
use crate::frame::SurfaceFrame;
use crate::relief::{CraftPose, MoldedStructure, TurfScars, VehicleAssembly};
use super::motion::BodyMooring;
use super::GridBody;

const BLOCK_STEP: f32 = GridCell::SPAN;

/// Decorator projecting planetary `SurfaceFrame` support queries into a settled `GridBody`'s `CraftPose` space (`4` fields).
struct PosedDeck<'a, S: MoldedStructure> {
    inner: &'a S,
    pose: CraftPose,
    frame: SurfaceFrame,
    lift: f32,
}

impl<'a, S: MoldedStructure> PosedDeck<'a, S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(inner: &'a S, pose: CraftPose, frame: SurfaceFrame, lift: f32) -> Self {
        Self { inner, pose, frame, lift }
    }

    fn constrain_world_support(&self, planar: (f32, f32), h: f32, span: (f32, f32)) -> f32 {
        let (foot_elev, body_span) = span;
        let world_base = self.frame.elevation_of(self.pose.origin()) + self.lift;
        let probe = self.frame.point_at(planar.0, planar.1, foot_elev.max(h));
        let local = self.pose.local_point_of(probe);
        let (lu, lv) = (local.x + 0.25, local.z + 0.25);
        let local_cell = GridCell::at_planar(lu, lv);
        let (cu, cv) = local_cell.feed_coordinates(|gu, gv| (gu, gv));
        if !self.inner.present_at(cu, cv) {
            return h;
        }
        let local_h = h - world_base;
        let local_foot = foot_elev - world_base;
        let supported = self.inner.constrain_support(local_cell, (lu, lv), local_h, (local_foot, body_span));
        h.max(world_base + supported)
    }
}

/// World-surface cell projected into a surface-settled `GridBody`'s local hull frame (`2` fields).
#[derive(Clone, Copy)]
struct SettledCell {
    uv: (i32, i32),
    layer: f32,
}

impl SettledCell {
    fn of_world(body: &GridBody, world_pt: Vec3) -> Option<Self> {
        let BodyMooring::SurfaceSettled(_) = body.mooring() else { return None };
        let local = body.pose().local_point_of(world_pt);
        let uv = GridCell::at_planar(local.x + 0.25, local.z + 0.25).feed_coordinates(|gu, gv| (gu, gv));
        let lift = body.blueprint().wheel_ground_lift();
        let layer = ((local.y - lift) / BLOCK_STEP).floor() * BLOCK_STEP;
        Some(Self { uv, layer })
    }

    fn of(body: &GridBody, u: i32, v: i32, layer_elev: f32) -> Option<Self> {
        let BodyMooring::SurfaceSettled(ff) = body.mooring() else { return None };
        let (uc, vc) = GridCell::new(u, v).center();
        let world_pt = ff.point_at(uc, vc, layer_elev + BLOCK_STEP * 0.5);
        let local = body.pose().local_point_of(world_pt);
        let uv = GridCell::at_planar(local.x + 0.25, local.z + 0.25).feed_coordinates(|gu, gv| (gu, gv));
        let lift = body.blueprint().wheel_ground_lift();
        let layer = ((local.y - lift) / BLOCK_STEP).floor() * BLOCK_STEP;
        Some(Self { uv, layer })
    }

    fn surface_coat_in(self, body: &GridBody) -> Option<crate::SurfaceCoat> {
        body.surface_coat_at(self.uv.0, self.uv.1, self.layer)
            .or_else(|| body.surface_coat_at(self.uv.0, self.uv.1, self.layer + BLOCK_STEP))
    }

    fn hull_integrity_in(self, body: &GridBody) -> Option<crate::HullIntegrity> {
        body.hull_integrity_at(self.uv.0, self.uv.1, self.layer)
            .or_else(|| body.hull_integrity_at(self.uv.0, self.uv.1, self.layer + BLOCK_STEP))
    }

    fn revise_in(
        self,
        body: &mut GridBody,
        edit: impl FnOnce(crate::RawAtom) -> Option<crate::RawAtom>,
    ) -> Option<(i32, i32, crate::RawAtom)> {
        let target_layer = if body.hull_integrity_at(self.uv.0, self.uv.1, self.layer).is_some() {
            self.layer
        } else if body.hull_integrity_at(self.uv.0, self.uv.1, self.layer + BLOCK_STEP).is_some() {
            self.layer + BLOCK_STEP
        } else {
            self.layer - BLOCK_STEP
        };
        body.revise_atom_at(self.uv.0, self.uv.1, target_layer, edit)
    }

    fn coat_in(self, body: &mut GridBody, coat: crate::SurfaceCoat) -> Option<(i32, i32)> {
        let target_layer = if body.surface_coat_at(self.uv.0, self.uv.1, self.layer).is_some() {
            self.layer
        } else if body.surface_coat_at(self.uv.0, self.uv.1, self.layer + BLOCK_STEP).is_some() {
            self.layer + BLOCK_STEP
        } else {
            self.layer - BLOCK_STEP
        };
        body.coat_at(self.uv.0, self.uv.1, target_layer, coat)
    }
}

/// `MoldedStructure` view over surface-settled `GridBody`s inside a `GridFleet` (`1` field).
#[derive(Clone, Copy)]
pub struct SurfaceFleetView<'a> {
    bodies: &'a [GridBody],
}

impl<'a> SurfaceFleetView<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bodies: &'a [GridBody]) -> Self {
        Self { bodies }
    }

    fn local_cell_at(body: &GridBody, world_pt: Vec3) -> (i32, i32) {
        let local = body.pose().local_point_of(world_pt);
        GridCell::at_planar(local.x + 0.25, local.z + 0.25).feed_coordinates(|gu, gv| (gu, gv))
    }

    pub(super) fn body_occupies_layer(body: &GridBody, u: i32, v: i32, layer_elev: f32) -> bool {
        let BodyMooring::SurfaceSettled(ff) = body.mooring() else { return false };
        let (uc, vc) = GridCell::new(u, v).center();
        let pt = ff.point_at(uc, vc, layer_elev);
        let (cu, cv) = Self::local_cell_at(body, pt);
        body.structure().present_at(cu, cv) && body.posed_hull().medium_at_world(pt).is_some()
    }

    pub(super) fn blocks_placement_at(&self, u: i32, v: i32, floor_elev: f32) -> bool {
        let (uc, vc) = GridCell::new(u, v).center();
        self.bodies.iter().any(|b| {
            let BodyMooring::SurfaceSettled(ff) = b.mooring() else { return false };
            let pt = ff.point_at(uc, vc, floor_elev);
            let (cu, cv) = Self::local_cell_at(b, pt);
            let near = (-1..=1).any(|dv| (-1..=1).any(|du| b.structure().present_at(cu + du, cv + dv)));
            near && b.posed_hull().touches_world_floor(pt)
        })
    }
}

impl MoldedStructure for SurfaceFleetView<'_> {
    fn vacant(&self) -> bool {
        self.bodies.is_empty()
    }

    fn present_at(&self, u: i32, v: i32) -> bool {
        let (uc, vc) = GridCell::new(u, v).center();
        self.bodies.iter().any(|b| {
            let BodyMooring::SurfaceSettled(ff) = b.mooring() else { return false };
            let (cu, cv) = Self::local_cell_at(b, ff.point_at(uc, vc, 0.0));
            b.structure().present_at(cu, cv)
        })
    }

    fn covers_ground_at(&self, u: i32, v: i32, ground_top: f32) -> bool {
        let (uc, vc) = GridCell::new(u, v).center();
        self.bodies.iter().any(|b| {
            let BodyMooring::SurfaceSettled(ff) = b.mooring() else { return false };
            let (cu, cv) = Self::local_cell_at(b, ff.point_at(uc, vc, ground_top));
            b.covers_ground_at(cu, cv, ground_top)
                || b.structure().layer_occupied_at(cu, cv, ground_top + 0.25)
                || b.structure().layer_occupied_at(cu, cv, ground_top + 0.75)
        })
    }

    fn top_steps_at(&self, u: i32, v: i32, floor_steps: i32) -> i32 {
        let (uc, vc) = GridCell::new(u, v).center();
        self.bodies.iter().fold(floor_steps, |acc, b| {
            let BodyMooring::SurfaceSettled(ff) = b.mooring() else { return acc };
            let (cu, cv) = Self::local_cell_at(b, ff.point_at(uc, vc, 0.0));
            if !b.structure().present_at(cu, cv) {
                return acc;
            }
            match b.blueprint().constrain_at(b.pose(), ff.point_at(uc, vc, 64.0), 0.0) {
                Some(sup) => acc.max((ff.elevation_of(sup) / BLOCK_STEP).ceil() as i32),
                None => acc,
            }
        })
    }

    fn constrain_support(&self, _cell: GridCell, planar: (f32, f32), h: f32, span: (f32, f32)) -> f32 {
        self.bodies.iter().fold(h, |acc, b| {
            let BodyMooring::SurfaceSettled(ff) = b.mooring() else { return acc };
            PosedDeck::new(b.structure(), b.pose(), ff, b.blueprint().wheel_ground_lift())
                .constrain_world_support(planar, acc, span)
        })
    }

    fn layer_occupied_at(&self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.bodies.iter().any(|b| Self::body_occupies_layer(b, u, v, layer_elev))
    }

    fn locked_at(&self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.layer_occupied_at(u, v, layer_elev)
    }

    fn medium_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        self.bodies.iter().find_map(|b| {
            let (_, pt) = b.surface_cell_center(u, v, layer_elev)?;
            let (cu, cv) = Self::local_cell_at(b, pt);
            b.structure().present_at(cu, cv).then(|| b.posed_hull().medium_at_world(pt)).flatten()
        })
    }

    fn surface_coat_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::SurfaceCoat> {
        self.bodies.iter().find_map(|b| SettledCell::of(b, u, v, layer_elev)?.surface_coat_in(b))
    }

    fn hull_integrity_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::HullIntegrity> {
        self.bodies.iter().find_map(|b| SettledCell::of(b, u, v, layer_elev)?.hull_integrity_in(b))
    }

    fn hit_top_at(&self, _cu: i32, _cv: i32, _u: f32, _v: f32, _ray_elev: f32) -> Option<f32> {
        None
    }

    fn perch_at(&self, u: i32, v: i32, layer_elev: f32, _eu: f32, _ev: f32, _frame: &SurfaceFrame) -> Option<VehicleAssembly> {
        self.bodies.iter().find_map(|b| {
            let (_, hit) = b.surface_cell_center(u, v, layer_elev)?;
            b.posed_hull().perch_at(hit)
        })
    }

    fn tripod_hub(&self, _frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        self.bodies.iter().find_map(|b| b.posed_hull().tripod_hub())
    }

    fn emit_at(&self, _cell: GridCell, _frame: &SurfaceFrame, _colors: (Vec3, Vec3), _scars: &TurfScars, _target: &mut dyn MeshTarget) -> bool {
        false
    }
}

/// Focused collaborator applying surface coat and wireless signals across a `GridFleet` (`1` field).
pub struct FleetSurfaceOps<'a> {
    fleet: &'a mut super::GridFleet,
}

impl<'a> FleetSurfaceOps<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(fleet: &'a mut super::GridFleet) -> Self {
        Self { fleet }
    }

    pub fn revise_atom_at(
        self,
        world_pos: Vec3,
        edit: impl Fn(crate::RawAtom) -> Option<crate::RawAtom>,
    ) -> Option<(i32, i32, crate::RawAtom)> {
        self.fleet
            .mutate_first_body(|body| SettledCell::of_world(body, world_pos)?.revise_in(body, &edit))
    }

    pub fn coat_at(self, world_pos: Vec3, coat: crate::SurfaceCoat) -> Option<(i32, i32)> {
        self.fleet
            .mutate_first_body(|body| SettledCell::of_world(body, world_pos)?.coat_in(body, coat))
    }

    pub fn apply_signal_at(
        self,
        world_pos: Vec3,
        u: i32,
        v: i32,
        layer_elev: f32,
        command: crate::SignalCommand,
    ) -> Option<bool> {
        self.fleet.mutate_first_body(|body| {
            if let Some(local) = SettledCell::of_world(body, world_pos) {
                body.apply_signal_at(local.uv.0, local.uv.1, local.layer, command)
                    .or_else(|| body.apply_signal_at(local.uv.0, local.uv.1, local.layer + BLOCK_STEP, command))
                    .or_else(|| body.apply_signal_at(local.uv.0, local.uv.1, local.layer - BLOCK_STEP, command))
            } else {
                body.apply_signal_at(u, v, layer_elev, command)
            }
        })
    }
}
