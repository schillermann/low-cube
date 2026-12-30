use glam::Vec3;
use crate::block::{BlockMedium, BlockMold, GridCell, MiningEdge};
use crate::frame::SurfaceFrame;
use super::super::craft_entity::CraftBlueprint;
use super::super::elevation::ReliefElevation;
use super::super::planned_mount::{MountBearing, MountDomain, MountSite, PlannedMount};
use super::super::sight_ray::SurfaceSightRay;
use super::super::vehicle_assembly::VehicleAssembly;

pub(super) struct ReliefDomain {
    pub(super) frame: SurfaceFrame,
    pub(super) relief: Box<dyn ReliefElevation>,
    pub(super) awake: bool,
}

impl ReliefDomain {
    pub(super) fn new(frame: SurfaceFrame, relief: Box<dyn ReliefElevation>) -> Self {
        Self { frame, relief, awake: false }
    }

    pub(super) fn wake(&mut self) {
        self.awake = true;
    }

    pub(super) fn step_grass(&mut self, dt: f32) -> Vec<(i32, i32)> {
        let (cells, active) = self.relief.step_grass_activity(dt);
        self.awake = active;
        cells
    }

    pub(super) fn harvest(&mut self, half: i32, eye: Vec3, direction: Vec3) -> Option<(i32, i32, BlockMedium)> {
        let half_size = self.frame.step_elevation(half);
        let (cu, cv, layer) = SurfaceSightRay::new(eye, direction)
            .target_layer(&self.frame, self.relief.as_ref(), half, half_size)?;
        let harvested = self.relief.harvest_layer(cu, cv, layer)?;
        self.awake = true;
        Some((cu, cv, harvested))
    }

    pub(super) fn loosen(&mut self, half: i32, eye: Vec3, direction: Vec3, stage: u8) -> Option<(i32, i32, BlockMedium)> {
        let half_size = self.frame.step_elevation(half);
        let (cu, cv, layer) = SurfaceSightRay::new(eye, direction)
            .target_layer(&self.frame, self.relief.as_ref(), half, half_size)?;
        let loosened = self.relief.mark_dig_layer(cu, cv, layer, stage)?;
        self.awake = true;
        Some((cu, cv, loosened))
    }

    fn aimed_cell(&self, half: i32, eye: Vec3, direction: Vec3) -> Option<(Vec3, i32, i32, f32)> {
        let half_size = self.frame.step_elevation(half);
        let ray = SurfaceSightRay::new(eye, direction);
        ray.target_layer(&self.frame, self.relief.as_ref(), half, half_size)
            .map(|(cu, cv, layer)| {
                let (ux, vx) = GridCell::new(cu, cv).center();
                (self.frame.point_at(ux, vx, layer + GridCell::SPAN * 0.5), cu, cv, layer)
            })
            .or_else(|| {
                let face = self.relief.strike_sight(&self.frame, half, ray, 6.0)?;
                let pt = face.transfer(|c, n, _, _| c - n * 0.05);
                let (cu, cv) = self.frame.cell_at(pt).feed_coordinates(|u, v| (u, v));
                let layer = (self.frame.elevation_of(pt) / GridCell::SPAN).floor() * GridCell::SPAN;
                Some((pt, cu, cv, layer))
            })
    }

    pub(super) fn coat_surface(&mut self, half: i32, eye: Vec3, direction: Vec3, coat: crate::SurfaceCoat) -> Option<super::super::AlteredDomain> {
        let (pt, cu, cv, layer) = self.aimed_cell(half, eye, direction)?;
        let domain = self.relief.coat_layer(pt, cu, cv, layer, coat)?;
        self.awake = true;
        Some(domain)
    }

    pub(super) fn weld_frame(&mut self, half: i32, eye: Vec3, direction: Vec3) -> Option<(BlockMedium, super::super::AlteredDomain)> {
        let (pt, cu, cv, layer) = self.aimed_cell(half, eye, direction)?;
        let out = self.relief.weld_layer(pt, cu, cv, layer)?;
        self.awake = true;
        Some(out)
    }

    pub(super) fn damage_hull(&mut self, half: i32, eye: Vec3, direction: Vec3) -> Option<(crate::HullIntegrity, super::super::AlteredDomain)> {
        let (pt, cu, cv, layer) = self.aimed_cell(half, eye, direction)?;
        let out = self.relief.damage_layer(pt, cu, cv, layer)?;
        self.awake = true;
        Some(out)
    }

    pub(super) fn apply_signal_at(&mut self, world_pos: Vec3, command: crate::SignalCommand) -> Option<(bool, super::super::AlteredDomain)> {
        let cell = self.frame.cell_at(world_pos);
        let (cu, cv) = cell.feed_coordinates(|u, v| (u, v));
        let elev = self.frame.elevation_of(world_pos);
        let floor = elev - crate::GridCell::SPAN * 0.5;
        let result = self
            .relief
            .apply_signal_layer(world_pos, cu, cv, floor, command)
            .or_else(|| self.relief.apply_signal_layer(world_pos, cu, cv, elev, command))?;
        self.awake = true;
        Some(result)
    }

