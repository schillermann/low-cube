use glam::Vec3;
use crate::MeshTarget;
use crate::block::{BlockMedium, GridCell, MiningEdge};
use crate::brick_arena::{ModuleSpec, RawAtom};
use crate::frame::SurfaceFrame;
use super::craft_entity::{CraftBlueprint, VesselSink};
use super::mineral_vein::ExposedStratum;
use super::planned_mount::MountDomain;
use super::sight_ray::SurfaceSightRay;
use super::vehicle_assembly::VehicleAssembly;
pub use super::zoned::ZonedRelief;

/// Behavioral interface for planetary relief elevation evaluation ("Tell, Don't Ask").
pub trait ReliefElevation: Send + Sync {
    /// Discretized integer block elevation relative to base face datum.
    fn elevation_at(&self, u: i32, v: i32) -> i32;

    /// Pristine natural block elevation prior to player earthworks.
    fn natural_elevation_at(&self, u: i32, v: i32) -> i32 { self.elevation_at(u, v) }

    /// Continuous surface elevation in meters for physical avatar constraint.
    fn surface_height_at(&self, u: f32, v: f32) -> f32;

    /// Continuous supporting surface elevation in meters for an entity at foot_elev with body span.
    fn support_height_at(&self, u: f32, v: f32, _foot_elev: f32, _body_span: f32) -> f32 { self.surface_height_at(u, v) }

    /// Indicates whether a placed block occupies the vertical layer at (u, v).
    fn layer_occupied_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> bool { false }

    /// Indicates whether an unoccupied cantilever crane boom slot sits at (u, v, layer_elev).
    fn boom_slot_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> bool { false }

    /// Resolves the effective cell and base elevation where a non-crane block aimed at (u, v, base) will mount.
    fn effective_placement_cell(&self, u: i32, v: i32, base: f32) -> Option<(i32, i32, f32)> {
        Some((u, v, base))
    }

    /// Resolves the verified target cell, final floor elevation, and construction domain for a candidate block.
    fn resolve_planned_site(&self, u: i32, v: i32, base: f32, _medium: BlockMedium) -> Option<(GridCell, f32, MountDomain)> {
        Some((GridCell::new(u, v), base, MountDomain::WorldCube))
    }

    /// Presents moored and crane-hoisted surface vessels to a GPU vessel sink.
    fn present_vessels(&self, _frame: &SurfaceFrame, _sink: &mut dyn VesselSink) {}

    /// Checks whether a 3D sight ray point (u, v, ray_elev) hits solid terrain or a placed block, returning its top elevation.
    fn hit_top_at(&self, u: f32, v: f32, ray_elev: f32) -> Option<f32> {
        let surf = self.surface_height_at(u, v);
        if ray_elev <= surf + 0.02 { Some(surf) } else { None }
    }

    /// Scans vertical opacity for a column of `out_solid.len()` steps along `d_elev`, returning overhead clearance.
    fn scan_column_opacity(
        &self,
        u: f32,
        v: f32,
        elev0: f32,
        d_elev: f32,
        overhead_probes: usize,
        out_solid: &mut [bool],
    ) -> bool {
        let (cu, cv) = GridCell::at_planar(u, v).feed_coordinates(|cu, cv| (cu, cv));
        let core_top = (self.crust_floor_at(cu, cv) as f32) * GridCell::SPAN;
        for (step, slot) in out_solid.iter_mut().enumerate() {
            let elev = elev0 + d_elev * (step as f32);
            *slot = elev <= core_top || self.hit_top_at(u, v, elev).is_some();
        }
        if out_solid.last().copied().unwrap_or(false) {
            return false;
        }
        let top_start = elev0 + d_elev * (out_solid.len() as f32);
        for probe in 0..overhead_probes {
            let elev = top_start + d_elev * (probe as f32);
            if elev <= core_top || self.hit_top_at(u, v, elev).is_some() {
                return false;
            }
        }
        true
    }

    /// Indicates whether the discrete cell (u, v) was excavated by earthworks.
    fn reworked_at(&self, _u: i32, _v: i32) -> bool { false }

