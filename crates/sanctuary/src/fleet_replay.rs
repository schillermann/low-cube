use glam::Vec3;
use world::{
    AimedFace, BlockMedium, BlockMold, BodyId, CleaveOutcome, CraftBlueprint, CraftIdentity,
    CraftPose, ExposedStratum, MiningEdge, ModuleSpec, PlanetaryWorld, SectorSnapshot,
    SignalCommand, SurfaceCoat, SurfaceFind, VehicleAssembly, WorldEarthworks, WorldFact,
};
use crate::fleet_ledger::FleetLedger;

/// `WorldEarthworks` decorator uniting `PlanetaryWorld` and `FleetLedger` during cold-boot WAL replay (`2` fields).
pub(crate) struct FleetReplayWorld<'a> {
    origin: &'a mut dyn PlanetaryWorld,
    fleet: &'a mut FleetLedger,
}

impl<'a> FleetReplayWorld<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) fn new(origin: &'a mut dyn PlanetaryWorld, fleet: &'a mut FleetLedger) -> Self {
        Self { origin, fleet }
    }
}

impl WorldEarthworks for FleetReplayWorld<'_> {
    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.origin.harvest_surface(eye, direction)
    }

    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> {
        self.origin.loosen_surface(eye, direction, stage)
    }

    fn surface_yields_to(&self, eye: Vec3, direction: Vec3, edge: MiningEdge) -> bool {
        self.origin.surface_yields_to(eye, direction, edge)
    }

    fn aimed_surface_medium(&self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.origin.aimed_surface_medium(eye, direction)
    }

    fn aimed_surface_face(&self, eye: Vec3, direction: Vec3) -> Option<AimedFace> {
        self.origin.aimed_surface_face(eye, direction)
    }

    fn aimed_surface_coat(&self, eye: Vec3, direction: Vec3) -> Option<SurfaceCoat> {
        self.origin.aimed_surface_coat(eye, direction)
    }

    fn aimed_surface_integrity(&self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> {
        self.origin.aimed_surface_integrity(eye, direction)
    }

    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome {
        self.origin.strike_timber(eye, direction)
    }

    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind {
        self.origin.forage_surface(eye, direction)
    }

    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool {
        self.origin.cast_surface_find(eye, direction, find)
    }

    fn place_molded_surface_block(
        &mut self,
        eye: Vec3,
        direction: Vec3,
        avatar_pos: Vec3,
        mold: BlockMold,
    ) -> bool {
        self.origin.place_molded_surface_block(eye, direction, avatar_pos, mold)
    }

    fn place_scaled_surface_module(
        &mut self,
        eye: Vec3,
        direction: Vec3,
        avatar_pos: Vec3,
        spec: ModuleSpec,
    ) -> bool {
        self.origin.place_scaled_surface_module(eye, direction, avatar_pos, spec)
    }

    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: SurfaceCoat) -> bool {
        self.origin.coat_surface(eye, direction, coat)
    }

    fn weld_frame(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.origin.weld_frame(eye, direction)
    }

    fn damage_hull(&mut self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> {
        self.origin.damage_hull(eye, direction)
    }

    fn inscribe_display(
        &mut self,
        probe: Vec3,
        anchor: world::SignAnchor,
        inscription: world::SignInscription,
    ) -> bool {
        self.origin.inscribe_display(probe, anchor, inscription)
    }

    fn apply_signal_at(&mut self, world_pos: Vec3, command: SignalCommand) -> Option<bool> {
        self.origin.apply_signal_at(world_pos, command)
    }

    fn adjust_rig(&mut self, eye: Vec3, direction: Vec3, delta_steps: i32, rotate_quarter: bool) -> bool {
        let ok = self.origin.adjust_rig(eye, direction, delta_steps, rotate_quarter);
        if ok {
            self.origin.settle_rigs();
        }
        ok
    }

    fn settle_rigs(&mut self) {
        self.origin.settle_rigs();
    }

    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool {
        self.origin.lower_rig(eye, direction)
    }

    fn query_crane_mooring(&self, order: world::CraneDockQueryOrder) -> world::CraneDockQueryReply {
        self.origin.query_crane_mooring(order)
    }

    fn enact_crane_mooring(&mut self, order: world::CraneDockOrder<'_>) -> world::CraneDockResult {
        if let world::CraneDockOrder::DockById(craft, rig_origin, fallback) = order {
            let bp = fallback.or_else(|| self.fleet.blueprint_of(craft)).cloned();
            let res = self.origin.enact_crane_mooring(world::CraneDockOrder::DockById(
                craft,
                rig_origin,
                bp.as_ref(),
            ));
            if matches!(res, world::CraneDockResult::DockedCell(_)) {
                self.fleet.force_release(craft);
            }
            return res;
        }
        self.origin.enact_crane_mooring(order)
    }

    fn board_vehicle(&mut self, eye: Vec3, direction: Vec3, holding_block: bool) -> Option<VehicleAssembly> {
        self.origin.board_vehicle(eye, direction, holding_block)
    }

    fn board_craft_by_id(&mut self, craft: CraftIdentity, near: Vec3) -> Option<VehicleAssembly> {
        self.origin.board_craft_by_id(craft, near)
    }

    fn park_vehicle(&mut self, assembly: VehicleAssembly) -> bool {
        self.origin.park_vehicle(assembly)
    }

    fn park_moving_vehicle(
        &mut self,
        assembly: VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        proper_accel: Vec3,
    ) -> bool {
        self.origin.park_moving_vehicle(assembly, linear_vel, angular_vel, proper_accel)
    }

    fn build_rig_blueprint(&mut self, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> bool {
        self.origin.build_rig_blueprint(eye, direction, blueprint)
    }

    fn register_craft_blueprint(&mut self, blueprint: CraftBlueprint) -> bool {
        self.fleet.register_blueprint(blueprint)
    }

    fn claim_vehicle_helm(&mut self, craft: CraftIdentity, _pilot_slot: u32, eye: Vec3, direction: Vec3) -> bool {
        if let Some(assembly) = self.origin.board_craft_by_id(craft, eye) {
            return assembly
                .clamped_mast()
                .map_or(true, |mast| self.origin.undock_crane_craft(mast).is_some());
        }
        let Some(assembly) = self.origin.board_vehicle(eye, direction, true) else {
            return false;
        };
        if let Some(mast) = assembly.clamped_mast() {
            return self.origin.undock_crane_craft(mast).is_some();
        }
        true
    }

    fn park_craft_by_id(&mut self, craft: CraftIdentity, pose: CraftPose) -> bool {
        self.fleet.park_by_id(craft, pose, self.origin)
    }

    fn park_body_state(&mut self, craft: CraftIdentity, motion: world::BodyMotion) -> bool {
        self.fleet.park_motion_by_id(craft, motion, self.origin)
    }

    fn disclose_stratum(&mut self, face_index: usize, stratum: ExposedStratum) {
        self.origin.disclose_stratum(face_index, stratum);
    }

    fn offworld_frame(&self, probe: Vec3) -> Option<(BodyId, Vec3)> {
        self.origin.offworld_frame(probe)
    }

    fn body_center(&self, body: BodyId) -> Option<Vec3> {
        self.origin.body_center(body)
    }

    fn enact_offworld(&mut self, body: BodyId, fact: &WorldFact) -> bool {
        match fact {
            WorldFact::CraftCommissioned { blueprint } => self.fleet.register_blueprint(blueprint.clone()),
            WorldFact::HelmReleased { craft, pose } => {
                let Some(center) = self.origin.body_center(body) else {
                    return false;
                };
                self.fleet.park_by_id(*craft, pose.with_origin(pose.origin() + center), self.origin)
            }
            WorldFact::GridBodyState { state } => {
                let Some(center) = self.origin.body_center(body) else {
                    return false;
                };
                let shifted = state.translated_by(center);
                self.fleet.park_motion_by_id(shifted.identity(), shifted.motion(), self.origin)
            }
            WorldFact::CraftDockedOnRig { craft, rig_origin } => {
                let Some(center) = self.origin.body_center(body) else {
                    return false;
                };
                self.dock_craft_by_id_to_rig(*craft, *rig_origin + center, None)
            }
            WorldFact::RigUndocked { mast_world, .. } => {
                let Some(center) = self.origin.body_center(body) else {
                    return false;
                };
                self.origin.undock_crane_craft(*mast_world + center).is_some()
            }
            _ => {
                let ok = self.origin.enact_offworld(body, fact);
                if ok && matches!(fact, WorldFact::RigAdjusted { .. }) {
                    self.origin.settle_rigs();
                }
                ok
            }
        }
    }

    fn capture_sector_snapshot(&self, face: u8, gsu: i32, gsv: i32) -> SectorSnapshot {
        self.origin.capture_sector_snapshot(face, gsu, gsv)
    }

    fn apply_sector_snapshot(&mut self, snapshot: &SectorSnapshot) -> bool {
        self.origin.apply_sector_snapshot(snapshot)
    }

    fn collect_sector_snapshots(&self, out: &mut Vec<SectorSnapshot>) {
        self.origin.collect_sector_snapshots(out);
    }

    fn capture_offworld_snapshot(&mut self, body: BodyId, face: u8, gsu: i32, gsv: i32) -> SectorSnapshot {
        self.origin.capture_offworld_snapshot(body, face, gsu, gsv)
    }

    fn collect_offworld_snapshots(&mut self, out: &mut Vec<(BodyId, SectorSnapshot)>) {
        self.origin.collect_offworld_snapshots(out);
    }
}