    pub(super) fn adjust_rig(&mut self, half: i32, eye: Vec3, direction: Vec3, delta: i32, rot: bool) -> Option<(i32, i32)> {
        if !rot && delta != 0 {
            if let Some(mast) = self.relief.adjust_rig_joystick(&self.frame, eye, direction, delta) {
                self.awake = true;
                return Some(mast);
            }
            let query = crate::CraneDockQueryOrder::AimedControl(eye, direction);
            if matches!(self.relief.crane_dock_query(&self.frame, query), crate::CraneDockQueryReply::Control(..)) {
                return None;
            }
        }
        let half_size = self.frame.step_elevation(half);
        let (cu, cv, _) = SurfaceSightRay::new(eye, direction)
            .target_layer(&self.frame, self.relief.as_ref(), half, half_size)?;
        let (changed, cell) = self.relief.adjust_rig_at(cu, cv, delta, rot);
        changed.then_some(cell)
    }

    pub(super) fn lower_rig(&mut self, half: i32, eye: Vec3, direction: Vec3) -> Option<(i32, i32)> {
        let half_size = self.frame.step_elevation(half);
        let (cu, cv, _) = SurfaceSightRay::new(eye, direction)
            .target_layer(&self.frame, self.relief.as_ref(), half, half_size)?;
        self.relief.lower_rig_at(cu, cv).then_some((cu, cv))
    }

    fn module_obstructed(&self, cell: GridCell, floor_elev: f32, spec: crate::ModuleSpec) -> bool {
        let (u0, v0) = cell.feed_coordinates(|u, v| (u, v));
        let mut blocked = false;
        spec.span().visit_offsets(|offset| {
            if blocked {
                return;
            }
            let (du, dv, dw) = offset.deltas();
            let (cu, cv) = (u0 + i32::from(du), v0 + i32::from(dv));
            let probe_elev = floor_elev + (f32::from(dw) + 0.5) * GridCell::SPAN;
            let (uc, vc) = GridCell::new(cu, cv).center();
            if self.relief.layer_occupied_at(cu, cv, probe_elev)
                || self.relief.hit_top_at(uc, vc, probe_elev).is_some()
            {
                blocked = true;
            }
        });
        blocked
    }

