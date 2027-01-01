use std::net::SocketAddr;
use glam::Vec3;
use world::{
    BlockMedium, BlockMold, CleaveOutcome, CompanionPortal, CompanionPresence, CraftBlueprint,
    CraftIdentity, CraftPose, DeckFrame, DrivenCraft, ExposedStratum, GravityField, MeadowRing,
    MeshTarget, MiningEdge, PilotCraft, PlanetaryWorld, SightCone, SurfaceFind, TerrainMesh,
    VehicleAssembly, VesselDeck, VesselPhysics, WorldEarthworks,
};
use crate::sanctuary_host::SanctuaryHost;

/// Decorator turning any authoritative `PlanetaryWorld` into a live lock-free multiplayer host.
pub struct HostedPlanet {
    host: SanctuaryHost,
}

impl HostedPlanet {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(host: SanctuaryHost) -> Self {
        Self { host }
    }

    /// Secondary constructor spawning the lock-free `SocketLoop` standby heartbeat over `HostWire`.
    pub fn spawning(host: SanctuaryHost) -> Self {
        Self::new(host.spawn_standby())
    }

    pub fn active(&self) -> bool {
        self.host.standby_active()
    }
}

impl GravityField for HostedPlanet {
    fn pull_direction_at(&self, position: Vec3) -> Vec3 { self.host.world().pull_direction_at(position) }
    fn surface_up_at(&self, position: Vec3) -> Vec3 { self.host.world().surface_up_at(position) }
    fn apply_pull(&self, position: Vec3, dt: f32) -> Vec3 { self.host.world().apply_pull(position, dt) }
}

impl TerrainMesh for HostedPlanet {
    fn emit_surface(&self, target: &mut dyn MeshTarget) { self.host.world().emit_surface(target); }
    fn face_count(&self) -> usize { self.host.world().face_count() }
    fn emit_face(&self, index: usize, target: &mut dyn MeshTarget) { self.host.world().emit_face(index, target); }
    fn emit_modified_face(&self, target: &mut dyn MeshTarget) -> usize { self.host.world().emit_modified_face(target) }
    fn pending_slices(&self) -> bool { self.host.world().pending_slices() }
    fn drain_modified_slice(&mut self, target: &mut dyn MeshTarget) -> Option<usize> { self.host.world_mut().drain_modified_slice(target) }
    fn face_patch_count(&self, slice: usize) -> usize { self.host.world().face_patch_count(slice) }
    fn emit_face_patch(&self, slice: usize, patch_slot: usize, target: &mut dyn MeshTarget) { self.host.world().emit_face_patch(slice, patch_slot, target); }
    fn drain_modified_patch(&mut self, target: &mut dyn MeshTarget) -> Option<(usize, usize)> { self.host.world_mut().drain_modified_patch(target) }
    fn drain_stale_meadow_patch(&self, center: Vec3, ring: &mut MeadowRing, target: &mut dyn MeshTarget) -> Option<usize> {
        self.host.world().drain_stale_meadow_patch(center, ring, target)
    }
    fn emit_meadow_around(&self, center: Vec3, view_dir: Vec3, target: &mut dyn MeshTarget) { self.host.world().emit_meadow_around(center, view_dir, target); }
    fn emit_cosmic_field(&self, cone: SightCone, target: &mut dyn MeshTarget) { self.host.world().emit_cosmic_field(cone, target); }
    fn visible_slice_mask(&self, position: Vec3) -> u32 { self.host.world().visible_slice_mask(position) }
    fn drain_disclosures(&mut self, out: &mut Vec<(u8, ExposedStratum)>) { self.host.world_mut().drain_disclosures(out); }
}

impl VesselPhysics for HostedPlanet {
    fn sample_deck_frame(&self, position: Vec3, player_height: f32) -> Option<DeckFrame> { self.host.sample_deck_frame(position, player_height) }
    fn resolve_deck_dynamics(&self, craft: CraftIdentity) -> Option<(CraftPose, world::DeckDynamics, Vec3)> {
        self.host.resolve_deck_dynamics(craft)
    }
    fn resolve_nested_berth(&self, berth: world::VesselBerth) -> world::VesselBerth {
        self.host.world().resolve_nested_berth(berth)
    }
    fn couple_docking_rings(&mut self) -> bool { self.host.world_mut().couple_docking_rings() }
    fn undock_craft(&mut self, craft: CraftIdentity) -> bool { self.host.world_mut().undock_craft(craft) }
    fn deck_floor_y(&self, craft: CraftIdentity, local_pos: Vec3, player_height: f32) -> Option<f32> {
        self.host.deck_floor_y(craft, local_pos, player_height)
    }
    fn resolve_craft_capsule_local(&self, craft: CraftIdentity, a: Vec3, b: Vec3, radius: f32) -> Vec3 {
        self.host.resolve_craft_capsule_local(craft, a, b, radius)
    }
    fn hull_velocity_at(&self, world_point: Vec3) -> Option<Vec3> {
        self.host.world().hull_velocity_at(world_point)
    }
    fn open_hatch_up_near(&self, world_point: Vec3) -> Option<Vec3> {
        self.host.world().open_hatch_up_near(world_point)
    }
    fn resolve_hull_capsule(&self, a: Vec3, b: Vec3, radius: f32) -> Vec3 {
        self.host.world().resolve_hull_capsule(a, b, radius)
    }
    fn nearby_boarding_gate(&self, craft_origin: Vec3) -> Option<(u8, f32)> {
        self.host.world().nearby_boarding_gate(craft_origin)
    }
    fn dock_craft_to_boarding_gate(&mut self, assembly: &world::VehicleAssembly) -> Option<world::VehicleAssembly> {
        self.host.world_mut().dock_craft_to_boarding_gate(assembly)
    }
}

