use std::net::SocketAddr;
use glam::Vec3;
use crate::{
    AimedFace, BlockMedium, BlockMold, CelestialAtlas, CleaveOutcome, CompanionPresence, CraftBlueprint,
    CraftIdentity, CraftPose, DeckFrame, DrivenCraft, ExposedStratum, GravityField, MeadowRing,
    MeshTarget, MiningEdge, PilotCraft, PlannedMount, ProximityUtterance, SightCone, SurfaceContact,
    SurfaceFind, VehicleAssembly, VesselSink,
};

/// Focused surface earthworks, harvesting, building, and vehicle docking contract.
pub trait WorldEarthworks {
    fn excavate_surface(&mut self, eye: Vec3, direction: Vec3) -> bool {
        self.harvest_surface(eye, direction).is_some()
    }
    fn harvest_surface(&mut self, _eye: Vec3, _direction: Vec3) -> Option<BlockMedium> { None }
    fn loosen_surface(&mut self, _eye: Vec3, _direction: Vec3, _stage: u8) -> Option<BlockMedium> { None }
    fn surface_yields_to(&self, _eye: Vec3, _direction: Vec3, _edge: MiningEdge) -> bool { true }
    fn aimed_surface_medium(&self, _eye: Vec3, _direction: Vec3) -> Option<BlockMedium> { None }
    fn aimed_surface_face(&self, _eye: Vec3, _direction: Vec3) -> Option<AimedFace> { None }
    fn aimed_surface_coat(&self, _eye: Vec3, _direction: Vec3) -> Option<crate::SurfaceCoat> { None }
    fn aimed_surface_integrity(&self, _eye: Vec3, _direction: Vec3) -> Option<crate::HullIntegrity> { None }
    fn strike_timber(&mut self, _eye: Vec3, _direction: Vec3) -> CleaveOutcome { CleaveOutcome::Missed }
    fn forage_surface(&mut self, _eye: Vec3, _direction: Vec3) -> SurfaceFind { SurfaceFind::EmptyHanded }
    fn cast_surface_find(&mut self, _eye: Vec3, _direction: Vec3, _find: SurfaceFind) -> bool { false }
    fn place_molded_surface_block(&mut self, _eye: Vec3, _direction: Vec3, _avatar_pos: Vec3, _mold: BlockMold) -> bool { false }
    fn place_scaled_surface_module(&mut self, _eye: Vec3, _direction: Vec3, _avatar_pos: Vec3, _spec: crate::ModuleSpec) -> bool { false }
    fn coat_surface(&mut self, _eye: Vec3, _direction: Vec3, _coat: crate::SurfaceCoat) -> bool { false }
    fn weld_frame(&mut self, _eye: Vec3, _direction: Vec3) -> Option<BlockMedium> { None }
    fn damage_hull(&mut self, _eye: Vec3, _direction: Vec3) -> Option<crate::HullIntegrity> { None }
    fn inscribe_display(&mut self, _probe: Vec3, _anchor: crate::SignAnchor, _inscription: crate::SignInscription) -> bool { false }
    fn apply_signal_at(&mut self, _world_pos: Vec3, _command: crate::SignalCommand) -> Option<bool> { None }
    fn adjust_rig(&mut self, _eye: Vec3, _direction: Vec3, _delta_steps: i32, _rotate_quarter: bool) -> bool { false }
    fn settle_rigs(&mut self) {}
    fn lower_rig(&mut self, _eye: Vec3, _direction: Vec3) -> bool { false }
    fn query_crane_mooring(&self, _order: crate::CraneDockQueryOrder) -> crate::CraneDockQueryReply {
        crate::CraneDockQueryReply::Absent
    }
    fn enact_crane_mooring(&mut self, _order: crate::CraneDockOrder<'_>) -> crate::CraneDockResult {
        crate::CraneDockResult::Unchanged
    }
    fn aimed_rig_control(&self, eye: Vec3, direction: Vec3) -> Option<crate::DeskControlCue> {
        match self.query_crane_mooring(crate::CraneDockQueryOrder::AimedControl(eye, direction)) {
            crate::CraneDockQueryReply::Control(cue, _) => Some(cue),
            _ => None,
        }
    }
    fn nearby_vacant_crane(&self, craft_origin: Vec3) -> Option<f32> {
        match self.query_crane_mooring(crate::CraneDockQueryOrder::NearbyVacant(craft_origin)) {
            crate::CraneDockQueryReply::VacantRange(dist) => Some(dist),
            _ => None,
        }
    }
    fn toggle_rig_clamp(&mut self, eye: Vec3, direction: Vec3) -> crate::RigClampOutcome {
        match self.enact_crane_mooring(crate::CraneDockOrder::ToggleClamp(eye, direction)) {
            crate::CraneDockResult::Toggled(outcome, _) => outcome,
            _ => crate::RigClampOutcome::Unchanged,
        }
    }
    fn undock_crane_craft(&mut self, mast_world: Vec3) -> Option<VehicleAssembly> {
        match self.enact_crane_mooring(crate::CraneDockOrder::UndockAtMast(mast_world)) {
            crate::CraneDockResult::Undocked(assembly, _) => Some(assembly),
            _ => None,
        }
    }
    fn dock_craft_to_rig(&mut self, assembly: &VehicleAssembly) -> Option<VehicleAssembly> {
        match self.enact_crane_mooring(crate::CraneDockOrder::DockAssembly(assembly)) {
            crate::CraneDockResult::Docked(clamped, _, _) => Some(clamped),
            _ => None,
        }
    }
    fn dock_craft_by_id_to_rig(
        &mut self,
        craft: CraftIdentity,
        rig_origin: Vec3,
        fallback: Option<&CraftBlueprint>,
    ) -> bool {
        matches!(
            self.enact_crane_mooring(crate::CraneDockOrder::DockById(craft, rig_origin, fallback)),
            crate::CraneDockResult::DockedCell(_)
        )
    }
    fn board_vehicle(&mut self, _eye: Vec3, _direction: Vec3, _holding_block: bool) -> Option<VehicleAssembly> { None }
    fn board_craft_by_id(&mut self, _craft: CraftIdentity, _near: Vec3) -> Option<VehicleAssembly> { None }
    fn park_vehicle(&mut self, _assembly: VehicleAssembly) -> bool { false }
    fn park_moving_vehicle(
        &mut self,
        assembly: VehicleAssembly,
        _linear_vel: Vec3,
        _angular_vel: Vec3,
        _proper_accel: Vec3,
    ) -> bool {
        self.park_vehicle(assembly)
    }
    fn build_rig_blueprint(&mut self, _eye: Vec3, _direction: Vec3, _blueprint: &CraftBlueprint) -> bool { false }
    fn register_craft_blueprint(&mut self, _blueprint: CraftBlueprint) -> bool { false }
    fn claim_vehicle_helm(&mut self, _craft: CraftIdentity, _pilot_slot: u32, eye: Vec3, direction: Vec3) -> bool {
        self.board_vehicle(eye, direction, true).is_some()
    }
    fn park_craft_by_id(&mut self, _craft: CraftIdentity, _pose: CraftPose) -> bool { false }
    fn park_body_state(&mut self, craft: CraftIdentity, motion: crate::BodyMotion) -> bool {
        self.park_craft_by_id(craft, motion.pose())
    }
    fn disclose_stratum(&mut self, _face_index: usize, _stratum: ExposedStratum) {}
    fn offworld_frame(&self, _probe: Vec3) -> Option<(crate::BodyId, Vec3)> { None }
    fn body_center(&self, _body: crate::BodyId) -> Option<Vec3> { None }
    fn harvest_offworld(&mut self, body: crate::BodyId, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.enact_offworld(body, &crate::WorldFact::Harvested { eye, direction })
            .then_some(BlockMedium::TurfEarth)
    }
    fn enact_offworld(&mut self, _body: crate::BodyId, fact: &crate::WorldFact) -> bool {
        fact.enact_on(self)
    }
    fn capture_sector_snapshot(&self, face: u8, gsu: i32, gsv: i32) -> crate::SectorSnapshot {
        crate::SectorSnapshot::new(face, (gsu, gsv), 0, crate::SectorColumnState::untouched())
    }
    fn apply_sector_snapshot(&mut self, _snapshot: &crate::SectorSnapshot) -> bool {
        false
    }
    fn collect_sector_snapshots(&self, _out: &mut Vec<crate::SectorSnapshot>) {}
    fn capture_offworld_snapshot(
        &mut self,
        _body: crate::BodyId,
        face: u8,
        gsu: i32,
        gsv: i32,
    ) -> crate::SectorSnapshot {
        crate::SectorSnapshot::new(face, (gsu, gsv), 0, crate::SectorColumnState::untouched())
    }
    fn collect_offworld_snapshots(&mut self, _out: &mut Vec<(crate::BodyId, crate::SectorSnapshot)>) {}
}