    /// Indicates whether an entity at tangential (u, v) and elevation above datum contacts the lethal exposed core floor.
    fn lethal_at(&self, _u: f32, _v: f32, _elev: f32) -> bool { false }

    /// Deepest diggable crust step of the discrete cell (u, v).
    fn crust_floor_at(&self, _u: i32, _v: i32) -> i32 { i32::MIN }

    /// Tangential coordinates and elevation of an eye at (u, v, elev) kept inside enclosed rooms and niches.
    fn confine(&self, u: f32, v: f32, elev: f32) -> (f32, f32, f32) { (u, v, elev) }

    /// Indicates whether the discrete cell (u, v) has bare exposed soil without regrown grass.
    fn bare_dirt_at(&self, _u: i32, _v: i32) -> bool { false }

    /// Indicates whether the planetary ground surface at (u, v) is scarred or smothered beneath a block.
    fn ground_bare_at(&self, u: i32, v: i32) -> bool { self.bare_dirt_at(u, v) }

    /// Indicates whether a dynamic parked vehicle suppresses 3D grass blades at `(u, v)` without scarring soil.
    fn suppresses_meadow_blades_at(&self, _u: i32, _v: i32) -> bool { false }

    /// Emits molded voxel shapes at cell if present, returning true when emitted.
    fn emit_molded_top(&self, _cell: GridCell, _frame: &SurfaceFrame, _top_col: Vec3, _wall_col: Vec3, _target: &mut dyn MeshTarget) -> bool { false }

    /// Advances grass regrowth across bare dirt cells bordering grass within 1 block height.
    fn step_grass(&mut self, _dt: f32) -> Vec<(i32, i32)> { Vec::new() }

    /// Partial digging stage (0..=3) at a specific vertical layer within (u, v).
    fn layer_dig_stage_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> u8 { 0 }

    /// Marks or clears partial digging progress (0..=3) at a specific vertical layer within (u, v).
    fn mark_dig_layer(&mut self, _u: i32, _v: i32, _layer_elev: f32, _stage: u8) -> Option<BlockMedium> { None }

    /// Indicates whether the targeted block layer at (u, v) yields to `edge`.
    fn layer_yields_to(&self, _u: i32, _v: i32, _layer_elev: f32, _edge: MiningEdge) -> bool { true }

    /// Material medium occupying `layer_elev` within `(u, v)`.
    fn layer_medium_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> BlockMedium { BlockMedium::TurfEarth }
    fn strike_sight(&self, _frame: &SurfaceFrame, _half: i32, _ray: SurfaceSightRay, _reach: f32) -> Option<crate::AimedFace> { None }
    fn solid_at_world(&self, frame: &SurfaceFrame, point: Vec3) -> bool {
        let (u, v) = frame.decompose(point);
        let elev = frame.elevation_of(point);
        let (cu, cv) = GridCell::at_planar(u, v).feed_coordinates(|cu, cv| (cu, cv));
        elev <= (self.crust_floor_at(cu, cv) as f32) * GridCell::SPAN || self.hit_top_at(u, v, elev).is_some()
    }

    /// Excavates a specific vertical block layer within (u, v).
    fn excavate_layer(&mut self, u: i32, v: i32, layer_elev: f32) -> bool {
        self.harvest_layer(u, v, layer_elev).is_some()
    }

    /// Excavates a specific vertical block layer within (u, v), returning the harvested block medium.
    fn harvest_layer(&mut self, _u: i32, _v: i32, _layer_elev: f32) -> Option<BlockMedium> {
        None
    }

    /// Stacks one unboxed `RawAtom` block layer at `(u, v)`.
    fn stack_molded_cell(&mut self, _u: i32, _v: i32, _base: f32, _atom: RawAtom) -> bool { false }

    /// Places a multi-block or scalable `ModuleSpec` anchored at `(u, v, base)`.
    fn stack_module_cell(&mut self, _u: i32, _v: i32, _base: f32, _spec: ModuleSpec) -> bool { false }

