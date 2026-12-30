use glam::Vec3;
use crate::MeshTarget;
use crate::block::{BlockMedium, GridCell, MiningEdge};
use crate::brick_arena::{ModuleSpec, RawAtom};
use crate::frame::SurfaceFrame;
use super::column_clearance::ColumnClearance;
use super::craft_entity::{CraftBlueprint, VesselSink};
use super::elevation::ReliefElevation;
use super::mineral_vein::{ExposedStratum, SubterraneanVeins};
use super::natural_strata::NaturalStrata;
use super::overhang_molds::OverhangMolds;
use super::planned_mount::MountDomain;
use super::shaft_excavation::ShaftExcavation;
use super::sight_ray::SurfaceSightRay;
use super::vehicle_assembly::VehicleAssembly;

/// Decorator composing natural strata, excavated shafts, and overhanging molds atop planetary relief.
pub struct TerracedRelief {
    pub(super) strata: NaturalStrata,
    pub(super) shafts: ShaftExcavation,
    pub(super) molds: OverhangMolds,
}

impl TerracedRelief {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(strata: NaturalStrata, shafts: ShaftExcavation, molds: OverhangMolds) -> Self {
        Self { strata, shafts, molds }
    }

    /// Secondary constructor sizing natural strata for a face with `half_blocks` radius.
    pub fn in_span(origin: Box<dyn ReliefElevation>, half_blocks: i32) -> Self {
        Self::new(
            NaturalStrata::in_span(origin, half_blocks),
            ShaftExcavation::untouched(),
            OverhangMolds::untouched(),
        )
    }

    /// Secondary constructor equipping explicit subterranean vein authority.
    pub fn with_veins(origin: Box<dyn ReliefElevation>, half_blocks: i32, veins: Box<dyn SubterraneanVeins>) -> Self {
        Self::new(
            NaturalStrata::in_span(origin, half_blocks),
            ShaftExcavation::with_veins(veins),
            OverhangMolds::untouched(),
        )
    }

    const fn clearance(&self) -> ColumnClearance<'_> {
        ColumnClearance::new(&self.strata, &self.shafts, &self.molds)
    }
}

impl ReliefElevation for TerracedRelief {
    fn natural_elevation_at(&self, u: i32, v: i32) -> i32 {
        self.strata.elevation_at(u, v)
    }

    fn elevation_at(&self, u: i32, v: i32) -> i32 {
        self.shafts.elevation_at(&self.strata, u, v)
    }

    fn surface_height_at(&self, u: f32, v: f32) -> f32 {
        self.support_height_at(u, v, 0.0, 0.0)
    }

    fn support_height_at(&self, u: f32, v: f32, foot_elev: f32, body_span: f32) -> f32 {
        self.clearance().support_height_at(u, v, foot_elev, body_span)
    }

    fn layer_occupied_at(&self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.molds.layer_occupied_at(u, v, layer_elev)
    }

    fn boom_slot_at(&self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.molds.boom_slot_at(u, v, layer_elev)
    }

    fn effective_placement_cell(&self, u: i32, v: i32, base: f32) -> Option<(i32, i32, f32)> {
        let ground_top = (self.elevation_at(u, v) as f32) * 0.5;
        let sub = base < (self.crust_floor_at(u, v) as f32) * 0.5 + 0.1;
        self.molds.effective_placement_cell(u, v, ground_top, sub, base)
    }

    fn resolve_planned_site(&self, u: i32, v: i32, base: f32, medium: BlockMedium) -> Option<(GridCell, f32, MountDomain)> {
        let ground_top = (self.elevation_at(u, v) as f32) * 0.5;
        let sub = base < (self.crust_floor_at(u, v) as f32) * 0.5 + 0.1;
        self.molds.resolve_planned_site(u, v, ground_top, sub, base, medium)
    }

    fn present_vessels(&self, frame: &SurfaceFrame, sink: &mut dyn VesselSink) { self.molds.present_vessels(frame, sink); }
    fn hit_top_at(&self, u: f32, v: f32, ray_elev: f32) -> Option<f32> {
        self.clearance().hit_top_at(u, v, ray_elev)
    }
    fn scan_column_opacity(&self, u: f32, v: f32, elev0: f32, d_elev: f32, probes: usize, out: &mut [bool]) -> bool {
        self.clearance().scan_column_opacity(u, v, elev0, d_elev, probes, out)
    }
    fn reworked_at(&self, u: i32, v: i32) -> bool { self.shafts.reworked_at(u, v) }
    fn crust_floor_at(&self, u: i32, v: i32) -> i32 { self.shafts.crust_floor_at(&self.strata, u, v) }
    fn lethal_at(&self, u: f32, v: f32, elev: f32) -> bool { self.clearance().lethal_at(u, v, elev) }