/// Focused planetary terrain, `16×16` sector grid, and toroidal `MeadowRing` mesh-streaming contract.
pub trait TerrainMesh {
    fn emit_surface(&self, target: &mut dyn MeshTarget);
    fn face_count(&self) -> usize { 1 }
    fn emit_face(&self, _index: usize, target: &mut dyn MeshTarget) { self.emit_surface(target); }
    fn emit_modified_face(&self, target: &mut dyn MeshTarget) -> usize {
        self.emit_surface(target);
        0
    }
    fn pending_slices(&self) -> bool { false }
    fn drain_modified_slice(&mut self, _target: &mut dyn MeshTarget) -> Option<usize> { None }
    fn face_patch_count(&self, _slice: usize) -> usize { 0 }
    fn emit_face_patch(&self, _slice: usize, _patch_slot: usize, _target: &mut dyn MeshTarget) {}
    fn drain_modified_patch(&mut self, _target: &mut dyn MeshTarget) -> Option<(usize, usize)> { None }
    fn drain_stale_meadow_patch(&self, _center: Vec3, _ring: &mut MeadowRing, _target: &mut dyn MeshTarget) -> Option<usize> { None }
    fn emit_meadow_around(&self, _center: Vec3, _view_dir: Vec3, _target: &mut dyn MeshTarget) {}
    fn emit_cosmic_field(&self, _cone: SightCone, _target: &mut dyn MeshTarget) {}
    fn visible_slice_mask(&self, _position: Vec3) -> u32 { u32::MAX }
    fn drain_disclosures(&mut self, _out: &mut Vec<(u8, ExposedStratum)>) {}
    fn allocated_brick_bytes(&self) -> usize { 0 }
}