    /// Applies or strips a `SurfaceCoat` on the solid block at `(world_pos, u, v, layer_elev)`.
    fn coat_layer(&mut self, _world_pos: Vec3, _u: i32, _v: i32, _layer_elev: f32, _coat: crate::SurfaceCoat) -> Option<super::AlteredDomain> {
        None
    }

    /// Welds an unwelded `Frame` or repairs a `Damaged` block to `Intact` at `(world_pos, u, v, layer_elev)`.
    fn weld_layer(&mut self, _world_pos: Vec3, _u: i32, _v: i32, _layer_elev: f32) -> Option<(BlockMedium, super::AlteredDomain)> {
        None
    }

    /// Degrades structural `HullIntegrity` one step (`Intact -> Damaged -> Frame`) at `(world_pos, u, v, layer_elev)`.
    fn damage_layer(&mut self, _world_pos: Vec3, _u: i32, _v: i32, _layer_elev: f32) -> Option<(crate::HullIntegrity, super::AlteredDomain)> {
        None
    }

    /// Applies a `SignalCommand` to a switchable block at `(world_pos, u, v, layer_elev)`.
    fn apply_signal_layer(&mut self, _world_pos: Vec3, _u: i32, _v: i32, _layer_elev: f32, _command: crate::SignalCommand) -> Option<(bool, super::AlteredDomain)> {
        None
    }

    /// Reads the `SurfaceCoat` currently applied to the solid block at `(u, v, layer_elev)`.
    fn layer_coat_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> crate::SurfaceCoat {
        crate::SurfaceCoat::Bare
    }

    /// Reads the `HullIntegrity` of the molded block at `(u, v, layer_elev)`.
    fn layer_integrity_at(&self, _u: i32, _v: i32, _layer_elev: f32) -> Option<crate::HullIntegrity> {
        None
    }

    /// Raises, lowers, or rotates a polyhedral cantilever rig at or holding (u, v).
    fn adjust_rig_at(&mut self, _u: i32, _v: i32, _delta_steps: i32, _rotate_quarter: bool) -> (bool, (i32, i32)) { (false, (0, 0)) }

    /// Operates the ground-level Hoist or Reach joystick of a cantilever crane hit by `(eye, dir)`.
    fn adjust_rig_joystick(&mut self, _frame: &SurfaceFrame, _eye: Vec3, _dir: Vec3, _delta_steps: i32) -> Option<(i32, i32)> { None }

    /// Immediately finishes any pending cantilever-crane slew animation or lever spring return.
    fn settle_rigs(&mut self) -> Vec<(i32, i32)> { Vec::new() }

    /// Tripod hub position, base forward axis, and up axis of a placed field camera, if present.
    fn placed_camera_tripod(&self, _frame: &SurfaceFrame) -> Option<(Vec3, Vec3, Vec3)> { None }

    /// Collects world-space `(ceiling_point, surface_normal)` sites atop placed blocks of `medium`.
    fn collect_medium_sites(&self, _medium: BlockMedium, _frame: &SurfaceFrame, _out: &mut Vec<(Vec3, Vec3)>) {}

    /// Lowers a polyhedral cantilever rig assembly onto the ground when its mast at (u, v) is clicked.
    fn lower_rig_at(&mut self, _u: i32, _v: i32) -> bool { false }

    /// Boards a cabin seat or engages a car engine at (u, v, layer_elev), returning `(assembly, terrain_changed)`.
    fn board_vehicle_on_face(
        &mut self, frame: &SurfaceFrame, u: i32, v: i32, layer_elev: f32, ray: SurfaceSightRay, engage_engine: bool,
    ) -> (Option<VehicleAssembly>, bool) {
        (self.board_vehicle_at(frame, u, v, layer_elev, ray, engage_engine), false)
    }

    /// Boards a cabin seat or engages a car engine at (u, v, layer_elev).
    fn board_vehicle_at(
        &mut self, _frame: &SurfaceFrame, _u: i32, _v: i32, _layer_elev: f32, _ray: SurfaceSightRay, _engage_engine: bool,
    ) -> Option<VehicleAssembly> {
        None
    }

    /// Boards a parked or crane-clamped drivable craft matching `craft` by exact `CraftIdentity`.
    fn board_craft_by_id(&mut self, _frame: &SurfaceFrame, _craft: crate::CraftIdentity) -> Option<VehicleAssembly> {
        None
    }

