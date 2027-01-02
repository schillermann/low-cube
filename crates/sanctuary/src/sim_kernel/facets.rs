use glam::Vec3;
use world::{
    BlockMedium, BlockMold, BodyId, CelestialAtlas, CleaveOutcome, CompanionPortal,
    CompanionPresence, CosmicFrame, CraftBlueprint, CraftIdentity, CraftPose, DeckDynamics,
    DeckFrame, DrivenCraft, ExposedStratum, FrameHandoff, GravityField, MeadowRing, MeshTarget,
    MiningEdge, ModuleSpec, PilotCraft, PlanetaryWorld, PlannedMount, SatchelManifest,
    SectorSnapshot, SightCone, SurfaceContact, SurfaceFind, SurvivorWelcome, TerrainMesh,
    VehicleAssembly, VesselBerth, VesselDeck, VesselPhysics, VesselSink, WorldEarthworks, WorldFact,
};
use super::LoopbackPlanet;

impl GravityField for LoopbackPlanet {
    fn pull_direction_at(&self, position: Vec3) -> Vec3 { self.kernel().world().pull_direction_at(position) }
    fn surface_up_at(&self, position: Vec3) -> Vec3 { self.kernel().world().surface_up_at(position) }
    fn apply_pull(&self, position: Vec3, dt: f32) -> Vec3 { self.kernel().world().apply_pull(position, dt) }
}

impl TerrainMesh for LoopbackPlanet {
    fn emit_surface(&self, target: &mut dyn MeshTarget) { self.kernel().world().emit_surface(target); }
    fn face_count(&self) -> usize { self.kernel().world().face_count() }
    fn emit_face(&self, index: usize, target: &mut dyn MeshTarget) { self.kernel().world().emit_face(index, target); }
    fn emit_modified_face(&self, target: &mut dyn MeshTarget) -> usize { self.kernel().world().emit_modified_face(target) }
    fn pending_slices(&self) -> bool { self.kernel().world().pending_slices() }
    fn drain_modified_slice(&mut self, target: &mut dyn MeshTarget) -> Option<usize> {
        self.kernel_mut().world_mut().drain_modified_slice(target)
    }
    fn face_patch_count(&self, slice: usize) -> usize { self.kernel().world().face_patch_count(slice) }
    fn emit_face_patch(&self, slice: usize, patch_slot: usize, target: &mut dyn MeshTarget) {
        self.kernel().world().emit_face_patch(slice, patch_slot, target);
    }
    fn drain_modified_patch(&mut self, target: &mut dyn MeshTarget) -> Option<(usize, usize)> {
        self.kernel_mut().world_mut().drain_modified_patch(target)
    }
    fn drain_stale_meadow_patch(&self, center: Vec3, ring: &mut MeadowRing, target: &mut dyn MeshTarget) -> Option<usize> {
        self.kernel().world().drain_stale_meadow_patch(center, ring, target)
    }
    fn emit_meadow_around(&self, center: Vec3, view_dir: Vec3, target: &mut dyn MeshTarget) {
        self.kernel().world().emit_meadow_around(center, view_dir, target);
    }
    fn emit_cosmic_field(&self, cone: SightCone, target: &mut dyn MeshTarget) {
        self.kernel().world().emit_cosmic_field(cone, target);
    }
    fn visible_slice_mask(&self, position: Vec3) -> u32 { self.kernel().world().visible_slice_mask(position) }
    fn drain_disclosures(&mut self, out: &mut Vec<(u8, ExposedStratum)>) {
        self.kernel_mut().world_mut().drain_disclosures(out);
    }
}