/// Focused ship-local & orbital vessel physics contract (deck footing, capsule collision, docking).
pub trait VesselPhysics {
    fn sample_deck_frame(&self, _position: Vec3, _player_height: f32) -> Option<DeckFrame> { None }
    fn resolve_deck_dynamics(&self, _craft: CraftIdentity) -> Option<(CraftPose, crate::DeckDynamics, Vec3)> { None }
    fn resolve_nested_berth(&self, berth: crate::VesselBerth) -> crate::VesselBerth { berth }
    fn couple_docking_rings(&mut self) -> bool { false }
    fn undock_craft(&mut self, _craft: CraftIdentity) -> bool { false }
    fn deck_floor_y(&self, _craft: CraftIdentity, _local_pos: Vec3, _player_height: f32) -> Option<f32> { None }
    fn resolve_craft_capsule_local(&self, _craft: CraftIdentity, _a: Vec3, _b: Vec3, _radius: f32) -> Vec3 { Vec3::ZERO }
    fn hull_velocity_at(&self, _world_point: Vec3) -> Option<Vec3> { None }
    fn open_hatch_up_near(&self, _world_point: Vec3) -> Option<Vec3> { None }
    fn resolve_hull_capsule(&self, _a: Vec3, _b: Vec3, _radius: f32) -> Vec3 { Vec3::ZERO }
    fn nearby_boarding_gate(&self, _craft_origin: Vec3) -> Option<(u8, f32)> { None }
    fn dock_craft_to_boarding_gate(&mut self, _assembly: &VehicleAssembly) -> Option<VehicleAssembly> { None }
}