    fn confine(&self, u: f32, v: f32, elev: f32) -> (f32, f32, f32) { self.clearance().confine(u, v, elev) }
    fn bare_dirt_at(&self, u: i32, v: i32) -> bool { self.molds.bare_dirt_at(u, v) }
    fn ground_bare_at(&self, u: i32, v: i32) -> bool {
        self.molds.ground_bare_at(u, v, (self.elevation_at(u, v) as f32) * 0.5)
    }
    fn suppresses_meadow_blades_at(&self, u: i32, v: i32) -> bool {
        self.molds.fleet_covers_ground_at(u, v, (self.elevation_at(u, v) as f32) * 0.5)
    }
    fn emit_molded_top(&self, cell: GridCell, frame: &SurfaceFrame, top_col: Vec3, wall_col: Vec3, target: &mut dyn MeshTarget) -> bool {
        self.molds.emit_molded_top(cell, frame, (top_col, wall_col), target)
    }

    fn step_grass(&mut self, dt: f32) -> Vec<(i32, i32)> {
        self.molds.step_grass(&self.strata, &self.shafts, dt).0
    }

    fn step_grass_activity(&mut self, dt: f32) -> (Vec<(i32, i32)>, bool) {
        self.molds.step_grass(&self.strata, &self.shafts, dt)
    }

    fn layer_dig_stage_at(&self, u: i32, v: i32, layer_elev: f32) -> u8 {
        self.molds.layer_dig_stage_at(u, v, layer_elev)
    }

    fn mark_dig_layer(&mut self, u: i32, v: i32, layer_elev: f32, stage: u8) -> Option<BlockMedium> {
        if stage > 0
            && (!self.shafts.diggable_at(&self.strata, u, v, layer_elev) && !self.molds.present_at(u, v)
                || self.molds.car_locked_at(u, v, layer_elev))
        {
            return None;
        }
        let medium = self.molds.layer_medium_at(&self.strata, &self.shafts, u, v, layer_elev);
        if medium.instant_pickup() {
            return (stage > 0).then_some(medium);
        }
        self.molds.record_stage(u, v, layer_elev, stage).then_some(medium)
    }

    fn layer_yields_to(&self, u: i32, v: i32, layer_elev: f32, edge: MiningEdge) -> bool {
        if (!self.shafts.diggable_at(&self.strata, u, v, layer_elev) && !self.molds.present_at(u, v))
            || self.molds.car_locked_at(u, v, layer_elev)
        {
            return false;
        }
        self.molds
            .layer_medium_at(&self.strata, &self.shafts, u, v, layer_elev)
            .yields_to(edge)
    }

    fn layer_medium_at(&self, u: i32, v: i32, layer_elev: f32) -> BlockMedium { self.molds.layer_medium_at(&self.strata, &self.shafts, u, v, layer_elev) }
    fn strike_sight(&self, frame: &SurfaceFrame, half: i32, ray: SurfaceSightRay, reach: f32) -> Option<crate::AimedFace> { self.molds.strike_sight(frame, self, half, ray, reach) }
    fn solid_at_world(&self, frame: &SurfaceFrame, point: Vec3) -> bool { self.molds.solid_at_world(frame, self, point) }

    fn harvest_layer(&mut self, u: i32, v: i32, layer_elev: f32) -> Option<BlockMedium> {
        if self.molds.car_locked_at(u, v, layer_elev) {
            return None;
        }
        self.molds
            .remove_layer(&self.strata, &self.shafts, u, v, layer_elev)
            .or_else(|| self.shafts.excavate_layer(&self.strata, &mut self.molds, u, v, layer_elev))
    }

    fn stack_molded_cell(&mut self, u: i32, v: i32, base: f32, atom: RawAtom) -> bool {
        let ground_top = (self.elevation_at(u, v) as f32) * 0.5;
        if atom.medium() == BlockMedium::CantileverRig && !super::cantilever_rig::CraneFootprint::new(self).clear_at(u, v, ground_top) {
            return false;
        }
        let sub = base < (self.crust_floor_at(u, v) as f32) * 0.5 + 0.1;
        self.molds.stack_molded(u, v, ground_top, sub, base, atom)
    }