impl VesselPhysics for LoopbackPlanet {
    fn sample_deck_frame(&self, position: Vec3, player_height: f32) -> Option<DeckFrame> {
        self.kernel().world().sample_deck_frame(position, player_height)
    }
    fn resolve_deck_dynamics(&self, craft: CraftIdentity) -> Option<(CraftPose, DeckDynamics, Vec3)> {
        self.kernel().world().resolve_deck_dynamics(craft)
    }
    fn resolve_nested_berth(&self, berth: VesselBerth) -> VesselBerth {
        self.kernel().world().resolve_nested_berth(berth)
    }
    fn couple_docking_rings(&mut self) -> bool { self.kernel_mut().world_mut().couple_docking_rings() }
    fn undock_craft(&mut self, craft: CraftIdentity) -> bool { self.kernel_mut().world_mut().undock_craft(craft) }
    fn deck_floor_y(&self, craft: CraftIdentity, local_pos: Vec3, player_height: f32) -> Option<f32> {
        self.kernel().world().deck_floor_y(craft, local_pos, player_height)
    }
    fn resolve_craft_capsule_local(&self, craft: CraftIdentity, a: Vec3, b: Vec3, radius: f32) -> Vec3 {
        self.kernel().world().resolve_craft_capsule_local(craft, a, b, radius)
    }
    fn hull_velocity_at(&self, world_point: Vec3) -> Option<Vec3> {
        self.kernel().world().hull_velocity_at(world_point)
    }
    fn open_hatch_up_near(&self, world_point: Vec3) -> Option<Vec3> {
        self.kernel().world().open_hatch_up_near(world_point)
    }
    fn resolve_hull_capsule(&self, a: Vec3, b: Vec3, radius: f32) -> Vec3 {
        self.kernel().world().resolve_hull_capsule(a, b, radius)
    }
    fn nearby_boarding_gate(&self, craft_origin: Vec3) -> Option<(u8, f32)> {
        self.kernel().world().nearby_boarding_gate(craft_origin)
    }
    fn dock_craft_to_boarding_gate(&mut self, assembly: &world::VehicleAssembly) -> Option<world::VehicleAssembly> {
        self.kernel_mut().world_mut().dock_craft_to_boarding_gate(assembly)
    }
}