/// Focused vehicle presentation, passenger seating, and blueprint/mount planning contract.
pub trait VesselDeck {
    fn board_passenger_seat(&self, _eye: Vec3, _direction: Vec3) -> Option<(CraftIdentity, Vec3, (Vec3, Vec3, Vec3))> { None }
    fn passenger_seat_frame(&self, _craft: CraftIdentity, _local_seat: Vec3) -> Option<(Vec3, Vec3, Vec3)> { None }
    fn helm_revoked(&mut self, _craft: CraftIdentity) -> bool { false }
    fn emit_active_crafts(&self, _target: &mut dyn MeshTarget) {}
    fn present_vessels(&self, _sink: &mut dyn VesselSink) {}
    fn present_vessels_near(&self, _center: Vec3, _radius: f32, sink: &mut dyn VesselSink) {
        self.present_vessels(sink);
    }
    fn plan_molded_block(&self, _eye: Vec3, _direction: Vec3, _avatar_pos: Vec3, _mold: BlockMold) -> Option<PlannedMount> { None }
    fn capture_vehicle_blueprint(&self, _eye: Vec3, _direction: Vec3) -> Option<CraftBlueprint> { None }
    fn aimed_empty_rig(&self, _eye: Vec3, _direction: Vec3, _avatar_pos: Vec3) -> bool { false }
    fn collect_crane_terminals(&self, _eye: Vec3, _dir: Vec3, _out: &mut Vec<crate::CraneTerminal>) {}
    fn collect_wall_displays(&self, _center: Vec3, _radius: f32, _out: &mut Vec<crate::WallDisplayBoard>) {}
    fn display_inscription(&self, _anchor: crate::SignAnchor) -> crate::SignInscription {
        crate::SignInscription::blank()
    }
}

/// Focused multiplayer companion presence, active fleet, and P2P portal session contract.
pub trait CompanionPortal {
    fn sync_presence(&mut self, _presence: CompanionPresence) {}
    fn sync_berth_presence(&mut self, presence: CompanionPresence, _berth: crate::VesselBerth) {
        self.sync_presence(presence);
    }
    fn sync_pilot_craft(&mut self, _craft: PilotCraft) {}
    fn sync_sky_watch(&mut self, _active: bool) {}
    fn active_companions(&self, _out: &mut Vec<CompanionPresence>) {}
    fn active_crafts(&self, _out: &mut Vec<DrivenCraft>) {}
    fn blend_companions(&mut self, _subtick_secs: f32) {}
    fn portal_ticket(&self) -> Option<String> { None }
    fn portal_phrase(&self) -> Option<String> { None }
    fn punch_nat_peer(&mut self, _peer: SocketAddr) -> bool { false }
    fn pump_portal(&mut self, _dt: f32) -> bool { false }
    fn utter_nearby(&mut self, _text: &str) {}
    fn drain_utterances(&mut self, _out: &mut Vec<ProximityUtterance>) {}
    fn note_crafted_recipe(&mut self, _recipe_index: u8) {}
    fn note_consumed_provision(&mut self, _relic_code: u8) {}
    fn commit_local_survivor(&mut self, _locus: crate::SurvivorLocus, _manifest: crate::SatchelManifest) {}
    fn seal_local_survivor(&mut self, _locus: crate::SurvivorLocus, _manifest: crate::SatchelManifest) {}
}