    fn stack_module_cell(&mut self, u: i32, v: i32, base: f32, spec: ModuleSpec) -> bool {
        let ground_top = (self.elevation_at(u, v) as f32) * 0.5;
        let sub = base < (self.crust_floor_at(u, v) as f32) * 0.5 + 0.1;
        self.molds.stack_module(u, v, ground_top, sub, base, spec)
    }

    fn coat_layer(&mut self, world_pos: Vec3, u: i32, v: i32, layer_elev: f32, coat: crate::SurfaceCoat) -> Option<super::AlteredDomain> {
        let ground_top = (self.elevation_at(u, v) as f32) * 0.5;
        let sub = layer_elev < (self.crust_floor_at(u, v) as f32) * 0.5 + 0.1;
        self.molds.coat_surface_or_stratum(&self.strata, &mut self.shafts, world_pos, u, v, layer_elev, ground_top, sub, coat)
    }
    fn weld_layer(&mut self, world_pos: Vec3, u: i32, v: i32, layer_elev: f32) -> Option<(BlockMedium, super::AlteredDomain)> { self.molds.weld_layer(world_pos, u, v, layer_elev) }
    fn damage_layer(&mut self, world_pos: Vec3, u: i32, v: i32, layer_elev: f32) -> Option<(crate::HullIntegrity, super::AlteredDomain)> { self.molds.damage_layer(world_pos, u, v, layer_elev) }
    fn layer_coat_at(&self, u: i32, v: i32, layer_elev: f32) -> crate::SurfaceCoat { self.molds.layer_coat_at(u, v, layer_elev) }
    fn layer_integrity_at(&self, u: i32, v: i32, layer_elev: f32) -> Option<crate::HullIntegrity> { self.molds.layer_integrity_at(u, v, layer_elev) }