impl VesselDeck for LoopbackPlanet {
    fn board_passenger_seat(&self, eye: Vec3, direction: Vec3) -> Option<(CraftIdentity, Vec3, (Vec3, Vec3, Vec3))> {
        self.kernel().world().board_passenger_seat(eye, direction)
    }
    fn passenger_seat_frame(&self, craft: CraftIdentity, local_seat: Vec3) -> Option<(Vec3, Vec3, Vec3)> {
        self.kernel().world().passenger_seat_frame(craft, local_seat)
    }
    fn emit_active_crafts(&self, target: &mut dyn MeshTarget) { self.kernel().world().emit_active_crafts(target); }
    fn present_vessels(&self, sink: &mut dyn VesselSink) { self.kernel().world().present_vessels(sink); }
    fn present_vessels_near(&self, center: Vec3, radius: f32, sink: &mut dyn VesselSink) {
        self.kernel().world().present_vessels_near(center, radius, sink);
    }
    fn plan_molded_block(&self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> Option<PlannedMount> {
        self.kernel().world().plan_molded_block(eye, direction, avatar_pos, mold)
    }
    fn capture_vehicle_blueprint(&self, eye: Vec3, direction: Vec3) -> Option<CraftBlueprint> {
        self.kernel().world().capture_vehicle_blueprint(eye, direction)
    }
    fn aimed_empty_rig(&self, eye: Vec3, direction: Vec3, avatar_pos: Vec3) -> bool {
        self.kernel().world().aimed_empty_rig(eye, direction, avatar_pos)
    }
    fn collect_crane_terminals(&self, eye: Vec3, dir: Vec3, out: &mut Vec<world::CraneTerminal>) {
        self.kernel().world().collect_crane_terminals(eye, dir, out);
    }
    fn collect_wall_displays(&self, center: Vec3, radius: f32, out: &mut Vec<world::WallDisplayBoard>) {
        self.kernel().world().collect_wall_displays(center, radius, out);
    }
    fn display_inscription(&self, anchor: world::SignAnchor) -> world::SignInscription {
        self.kernel().world().display_inscription(anchor)
    }
}

impl CompanionPortal for LoopbackPlanet {
    fn sync_presence(&mut self, _presence: CompanionPresence) {}
    fn sync_pilot_craft(&mut self, craft: PilotCraft) { self.track_piloted(craft); }
    fn active_companions(&self, _out: &mut Vec<CompanionPresence>) {}
    fn active_crafts(&self, _out: &mut Vec<DrivenCraft>) {}
    fn commit_local_survivor(&mut self, locus: world::SurvivorLocus, manifest: SatchelManifest) {
        self.note_owner_checkpoint(locus, manifest);
    }
    fn seal_local_survivor(&mut self, locus: world::SurvivorLocus, manifest: SatchelManifest) {
        self.seal_owner_checkpoint(locus, manifest);
    }
}

impl PlanetaryWorld for LoopbackPlanet {
    fn constrain_to_surface(&self, position: Vec3, player_height: f32) -> Vec3 {
        self.kernel().world().constrain_to_surface(position, player_height)
    }
    fn surface_contact(&self, probe: Vec3, clearance: f32) -> SurfaceContact {
        self.kernel().world().surface_contact(probe, clearance)
    }
    fn canopy_drag(&self, position: Vec3) -> f32 { self.kernel().world().canopy_drag(position) }
    fn placed_camera_tripod(&self) -> Option<(Vec3, Vec3, Vec3)> { self.kernel().world().placed_camera_tripod() }
    fn collect_medium_sites(&self, medium: BlockMedium, out: &mut Vec<(Vec3, Vec3)>) {
        self.kernel().world().collect_medium_sites(medium, out);
    }
    fn collect_offworld_medium_sites(&self, medium: BlockMedium, out: &mut Vec<(BodyId, Vec3, Vec3)>) {
        self.kernel().world().collect_offworld_medium_sites(medium, out);
    }
    fn assigned_spawn_point(&self) -> Option<Vec3> {
        self.kernel().world().assigned_spawn_point().or_else(|| self.assigned_earth_beacon())
    }
    fn assigned_survivor(&self) -> Option<SurvivorWelcome> { Some(self.owner().welcome()) }
    fn step_surface(&mut self, dt: f32) -> bool { self.kernel_mut().step(dt) }
    fn step_active_zones(&mut self, dt: f32, earth_zone_mask: u8, active_bodies: &[BodyId]) -> bool {
        self.kernel_mut().step_zones(dt, earth_zone_mask, active_bodies)
    }
    fn step_local_flora(&mut self, dt: f32) -> bool { self.kernel_mut().world_mut().step_local_flora(dt) }
    fn lethal_at(&self, position: Vec3) -> bool { self.kernel().world().lethal_at(position) }
    fn opaque_at(&self, position: Vec3) -> bool { self.kernel().world().opaque_at(position) }
    fn scan_opaque_column(&self, base: Vec3, up_step: Vec3, overhead_probes: usize, out_solid: &mut [bool]) -> bool {
        self.kernel().world().scan_opaque_column(base, up_step, overhead_probes, out_solid)
    }
    fn confine_beneath_crust(&self, position: Vec3) -> Vec3 { self.kernel().world().confine_beneath_crust(position) }
    fn local_body_point(&self, position: Vec3) -> Vec3 { self.kernel().world().local_body_point(position) }
    fn celestial_atlas(&self) -> CelestialAtlas { self.kernel().world().celestial_atlas() }
    fn cosmic_frame(&self) -> CosmicFrame { self.kernel().world().cosmic_frame() }
    fn align_epoch(&mut self, epoch_secs: f64) { self.kernel_mut().world_mut().align_epoch(epoch_secs); }
    fn anchor_to_frame(&mut self, frame: CosmicFrame, local_pos: Vec3) {
        self.kernel_mut().world_mut().anchor_to_frame(frame, local_pos);
    }
    fn reconcile_cosmic_frame(&mut self, local_pos: Vec3, local_vel: Vec3) -> Option<FrameHandoff> {
        self.kernel_mut().world_mut().reconcile_cosmic_frame(local_pos, local_vel)
    }
}

impl WorldEarthworks for LoopbackPlanet {
    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.with_chronicled(|w| w.harvest_surface(eye, direction))
    }
    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> {
        self.with_chronicled(|w| w.loosen_surface(eye, direction, stage))
    }
    fn surface_yields_to(&self, eye: Vec3, direction: Vec3, edge: MiningEdge) -> bool {
        self.kernel().world().surface_yields_to(eye, direction, edge)
    }
    fn aimed_surface_medium(&self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.kernel().world().aimed_surface_medium(eye, direction)
    }
    fn aimed_surface_face(&self, eye: Vec3, direction: Vec3) -> Option<world::AimedFace> {
        self.kernel().world().aimed_surface_face(eye, direction)
    }
    fn aimed_surface_coat(&self, eye: Vec3, direction: Vec3) -> Option<world::SurfaceCoat> {
        self.kernel().world().aimed_surface_coat(eye, direction)
    }
    fn aimed_surface_integrity(&self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> {
        self.kernel().world().aimed_surface_integrity(eye, direction)
    }
    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome {
        self.with_chronicled(|w| w.strike_timber(eye, direction))
    }
    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind {
        self.with_chronicled(|w| w.forage_surface(eye, direction))
    }
    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool {
        self.with_chronicled(|w| w.cast_surface_find(eye, direction, find))
    }
    fn place_molded_surface_block(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> bool {
        self.with_chronicled(|w| w.place_molded_surface_block(eye, direction, avatar_pos, mold))
    }
    fn place_scaled_surface_module(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, spec: ModuleSpec) -> bool {
        self.with_chronicled(|w| w.place_scaled_surface_module(eye, direction, avatar_pos, spec))
    }
    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: world::SurfaceCoat) -> bool {
        self.with_chronicled(|w| w.coat_surface(eye, direction, coat))
    }
    fn weld_frame(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.with_chronicled(|w| w.weld_frame(eye, direction))
    }
    fn damage_hull(&mut self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> {
        self.with_chronicled(|w| w.damage_hull(eye, direction))
    }
    fn inscribe_display(&mut self, probe: Vec3, anchor: world::SignAnchor, inscription: world::SignInscription) -> bool {
        self.with_chronicled(|w| w.inscribe_display(probe, anchor, inscription))
    }
    fn apply_signal_at(&mut self, world_pos: Vec3, command: world::SignalCommand) -> Option<bool> {
        self.with_chronicled(|w| w.apply_signal_at(world_pos, command))
    }
    fn adjust_rig(&mut self, eye: Vec3, direction: Vec3, delta_steps: i32, rotate_quarter: bool) -> bool {
        self.with_chronicled(|w| w.adjust_rig(eye, direction, delta_steps, rotate_quarter))
    }
    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool {
        self.with_chronicled(|w| w.lower_rig(eye, direction))
    }
    fn query_crane_mooring(&self, order: world::CraneDockQueryOrder) -> world::CraneDockQueryReply {
        self.kernel().world().query_crane_mooring(order)
    }
    fn enact_crane_mooring(&mut self, order: world::CraneDockOrder<'_>) -> world::CraneDockResult {
        self.with_chronicled(|w| w.enact_crane_mooring(order))
    }
    fn build_rig_blueprint(&mut self, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> bool {
        self.with_chronicled(|w| w.build_rig_blueprint(eye, direction, blueprint))
    }
    fn board_vehicle(&mut self, eye: Vec3, direction: Vec3, holding_block: bool) -> Option<VehicleAssembly> {
        if holding_block {
            self.with_chronicled(|w| w.board_vehicle(eye, direction, true))
        } else {
            self.kernel_mut().world_mut().board_vehicle(eye, direction, false)
        }
    }
    fn board_craft_by_id(&mut self, craft: CraftIdentity, near: Vec3) -> Option<VehicleAssembly> {
        self.with_chronicled(|w| w.board_craft_by_id(craft, near))
    }
    fn park_vehicle(&mut self, assembly: VehicleAssembly) -> bool {
        self.with_chronicled(|w| w.park_vehicle(assembly))
    }
    fn park_moving_vehicle(&mut self, assembly: VehicleAssembly, lv: Vec3, av: Vec3, pa: Vec3) -> bool {
        self.with_chronicled(|w| w.park_moving_vehicle(assembly, lv, av, pa))
    }
    fn disclose_stratum(&mut self, face_index: usize, stratum: ExposedStratum) {
        self.kernel_mut().world_mut().disclose_stratum(face_index, stratum);
    }
    fn offworld_frame(&self, probe: Vec3) -> Option<(BodyId, Vec3)> { self.kernel().world().offworld_frame(probe) }
    fn body_center(&self, body: BodyId) -> Option<Vec3> { self.kernel().world().body_center(body) }
    fn harvest_offworld(&mut self, body: BodyId, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.with_chronicled(|w| w.harvest_offworld(body, eye, direction))
    }
    fn enact_offworld(&mut self, body: BodyId, fact: &WorldFact) -> bool {
        self.with_chronicled(|w| w.enact_offworld(body, fact))
    }
    fn capture_sector_snapshot(&self, face: u8, gsu: i32, gsv: i32) -> SectorSnapshot {
        self.kernel().world().capture_sector_snapshot(face, gsu, gsv)
    }
    fn apply_sector_snapshot(&mut self, snapshot: &SectorSnapshot) -> bool {
        self.kernel_mut().world_mut().apply_sector_snapshot(snapshot)
    }
    fn collect_sector_snapshots(&self, out: &mut Vec<SectorSnapshot>) {
        self.kernel().world().collect_sector_snapshots(out);
    }
    fn capture_offworld_snapshot(&mut self, body: BodyId, face: u8, gsu: i32, gsv: i32) -> SectorSnapshot {
        self.kernel_mut().world_mut().capture_offworld_snapshot(body, face, gsu, gsv)
    }
    fn collect_offworld_snapshots(&mut self, out: &mut Vec<(BodyId, SectorSnapshot)>) {
        self.kernel_mut().world_mut().collect_offworld_snapshots(out);
    }
}