/// Composite planetary body interface uniting physical relief with segregated mesh, vessel, and portal contracts.
pub trait PlanetaryWorld:
    GravityField + WorldEarthworks + TerrainMesh + VesselPhysics + VesselDeck + CompanionPortal + Send
{
    fn constrain_to_surface(&self, position: Vec3, player_height: f32) -> Vec3;
    fn surface_contact(&self, probe: Vec3, clearance: f32) -> SurfaceContact {
        SurfaceContact::SolidCrust {
            ground: self.constrain_to_surface(probe, clearance),
            normal: self.surface_up_at(probe),
        }
    }
    fn canopy_drag(&self, _position: Vec3) -> f32 { 0.0 }
    fn placed_camera_tripod(&self) -> Option<(Vec3, Vec3, Vec3)> { None }
    fn collect_medium_sites(&self, _medium: BlockMedium, _out: &mut Vec<(Vec3, Vec3)>) {}
    fn collect_offworld_medium_sites(&self, _medium: BlockMedium, _out: &mut Vec<(crate::BodyId, Vec3, Vec3)>) {}
    fn collect_spawn_points(&self, out: &mut Vec<Vec3>) {
        let mut sites = Vec::new();
        self.collect_medium_sites(BlockMedium::SpawnStone, &mut sites);
        out.extend(sites.into_iter().map(|(p, _)| p));
    }
    fn collect_optical_beacons(&self, out: &mut Vec<(Vec3, Vec3)>) {
        self.collect_medium_sites(BlockMedium::LaserBeacon, out);
    }
    fn assigned_spawn_point(&self) -> Option<Vec3> {
        use crate::arrival_sites::{ArrivalSites, PrioritizedArrivalSites};
        let mut sites = Vec::new();
        PrioritizedArrivalSites::sanctuary().collect_sites(self, &mut sites);
        sites.into_iter().next().map(|(p, n)| p + n)
    }
    fn assigned_survivor(&self) -> Option<crate::SurvivorWelcome> { None }
    fn anchor_to_frame(&mut self, _frame: crate::CosmicFrame, _local_pos: Vec3) {}
    fn step_surface(&mut self, _dt: f32) -> bool { false }
    fn step_active_zones(
        &mut self,
        dt: f32,
        _earth_zone_mask: u8,
        _active_bodies: &[crate::BodyId],
    ) -> bool {
        self.step_surface(dt)
    }
    fn step_local_flora(&mut self, dt: f32) -> bool { self.step_surface(dt) }
    fn lethal_at(&self, _position: Vec3) -> bool { false }
    fn opaque_at(&self, _position: Vec3) -> bool { false }
    fn scan_opaque_column(&self, base: Vec3, up_step: Vec3, overhead_probes: usize, out_solid: &mut [bool]) -> bool {
        for (step, slot) in out_solid.iter_mut().enumerate() {
            *slot = self.opaque_at(base + up_step * (step as f32));
        }
        if out_solid.last().copied().unwrap_or(false) {
            return false;
        }
        let top_step = out_solid.len();
        for probe in 0..overhead_probes {
            if self.opaque_at(base + up_step * ((top_step + probe) as f32)) {
                return false;
            }
        }
        true
    }
    fn vacuum_medium_at(&self, probe: Vec3) -> bool {
        if matches!(self.surface_contact(probe, 0.0), SurfaceContact::Vacuum) {
            return true;
        }
        if let Some((body, _)) = self.offworld_frame(probe) {
            return !body.atmospheric_sound();
        }
        !self.cosmic_frame().atmospheric_sound()
    }
    fn confine_beneath_crust(&self, position: Vec3) -> Vec3 { position }
    fn local_body_point(&self, position: Vec3) -> Vec3 { position }
    fn celestial_atlas(&self) -> CelestialAtlas { CelestialAtlas::solitary(16.0) }
    fn cosmic_frame(&self) -> crate::CosmicFrame { crate::CosmicFrame::earth() }
    fn align_epoch(&mut self, _epoch_secs: f64) {}
    fn reconcile_cosmic_frame(&mut self, _local_pos: Vec3, _local_vel: Vec3) -> Option<crate::FrameHandoff> {
        None
    }
}