    fn adjust_rig_at(&mut self, u: i32, v: i32, delta_steps: i32, rotate_quarter: bool) -> (bool, (i32, i32)) {
        self.molds.adjust_rig(&self.strata, &self.shafts, u, v, delta_steps, rotate_quarter)
    }
    fn adjust_rig_joystick(&mut self, frame: &SurfaceFrame, eye: Vec3, dir: Vec3, delta_steps: i32) -> Option<(i32, i32)> {
        self.molds.adjust_rig_joystick(&self.strata, &self.shafts, frame, eye, dir, delta_steps)
    }
    fn settle_rigs(&mut self) -> Vec<(i32, i32)> { self.molds.settle_rigs() }
    fn placed_camera_tripod(&self, frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> {
        self.molds.placed_camera_tripod(frame)
    }
    fn collect_medium_sites(&self, medium: BlockMedium, frame: &SurfaceFrame, out: &mut Vec<(Vec3, Vec3)>) {
        self.molds.collect_medium_sites(medium, frame, out);
    }
    fn lower_rig_at(&mut self, u: i32, v: i32) -> bool {
        self.molds.lower_rig(&self.strata, &self.shafts, u, v)
    }
    fn board_vehicle_on_face(
        &mut self, frame: &SurfaceFrame, u: i32, v: i32, layer_elev: f32, ray: SurfaceSightRay, engage_engine: bool,
    ) -> (Option<VehicleAssembly>, bool) {
        self.molds.board_vehicle(&self.strata, &self.shafts, frame, u, v, layer_elev, ray, engage_engine)
    }

    fn board_vehicle_at(
        &mut self, frame: &SurfaceFrame, u: i32, v: i32, layer_elev: f32, ray: SurfaceSightRay, engage_engine: bool,
    ) -> Option<VehicleAssembly> {
        self.board_vehicle_on_face(frame, u, v, layer_elev, ray, engage_engine).0
    }

    fn board_craft_by_id(&mut self, frame: &SurfaceFrame, craft: crate::CraftIdentity) -> Option<VehicleAssembly> {
        self.molds.board_craft_by_id(frame, craft)
    }

    fn park_vehicle_at(&mut self, frame: &SurfaceFrame, assembly: VehicleAssembly) -> (i32, i32) {
        self.molds.park_vehicle(&self.strata, &self.shafts, frame, assembly)
    }

    fn capture_blueprint_at(
        &self,
        frame: &SurfaceFrame,
        u: i32,
        v: i32,
        layer_elev: f32,
        ray: SurfaceSightRay,
    ) -> Option<CraftBlueprint> {
        self.molds.capture_blueprint(frame, u, v, layer_elev, ray)
    }

    fn aimed_empty_rig_at(&self, frame: &SurfaceFrame, u: i32, v: i32, base: f32, ray: SurfaceSightRay) -> bool {
        let ground_top = (self.elevation_at(u, v) as f32) * 0.5;
        let sub = base < (self.crust_floor_at(u, v) as f32) * 0.5 + 0.1;
        self.molds.aimed_empty_rig(u, v, ground_top, sub, base, ray, frame)
    }

    fn build_rig_blueprint_at(
        &mut self,
        frame: &SurfaceFrame,
        u: i32,
        v: i32,
        base: f32,
        ray: SurfaceSightRay,
        blueprint: &CraftBlueprint,
    ) -> Option<(i32, i32)> {
        let ground_top = (self.elevation_at(u, v) as f32) * 0.5;
        let sub = base < (self.crust_floor_at(u, v) as f32) * 0.5 + 0.1;
        self.molds
            .build_rig_blueprint(&self.strata, &self.shafts, frame, u, v, ground_top, sub, base, ray, blueprint)
    }

    fn exposed_ore_at(&self, u: i32, v: i32, step: i32) -> Option<BlockMedium> {
        self.shafts.exposed_ore_at(u, v, step)
    }
    fn accept_disclosure(&mut self, stratum: ExposedStratum) {
        self.shafts.accept_disclosure(stratum);
    }
    fn drain_disclosures(&mut self, out: &mut Vec<ExposedStratum>) {
        self.shafts.drain_disclosures(out);
    }
    fn capture_sector_state(&self, gsu: i32, gsv: i32) -> (u64, crate::SectorColumnState) {
        let (shafts, strata) = self.shafts.capture_sector(gsu, gsv);
        let (bare_mask, blocks, rigs) = self.molds.capture_sector(gsu, gsv);
        (bare_mask, crate::SectorColumnState::new(shafts, strata, blocks, rigs))
    }
    fn apply_sector_state(&mut self, gsu: i32, gsv: i32, bare_mask: u64, cols: &crate::SectorColumnState) {
        self.shafts.apply_sector(gsu, gsv, cols.shafts(), cols.strata());
        self.molds.apply_sector(&self.strata, gsu, gsv, bare_mask, cols);
    }

    fn collect_modified_sectors(&self, out: &mut Vec<(i32, i32)>) {
        self.shafts.collect_modified_sectors(out);
        self.molds.collect_modified_sectors(out);
        out.sort_unstable();
        out.dedup();
    }

    fn apply_signal_layer(&mut self, world_pos: Vec3, u: i32, v: i32, layer_elev: f32, command: crate::SignalCommand) -> Option<(bool, super::AlteredDomain)> {
        self.molds.apply_signal_layer(world_pos, u, v, layer_elev, command)
    }
    fn crown_origin_plinth(&mut self) { self.molds.crown_origin_plinth(); }
    fn allocated_brick_bytes(&self) -> usize { self.molds.allocated_brick_bytes() }
    fn crane_dock_query(&self, frame: &SurfaceFrame, order: super::CraneDockQueryOrder) -> super::CraneDockQueryReply {
        super::crane_dock::ReliefDockView::new(&self.strata, &self.shafts, &self.molds).query_crane_dock(frame, order)
    }
    fn crane_dock_enact(&mut self, frame: &SurfaceFrame, order: super::CraneDockOrder<'_>) -> super::CraneDockResult {
        super::crane_dock::ReliefDockBay::new(&self.strata, &self.shafts, &mut self.molds).enact_crane_dock(frame, order)
    }
    fn query_displays(&self, frame: &SurfaceFrame, query: crate::DisplayQuery<'_>) {
        super::crane_dock::ReliefDockView::new(&self.strata, &self.shafts, &self.molds).dispatch_display_query(frame, query);
    }
    fn inscribe_display(&mut self, anchor: crate::SignAnchor, inscription: crate::SignInscription) -> bool { self.molds.inscribe_display(anchor, inscription) }
}