impl VesselDeck for HostedPlanet {
    fn board_passenger_seat(&self, eye: Vec3, direction: Vec3) -> Option<(CraftIdentity, Vec3, (Vec3, Vec3, Vec3))> { self.host.board_passenger_seat(eye, direction) }
    fn passenger_seat_frame(&self, craft: CraftIdentity, local_seat: Vec3) -> Option<(Vec3, Vec3, Vec3)> { self.host.passenger_seat_frame(craft, local_seat) }
    fn emit_active_crafts(&self, target: &mut dyn MeshTarget) {
        self.host.world().emit_active_crafts(target);
        self.host.emit_guest_crafts(target);
    }
    fn present_vessels(&self, sink: &mut dyn world::VesselSink) {
        self.host.world().present_vessels(sink);
        self.host.present_guest_vessels(sink);
    }
    fn present_vessels_near(&self, center: Vec3, radius: f32, sink: &mut dyn world::VesselSink) {
        self.host.world().present_vessels_near(center, radius, sink);
        self.host.present_guest_vessels(sink);
    }
    fn plan_molded_block(&self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> Option<world::PlannedMount> {
        self.host.world().plan_molded_block(eye, direction, avatar_pos, mold)
    }
    fn capture_vehicle_blueprint(&self, eye: Vec3, direction: Vec3) -> Option<CraftBlueprint> { self.host.world().capture_vehicle_blueprint(eye, direction) }
    fn aimed_empty_rig(&self, eye: Vec3, direction: Vec3, avatar_pos: Vec3) -> bool { self.host.world().aimed_empty_rig(eye, direction, avatar_pos) }
    fn collect_crane_terminals(&self, eye: Vec3, dir: Vec3, out: &mut Vec<world::CraneTerminal>) { self.host.world().collect_crane_terminals(eye, dir, out); }
    fn collect_wall_displays(&self, center: Vec3, radius: f32, out: &mut Vec<world::WallDisplayBoard>) { self.host.world().collect_wall_displays(center, radius, out); }
    fn display_inscription(&self, anchor: world::SignAnchor) -> world::SignInscription { self.host.world().display_inscription(anchor) }
}

impl CompanionPortal for HostedPlanet {
    fn sync_presence(&mut self, presence: CompanionPresence) { self.host.sync_host_presence(presence); }
    fn sync_berth_presence(&mut self, presence: CompanionPresence, berth: world::VesselBerth) {
        self.host.sync_host_berth_presence(presence, berth);
    }
    fn sync_pilot_craft(&mut self, craft: PilotCraft) { self.host.sync_host_craft(craft); }
    fn active_companions(&self, out: &mut Vec<CompanionPresence>) { self.host.guest_companions(out); }
    fn active_crafts(&self, out: &mut Vec<DrivenCraft>) { self.host.guest_crafts(out); }
    fn blend_companions(&mut self, subtick_secs: f32) { self.host.blend_companions(subtick_secs); }
    fn portal_ticket(&self) -> Option<String> { Some(self.host.ticket().encode()) }
    fn portal_phrase(&self) -> Option<String> { Some(self.host.code().encode()) }
    fn punch_nat_peer(&mut self, peer: SocketAddr) -> bool {
        self.host.punch_nat_peer(peer);
        true
    }
    fn pump_portal(&mut self, dt: f32) -> bool {
        self.host.pump_network(dt) || self.host.world().pending_slices()
    }
    fn utter_nearby(&mut self, text: &str) { self.host.utter_host_nearby(text); }
    fn drain_utterances(&mut self, out: &mut Vec<world::ProximityUtterance>) { self.host.drain_host_utterances(out); }
    fn commit_local_survivor(&mut self, locus: world::SurvivorLocus, manifest: world::SatchelManifest) {
        self.host.note_host_survivor(locus, manifest);
    }
    fn seal_local_survivor(&mut self, locus: world::SurvivorLocus, manifest: world::SatchelManifest) {
        self.host.seal_host_survivor(locus, manifest);
    }
}

impl PlanetaryWorld for HostedPlanet {
    fn constrain_to_surface(&self, position: Vec3, player_height: f32) -> Vec3 { self.host.constrain_with_crafts(position, player_height) }
    fn surface_contact(&self, probe: Vec3, clearance: f32) -> world::SurfaceContact { self.host.world().surface_contact(probe, clearance) }
    fn canopy_drag(&self, position: Vec3) -> f32 { self.host.world().canopy_drag(position) }
    fn placed_camera_tripod(&self) -> Option<(Vec3, Vec3, Vec3)> { self.host.world().placed_camera_tripod() }
    fn collect_medium_sites(&self, medium: world::BlockMedium, out: &mut Vec<(Vec3, Vec3)>) {
        self.host.world().collect_medium_sites(medium, out);
    }
    fn collect_offworld_medium_sites(&self, medium: world::BlockMedium, out: &mut Vec<(world::BodyId, Vec3, Vec3)>) {
        self.host.world().collect_offworld_medium_sites(medium, out);
    }
    fn assigned_survivor(&self) -> Option<world::SurvivorWelcome> { self.host.host_welcome() }
    fn step_surface(&mut self, dt: f32) -> bool {
        let regrown = self.host.step_active_surface(dt);
        let net_changed = self.host.pump_network(dt);
        regrown || net_changed || self.host.world().pending_slices()
    }
    fn step_active_zones(&mut self, dt: f32, _earth_zone_mask: u8, _active_bodies: &[world::BodyId]) -> bool {
        self.step_surface(dt)
    }
    fn step_local_flora(&mut self, dt: f32) -> bool { self.host.step_active_surface(dt) }
    fn lethal_at(&self, position: Vec3) -> bool { self.host.world().lethal_at(position) }
    fn opaque_at(&self, position: Vec3) -> bool { self.host.world().opaque_at(position) }
    fn scan_opaque_column(&self, base: Vec3, up_step: Vec3, overhead_probes: usize, out_solid: &mut [bool]) -> bool {
        self.host.world().scan_opaque_column(base, up_step, overhead_probes, out_solid)
    }
    fn confine_beneath_crust(&self, position: Vec3) -> Vec3 { self.host.world().confine_beneath_crust(position) }
    fn local_body_point(&self, position: Vec3) -> Vec3 { self.host.world().local_body_point(position) }
    fn celestial_atlas(&self) -> world::CelestialAtlas { self.host.world().celestial_atlas() }
    fn cosmic_frame(&self) -> world::CosmicFrame { self.host.world().cosmic_frame() }
    fn align_epoch(&mut self, epoch_secs: f64) { self.host.align_epoch(epoch_secs); }
    fn anchor_to_frame(&mut self, frame: world::CosmicFrame, local_pos: Vec3) {
        self.host.anchor_to_frame(frame, local_pos);
    }
    fn reconcile_cosmic_frame(&mut self, local_pos: Vec3, local_vel: Vec3) -> Option<world::FrameHandoff> {
        self.host.reconcile_cosmic_frame(local_pos, local_vel)
    }
}

impl WorldEarthworks for HostedPlanet {
    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> { self.host.with_chronicled(|w| w.harvest_surface(eye, direction)) }
    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> { self.host.with_chronicled(|w| w.loosen_surface(eye, direction, stage)) }
    fn surface_yields_to(&self, eye: Vec3, direction: Vec3, edge: MiningEdge) -> bool { self.host.world().surface_yields_to(eye, direction, edge) }
    fn aimed_surface_medium(&self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> { self.host.world().aimed_surface_medium(eye, direction) }
    fn aimed_surface_face(&self, eye: Vec3, direction: Vec3) -> Option<world::AimedFace> { self.host.world().aimed_surface_face(eye, direction) }
    fn aimed_surface_coat(&self, eye: Vec3, direction: Vec3) -> Option<world::SurfaceCoat> { self.host.world().aimed_surface_coat(eye, direction) }
    fn aimed_surface_integrity(&self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> { self.host.world().aimed_surface_integrity(eye, direction) }
    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome { self.host.with_chronicled(|w| w.strike_timber(eye, direction)) }
    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind { self.host.with_chronicled(|w| w.forage_surface(eye, direction)) }
    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool { self.host.with_chronicled(|w| w.cast_surface_find(eye, direction, find)) }
    fn place_molded_surface_block(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> bool {
        self.host.with_chronicled(|w| w.place_molded_surface_block(eye, direction, avatar_pos, mold))
    }
    fn place_scaled_surface_module(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, spec: world::ModuleSpec) -> bool {
        self.host.with_chronicled(|w| w.place_scaled_surface_module(eye, direction, avatar_pos, spec))
    }
    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: world::SurfaceCoat) -> bool {
        self.host.with_chronicled(|w| w.coat_surface(eye, direction, coat))
    }
    fn weld_frame(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.host.with_chronicled(|w| w.weld_frame(eye, direction))
    }
    fn damage_hull(&mut self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> {
        self.host.with_chronicled(|w| w.damage_hull(eye, direction))
    }
    fn inscribe_display(&mut self, probe: Vec3, anchor: world::SignAnchor, inscription: world::SignInscription) -> bool {
        self.host.with_chronicled(|w| w.inscribe_display(probe, anchor, inscription))
    }
    fn apply_signal_at(&mut self, world_pos: Vec3, command: world::SignalCommand) -> Option<bool> {
        self.host.with_chronicled(|w| w.apply_signal_at(world_pos, command))
    }
    fn adjust_rig(&mut self, eye: Vec3, direction: Vec3, delta_steps: i32, rotate_quarter: bool) -> bool {
        self.host.with_chronicled(|w| w.adjust_rig(eye, direction, delta_steps, rotate_quarter))
    }
    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool { self.host.with_chronicled(|w| w.lower_rig(eye, direction)) }
    fn query_crane_mooring(&self, order: world::CraneDockQueryOrder) -> world::CraneDockQueryReply {
        self.host.world().query_crane_mooring(order)
    }
    fn enact_crane_mooring(&mut self, order: world::CraneDockOrder<'_>) -> world::CraneDockResult {
        self.host.with_chronicled(|w| w.enact_crane_mooring(order))
    }
    fn build_rig_blueprint(&mut self, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> bool {
        self.host.with_chronicled(|w| w.build_rig_blueprint(eye, direction, blueprint))
    }
    fn board_vehicle(&mut self, eye: Vec3, direction: Vec3, holding_block: bool) -> Option<VehicleAssembly> {
        if holding_block {
            self.host.with_chronicled(|w| w.board_vehicle(eye, direction, true))
        } else {
            self.host.world_mut().board_vehicle(eye, direction, false)
        }
    }
    fn board_craft_by_id(&mut self, craft: world::CraftIdentity, near: Vec3) -> Option<VehicleAssembly> {
        self.host.with_chronicled(|w| w.board_craft_by_id(craft, near))
    }
    fn park_vehicle(&mut self, assembly: VehicleAssembly) -> bool { self.host.with_chronicled(|w| w.park_vehicle(assembly)) }
    fn park_moving_vehicle(
        &mut self,
        assembly: VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        proper_accel: Vec3,
    ) -> bool {
        self.host.with_chronicled(|w| w.park_moving_vehicle(assembly, linear_vel, angular_vel, proper_accel))
    }
    fn disclose_stratum(&mut self, face_index: usize, stratum: ExposedStratum) { self.host.world_mut().disclose_stratum(face_index, stratum); }
    fn offworld_frame(&self, probe: Vec3) -> Option<(world::BodyId, Vec3)> { self.host.world().offworld_frame(probe) }
    fn body_center(&self, body: world::BodyId) -> Option<Vec3> { self.host.world().body_center(body) }
    fn harvest_offworld(&mut self, body: world::BodyId, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.host.with_chronicled(|w| w.harvest_offworld(body, eye, direction))
    }
    fn enact_offworld(&mut self, body: world::BodyId, fact: &world::WorldFact) -> bool {
        self.host.with_chronicled(|w| w.enact_offworld(body, fact))
    }
    fn capture_sector_snapshot(&self, face: u8, gsu: i32, gsv: i32) -> world::SectorSnapshot {
        self.host.world().capture_sector_snapshot(face, gsu, gsv)
    }
    fn apply_sector_snapshot(&mut self, snapshot: &world::SectorSnapshot) -> bool {
        self.host.world_mut().apply_sector_snapshot(snapshot)
    }
    fn collect_sector_snapshots(&self, out: &mut Vec<world::SectorSnapshot>) {
        self.host.world().collect_sector_snapshots(out);
    }
    fn capture_offworld_snapshot(&mut self, body: world::BodyId, face: u8, gsu: i32, gsv: i32) -> world::SectorSnapshot {
        self.host.world_mut().capture_offworld_snapshot(body, face, gsu, gsv)
    }
    fn collect_offworld_snapshots(&mut self, out: &mut Vec<(world::BodyId, world::SectorSnapshot)>) {
        self.host.world_mut().collect_offworld_snapshots(out);
    }
}