    pub(super) fn plan_molded(&self, half: i32, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> Option<PlannedMount> {
        let half_size = self.frame.step_elevation(half);
        let (cu, cv, base, effective) = SurfaceSightRay::new(eye, direction)
            .oriented_placement_for_mold(&self.frame, self.relief.as_ref(), half, half_size, avatar_pos, mold)?;
        let (cell, floor_elev, resolved_domain) = self.relief.resolve_planned_site(cu, cv, base, effective.medium())?;
        let domain = match effective.module_spec() {
            Some(spec) if self.module_obstructed(cell, floor_elev, spec) => MountDomain::Obstructed,
            _ => resolved_domain,
        };
        Some(PlannedMount::new(
            MountSite::new(self.frame, cell, floor_elev),
            effective,
            MountBearing::new(eye, direction, avatar_pos),
            domain,
        ))
    }

    pub(super) fn place_molded(&mut self, half: i32, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> Option<(i32, i32)> {
        let half_size = self.frame.step_elevation(half);
        let (cu, cv, base, effective) = SurfaceSightRay::new(eye, direction)
            .oriented_placement_for_mold(&self.frame, self.relief.as_ref(), half, half_size, avatar_pos, mold)?;
        let (cell, floor_elev, _) = self.relief.resolve_planned_site(cu, cv, base, effective.medium())?;
        let ok = if let Some(spec) = effective.module_spec() {
            if self.module_obstructed(cell, floor_elev, spec) {
                return None;
            }
            self.relief.stack_module_cell(cu, cv, base, spec)
        } else {
            let atom = effective.atom_for(direction, &self.frame);
            self.relief.stack_molded_cell(cu, cv, base, atom)
        };
        if ok {
            self.awake = true;
        }
        ok.then_some((cu, cv))
    }

    pub(super) fn place_scaled_module(
        &mut self,
        half: i32,
        eye: Vec3,
        direction: Vec3,
        avatar_pos: Vec3,
        spec: crate::ModuleSpec,
    ) -> Option<(i32, i32)> {
        let half_size = self.frame.step_elevation(half);
        let mold = BlockMold::with_medium(crate::MoldArchetype::FullCube, spec.turn(), spec.medium());
        let (cu, cv, base, _) = SurfaceSightRay::new(eye, direction)
            .oriented_placement_for_mold(&self.frame, self.relief.as_ref(), half, half_size, avatar_pos, mold)?;
        self.relief.resolve_planned_site(cu, cv, base, spec.medium())?;
        let ok = self.relief.stack_module_cell(cu, cv, base, spec);
        if ok {
            self.awake = true;
        }
        ok.then_some((cu, cv))
    }

    pub(super) fn capture_blueprint(&self, half: i32, eye: Vec3, direction: Vec3) -> Option<CraftBlueprint> {
        let ray = SurfaceSightRay::new(eye, direction);
        let (_, cu, cv, layer) = self.aimed_cell(half, eye, direction).unwrap_or((eye, 0, 0, -1000.0));
        self.relief.capture_blueprint_at(&self.frame, cu, cv, layer, ray)
    }

    pub(super) fn aimed_empty_rig(&self, half: i32, eye: Vec3, direction: Vec3, avatar_pos: Vec3) -> bool {
        let half_size = self.frame.step_elevation(half);
        let ray = SurfaceSightRay::new(eye, direction);
        let bp_mold = BlockMold::cube().in_medium(BlockMedium::VehicleBlueprint);
        if let Some((cu, cv, base)) =
            ray.placement_for_mold(&self.frame, self.relief.as_ref(), half, half_size, avatar_pos, bp_mold)
        {
            if self.relief.aimed_empty_rig_at(&self.frame, cu, cv, base, ray) {
                return true;
            }
        }
        if let Some((cu, cv, layer)) = ray.target_layer(&self.frame, self.relief.as_ref(), half, half_size) {
            if self.relief.aimed_empty_rig_at(&self.frame, cu, cv, layer, ray) {
                return true;
            }
        }
        self.relief.aimed_empty_rig_at(&self.frame, -4096, -4096, 0.0, ray)
    }

    pub(super) fn build_blueprint(&mut self, half: i32, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> Option<(i32, i32)> {
        let half_size = self.frame.step_elevation(half);
        let ray = SurfaceSightRay::new(eye, direction);
        let (cu, cv, base) = ray
            .target_layer(&self.frame, self.relief.as_ref(), half, half_size)
            .unwrap_or((-4096, -4096, 0.0));
        self.relief.build_rig_blueprint_at(&self.frame, cu, cv, base, ray, blueprint)
    }

    pub(super) fn board_vehicle(
        &mut self,
        half: i32,
        eye: Vec3,
        direction: Vec3,
        engage_engine: bool,
    ) -> Option<(VehicleAssembly, [(i32, i32); 3], bool)> {
        let ray = SurfaceSightRay::new(eye, direction);
        let (_, cu, cv, layer) = self.aimed_cell(half, eye, direction).unwrap_or_else(|| {
            let (eu, ev) = self.frame.decompose(eye);
            GridCell::at_planar(eu, ev).feed_coordinates(|gu, gv| (eye, gu, gv, -1000.0))
        });
        let (assembly, terrain_changed) =
            self.relief.board_vehicle_on_face(&self.frame, cu, cv, layer, ray, engage_engine);
        let assembly = assembly?;
        let (eu, ev) = self.frame.cell_at(eye).feed_coordinates(|gu, gv| (gu, gv));
        let (su, sv) = self.frame.cell_at(assembly.origin()).feed_coordinates(|gu, gv| (gu, gv));
        Some((assembly, [(eu, ev), (cu, cv), (su, sv)], terrain_changed))
    }

    pub(super) fn surface_yields_to(&self, half: i32, eye: Vec3, direction: Vec3, edge: MiningEdge) -> Option<bool> {
        let (_, cu, cv, layer) = self.aimed_cell(half, eye, direction)?;
        Some(self.relief.layer_yields_to(cu, cv, layer, edge))
    }

    pub(super) fn aimed_surface_medium(&self, half: i32, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.aimed_surface_face(half, eye, direction).map(crate::AimedFace::medium)
    }

    pub(super) fn aimed_surface_face(&self, half: i32, eye: Vec3, direction: Vec3) -> Option<crate::AimedFace> {
        self.relief.strike_sight(&self.frame, half, SurfaceSightRay::new(eye, direction), 6.0)
    }

    pub(super) fn aimed_surface_coat(&self, half: i32, eye: Vec3, direction: Vec3) -> Option<crate::SurfaceCoat> {
        let (_, cu, cv, layer) = self.aimed_cell(half, eye, direction)?;
        Some(self.relief.layer_coat_at(cu, cv, layer))
    }

    pub(super) fn aimed_surface_integrity(&self, half: i32, eye: Vec3, direction: Vec3) -> Option<crate::HullIntegrity> {
        let (_, cu, cv, layer) = self.aimed_cell(half, eye, direction)?;
        self.relief.layer_integrity_at(cu, cv, layer)
    }
}

impl super::FacetedReliefFace {
    pub(super) fn enact_crane_dock(&mut self, order: crate::CraneDockOrder<'_>) -> crate::CraneDockResult {
        let half = self.cache.half_blocks();
        let res = self.domain.relief.crane_dock_enact(&self.domain.frame, order);
        let mast = match &res {
            crate::CraneDockResult::Toggled(_, m) => *m,
            crate::CraneDockResult::Undocked(_, m)
            | crate::CraneDockResult::Docked(_, m, _)
            | crate::CraneDockResult::DockedCell(m)
            | crate::CraneDockResult::LayerWelded { mast: m, .. }
            | crate::CraneDockResult::HullCoated { mast: m, .. } => Some(*m),
            crate::CraneDockResult::Unchanged => None,
        };
        if let Some((mu, mv)) = mast {
            self.domain.wake();
            self.refresh_neighborhood(mu, mv, half, 8);
        }
        res
    }
}
