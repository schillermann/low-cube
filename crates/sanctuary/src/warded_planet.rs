use glam::Vec3;
use world::{
    BlockMedium, BlockMold, BodyId, CleaveOutcome, CraftBlueprint, CraftIdentity, CraftPose,
    ExposedStratum, MiningEdge, ModuleSpec, SurfaceFind, WorldEarthworks, WorldFact,
};
use crate::fleet_ledger::FleetLedger;
use crate::ward::GuestWard;
use crate::warded_offworld::OffworldWard;

/// Authoritative `WorldEarthworks` decorator enforcing per-companion reach, cadence tokens, block credits, and helm locks.
pub struct WardedPlanet<'a> {
    origin: &'a mut dyn WorldEarthworks,
    ward: &'a mut GuestWard,
    fleet: &'a mut FleetLedger,
    slot: u32,
}

impl<'a> WardedPlanet<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        origin: &'a mut dyn WorldEarthworks,
        ward: &'a mut GuestWard,
        fleet: &'a mut FleetLedger,
        slot: u32,
    ) -> Self {
        Self { origin, ward, fleet, slot }
    }
}

impl WorldEarthworks for WardedPlanet<'_> {
    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> {
        if !self.ward.eye_within_reach(eye, direction) {
            return None;
        }
        self.origin.loosen_surface(eye, direction, stage.min(4))
    }

    fn surface_yields_to(&self, eye: Vec3, direction: Vec3, edge: MiningEdge) -> bool {
        self.origin.surface_yields_to(eye, direction, edge)
    }

    fn aimed_surface_medium(&self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.origin.aimed_surface_medium(eye, direction)
    }

    fn aimed_surface_face(&self, eye: Vec3, direction: Vec3) -> Option<world::AimedFace> {
        self.origin.aimed_surface_face(eye, direction)
    }

    fn aimed_surface_coat(&self, eye: Vec3, direction: Vec3) -> Option<world::SurfaceCoat> {
        self.origin.aimed_surface_coat(eye, direction)
    }

    fn aimed_surface_integrity(&self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> {
        self.origin.aimed_surface_integrity(eye, direction)
    }

    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        if !self.ward.eye_within_reach(eye, direction) || !self.ward.consume_harvest_token() {
            return None;
        }
        let was_frame = self.origin.aimed_surface_integrity(eye, direction).is_some_and(world::HullIntegrity::frame);
        let medium = self.origin.harvest_surface(eye, direction)?;
        if !was_frame {
            self.ward.credit_blocks(1);
            self.ward.manifest_mut().credit_medium(medium);
        }
        Some(medium)
    }

    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome {
        if !self.ward.eye_within_reach(eye, direction) {
            return CleaveOutcome::Missed;
        }
        let outcome = self.origin.strike_timber(eye, direction);
        if outcome.felled() {
            self.ward.credit_blocks(8);
            self.ward.manifest_mut().credit_timber_felled();
        }
        outcome
    }

    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind {
        if !self.ward.eye_within_reach(eye, direction) {
            return SurfaceFind::EmptyHanded;
        }
        let find = self.origin.forage_surface(eye, direction);
        if find.gathered() {
            self.ward.credit_blocks(4);
            self.ward.manifest_mut().credit_find(find);
        }
        find
    }

    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool {
        if !find.gathered() || !self.ward.eye_within_reach(eye, direction) || !self.ward.spend_block() {
            return false;
        }
        if self.origin.cast_surface_find(eye, direction, find) {
            self.ward.manifest_mut().deduct_find_if_present(find);
            return true;
        }
        self.ward.credit_blocks(1);
        false
    }

    fn place_molded_surface_block(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> bool {
        if !self.ward.eye_within_reach(eye, direction) {
            return false;
        }
        let free_frame = mold.integrity().frame();
        let residue = mold.medium().flight_residue() && self.ward.piloting_craft();
        if !free_frame && !residue && !self.ward.spend_block() {
            return false;
        }
        if self.origin.place_molded_surface_block(eye, direction, avatar_pos, mold) {
            if !free_frame && !residue {
                self.ward.manifest_mut().deduct_medium_if_present(mold.medium());
            }
            return true;
        }
        if !free_frame && !residue {
            self.ward.credit_blocks(1);
        }
        false
    }

    fn place_scaled_surface_module(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, spec: ModuleSpec) -> bool {
        if !self.ward.eye_within_reach(eye, direction) || !self.ward.spend_block() {
            return false;
        }
        if self.origin.place_scaled_surface_module(eye, direction, avatar_pos, spec) {
            self.ward.manifest_mut().deduct_medium_if_present(spec.medium());
            return true;
        }
        self.ward.credit_blocks(1);
        false
    }

    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: world::SurfaceCoat) -> bool {
        self.ward.eye_within_reach(eye, direction) && self.origin.coat_surface(eye, direction, coat)
    }

    fn weld_frame(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        if !self.ward.eye_within_reach(eye, direction) || !self.ward.spend_block() {
            return None;
        }
        let Some(med) = self.origin.weld_frame(eye, direction) else {
            self.ward.credit_blocks(1);
            return None;
        };
        self.ward.manifest_mut().deduct_medium_if_present(med);
        Some(med)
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

    fn apply_signal_at(&mut self, world_pos: Vec3, command: world::SignalCommand) -> Option<bool> {
        self.origin.apply_signal_at(world_pos, command)
    }

    fn adjust_rig(&mut self, eye: Vec3, direction: Vec3, delta_steps: i32, rotate_quarter: bool) -> bool {
        self.ward.eye_within_reach(eye, direction)
            && self.origin.adjust_rig(eye, direction, delta_steps.clamp(-1, 1), rotate_quarter)
    }

    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool {
        self.ward.eye_within_reach(eye, direction) && self.origin.lower_rig(eye, direction)
    }
    fn query_crane_mooring(&self, order: world::CraneDockQueryOrder) -> world::CraneDockQueryReply {
        self.origin.query_crane_mooring(order)
    }

    fn enact_crane_mooring(&mut self, order: world::CraneDockOrder<'_>) -> world::CraneDockResult {
        match order {
            world::CraneDockOrder::ToggleClamp(eye, dir) if !self.ward.eye_within_reach(eye, dir) => {
                world::CraneDockResult::Unchanged
            }
            world::CraneDockOrder::UndockAtMast(mast_world) => {
                let res = self.origin.enact_crane_mooring(world::CraneDockOrder::UndockAtMast(mast_world));
                if let world::CraneDockResult::Undocked(ref assembly, _) = res {
                    let id = assembly.identity();
                    if id.assigned() {
                        let _ = self.fleet.register_blueprint(assembly.blueprint().clone());
                        let _ = self.fleet.claim_helm(id, self.slot);
                    }
                }
                res
            }
            world::CraneDockOrder::DockById(craft, rig_origin, fallback) => {
                let bp = fallback.or_else(|| self.fleet.blueprint_of(craft)).cloned();
                let res = self.origin.enact_crane_mooring(world::CraneDockOrder::DockById(
                    craft,
                    rig_origin,
                    bp.as_ref(),
                ));
                if matches!(res, world::CraneDockResult::DockedCell(_)) {
                    self.fleet.force_release(craft);
                }
                res
            }
            other => self.origin.enact_crane_mooring(other),
        }
    }

    fn build_rig_blueprint(&mut self, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> bool {
        let needed = blueprint.part_count() as u32;
        if needed == 0 || !self.ward.eye_within_reach(eye, direction) || !self.ward.spend_blocks(needed) {
            return false;
        }
        if self.origin.build_rig_blueprint(eye, direction, blueprint) {
            self.ward.manifest_mut().deduct_blueprint_if_present(blueprint);
            return true;
        }
        self.ward.credit_blocks(needed);
        false
    }

    fn register_craft_blueprint(&mut self, blueprint: CraftBlueprint) -> bool {
        blueprint.drivable() && self.fleet.register_blueprint(blueprint)
    }

    fn claim_vehicle_helm(&mut self, craft: CraftIdentity, _pilot_slot: u32, eye: Vec3, direction: Vec3) -> bool {
        if !self.ward.eye_within_reach(eye, direction) {
            return false;
        }
        if craft.assigned() && !self.fleet.claim_helm(craft, self.slot) {
            return false;
        }
        let Some(assembly) = self
            .origin
            .board_craft_by_id(craft, eye)
            .or_else(|| self.origin.board_vehicle(eye, direction, true))
        else {
            if craft.assigned() {
                let _ = self.fleet.release_helm(craft, self.slot);
            }
            return false;
        };
        if assembly.identity().assigned() {
            let _ = self.fleet.register_blueprint(assembly.blueprint().clone());
        }
        true
    }

    fn park_craft_by_id(&mut self, craft: CraftIdentity, pose: CraftPose) -> bool {
        if !self.ward.pose_within_reach(pose) || !self.fleet.helmed_by(craft, self.slot) {
            return false;
        }
        self.fleet.park_by_id(craft, pose, self.origin)
    }

    fn park_body_state(&mut self, craft: CraftIdentity, motion: world::BodyMotion) -> bool {
        if !self.ward.pose_within_reach(motion.pose()) || !self.fleet.helmed_by(craft, self.slot) {
            return false;
        }
        self.fleet.park_motion_by_id(craft, motion, self.origin)
    }

    fn disclose_stratum(&mut self, _face_index: usize, _stratum: ExposedStratum) {}
    fn offworld_frame(&self, probe: Vec3) -> Option<(BodyId, Vec3)> { self.origin.offworld_frame(probe) }
    fn body_center(&self, body: BodyId) -> Option<Vec3> { self.origin.body_center(body) }

    fn enact_offworld(&mut self, body: BodyId, fact: &WorldFact) -> bool {
        OffworldWard::new(self.origin, self.ward, self.fleet, self.slot).enact(body, fact)
    }
}