    /// Deposits a driven vehicle assembly back into the terrain grid on dismount.
    fn park_vehicle_at(&mut self, _frame: &SurfaceFrame, _assembly: VehicleAssembly) -> (i32, i32) {
        (0, 0)
    }

    /// Captures a non-destructive blueprint from an aimed crane craft or parked vehicle.
    fn capture_blueprint_at(
        &self,
        _frame: &SurfaceFrame,
        _u: i32,
        _v: i32,
        _layer_elev: f32,
        _ray: SurfaceSightRay,
    ) -> Option<CraftBlueprint> {
        None
    }

    /// Indicates whether the sight ray targets an empty cantilever crane arm ready for blueprint construction.
    fn aimed_empty_rig_at(
        &self,
        _frame: &SurfaceFrame,
        _u: i32,
        _v: i32,
        _base: f32,
        _ray: SurfaceSightRay,
    ) -> bool {
        false
    }

    /// Constructs `blueprint` onto an aimed empty cantilever crane arm, returning the mast cell to refresh.
    fn build_rig_blueprint_at(
        &mut self,
        _frame: &SurfaceFrame,
        _u: i32,
        _v: i32,
        _base: f32,
        _ray: SurfaceSightRay,
        _blueprint: &CraftBlueprint,
    ) -> Option<(i32, i32)> {
        None
    }

    /// Air-exposed subterranean mineral ore at `(u, v, step)`, if uncovered.
    fn exposed_ore_at(&self, _u: i32, _v: i32, _step: i32) -> Option<BlockMedium> {
        None
    }

    /// Applies an authoritative sanctuary stratum disclosure onto a client relief face.
    fn accept_disclosure(&mut self, _stratum: ExposedStratum) {}

    /// Drains newly uncovered subterranean strata produced since the previous drain.
    fn drain_disclosures(&mut self, _out: &mut Vec<ExposedStratum>) {}

    /// Advances grass regrowth and returns `(refreshed_cells, simulation_still_active)`.
    fn step_grass_activity(&mut self, dt: f32) -> (Vec<(i32, i32)>, bool) {
        let cells = self.step_grass(dt);
        let active = !cells.is_empty();
        (cells, active)
    }

    /// Captures raycast-free `(bare_mask, SectorColumnState)` for `4m × 4m` sector `(gsu, gsv)`.
    fn capture_sector_state(&self, _gsu: i32, _gsv: i32) -> (u64, crate::SectorColumnState) {
        (0, crate::SectorColumnState::untouched())
    }

    /// Applies raycast-free `(bare_mask, SectorColumnState)` onto `4m × 4m` sector `(gsu, gsv)`.
    fn apply_sector_state(&mut self, _gsu: i32, _gsv: i32, _bare_mask: u64, _cols: &crate::SectorColumnState) {}

    /// Appends all modified `(gsu, gsv)` `4m × 4m` sector keys on this relief surface.
    fn collect_modified_sectors(&self, _out: &mut Vec<(i32, i32)>) {}

    /// Installs the zero-brick `OriginStone` sanctuary plinth at `(-1, -1)`.
    fn crown_origin_plinth(&mut self) {}

    /// Total heap bytes allocated in `Brick8` voxel containers (`0` on untouched planets).
    fn allocated_brick_bytes(&self) -> usize { 0 }

    fn crane_dock_query(&self, _frame: &SurfaceFrame, _order: super::CraneDockQueryOrder) -> super::CraneDockQueryReply {
        super::CraneDockQueryReply::Absent
    }

    fn crane_dock_enact(&mut self, _frame: &SurfaceFrame, _order: super::CraneDockOrder<'_>) -> super::CraneDockResult {
        super::CraneDockResult::Unchanged
    }

    fn query_displays(&self, _frame: &SurfaceFrame, _query: crate::DisplayQuery<'_>) {}

    fn inscribe_display(&mut self, _anchor: crate::SignAnchor, _inscription: crate::SignInscription) -> bool {
        false
    }
}
