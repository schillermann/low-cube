use glam::Vec3;
use world::{
    BlockMedium, BlockMold, BodyId, CleaveOutcome, CraftBlueprint, CraftIdentity, CraftPose,
    ExposedStratum, MiningEdge, SurfaceFind, VehicleAssembly, WorldEarthworks, WorldFact,
};

/// Focused contract absorbing locally enacted world mutations and fleet ownership into a chronicle or petition stream.
pub trait FactJournal: Send {
    fn inscribe_fact(&mut self, fact: WorldFact);
    fn local_slot(&self) -> u32 { 1 }
    fn register_local_blueprint(&mut self, _blueprint: CraftBlueprint) -> bool { true }
    fn claim_local_helm(&mut self, _craft: CraftIdentity, _pilot_slot: u32) -> bool { true }
    fn release_local_helm(&mut self, _craft: CraftIdentity) {}
}

/// Focused `WorldEarthworks` decorator recording successful local surface mutations and helm claims into a `FactJournal`.
pub struct ChronicledPlanet<'a> {
    origin: &'a mut dyn WorldEarthworks,
    journal: &'a mut dyn FactJournal,
}

impl<'a> ChronicledPlanet<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: &'a mut dyn WorldEarthworks, journal: &'a mut dyn FactJournal) -> Self {
        Self { origin, journal }
    }

    fn record_scoped(&mut self, probe: Vec3, fact: WorldFact) {
        let scoped = fact.scoped_to(self.origin.offworld_frame(probe));
        self.journal.inscribe_fact(scoped);
    }

    fn claim_and_record(
        &mut self,
        assembly: VehicleAssembly,
        eye: Vec3,
        direction: Vec3,
    ) -> Option<VehicleAssembly> {
        let slot = self.journal.local_slot();
        if assembly.identity().assigned() {
            if self.journal.register_local_blueprint(assembly.blueprint().clone()) {
                self.journal.inscribe_fact(WorldFact::CraftCommissioned {
                    blueprint: assembly.blueprint().clone(),
                });
            }
            if !self.journal.claim_local_helm(assembly.identity(), slot) {
                let _ = self.origin.park_vehicle(assembly);
                return None;
            }
        }
        self.record_scoped(
            eye,
            WorldFact::HelmClaimed {
                craft: assembly.identity(),
                pilot_slot: slot,
                eye,
                direction,
            },
        );
        Some(assembly)
    }
}

impl WorldEarthworks for ChronicledPlanet<'_> {
    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        let medium = self.origin.harvest_surface(eye, direction)?;
        self.record_scoped(eye, WorldFact::Harvested { eye, direction });
        Some(medium)
    }

    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> {
        let medium = self.origin.loosen_surface(eye, direction, stage)?;
        self.record_scoped(eye, WorldFact::Loosened { eye, direction, stage });
        Some(medium)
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

    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome {
        let out = self.origin.strike_timber(eye, direction);
        if out.struck() {
            self.journal.inscribe_fact(WorldFact::TimberStruck { eye, direction });
        }
        out
    }

    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind {
        let find = self.origin.forage_surface(eye, direction);
        if find.gathered() {
            self.journal.inscribe_fact(WorldFact::Foraged { eye, direction });
        }
        find
    }

    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool {
        let ok = self.origin.cast_surface_find(eye, direction, find);
        if ok {
            self.record_scoped(eye, WorldFact::LitterCast { eye, direction, find });
        }
        ok
    }

    fn place_molded_surface_block(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> bool {
        let ok = self.origin.place_molded_surface_block(eye, direction, avatar_pos, mold);
        if ok {
            self.record_scoped(eye, WorldFact::MoldPlaced { eye, direction, avatar_pos, mold });
        }
        ok
    }

    fn place_scaled_surface_module(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, spec: world::ModuleSpec) -> bool {
        let ok = self.origin.place_scaled_surface_module(eye, direction, avatar_pos, spec);
        if ok {
            self.record_scoped(eye, WorldFact::ModulePlaced { eye, direction, avatar_pos, spec });
        }
        ok
    }

    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: world::SurfaceCoat) -> bool {
        let ok = self.origin.coat_surface(eye, direction, coat);
        if ok {
            self.record_scoped(eye, WorldFact::SurfaceCoated { eye, direction, coat });
        }
        ok
    }

    fn apply_signal_at(&mut self, world_pos: Vec3, command: world::SignalCommand) -> Option<bool> {
        self.origin.apply_signal_at(world_pos, command)
    }

    fn adjust_rig(&mut self, eye: Vec3, direction: Vec3, delta_steps: i32, rotate_quarter: bool) -> bool {
        let ok = self.origin.adjust_rig(eye, direction, delta_steps, rotate_quarter);
        if ok {
            self.record_scoped(eye, WorldFact::RigAdjusted { eye, direction, delta_steps, rotate_quarter });
        }
        ok
    }

    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool {
        let ok = self.origin.lower_rig(eye, direction);
        if ok {
            self.record_scoped(eye, WorldFact::RigLowered { eye, direction });
        }
        ok
    }

    fn build_rig_blueprint(&mut self, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> bool {
        let ok = self.origin.build_rig_blueprint(eye, direction, blueprint);
        if ok {
            self.record_scoped(
                eye,
                WorldFact::RigBlueprintBuilt { eye, direction, blueprint: blueprint.clone() },
            );
        }
        ok
    }

    fn board_vehicle(&mut self, eye: Vec3, direction: Vec3, holding_block: bool) -> Option<VehicleAssembly> {
        let assembly = self.origin.board_vehicle(eye, direction, holding_block)?;
        if holding_block {
            self.claim_and_record(assembly, eye, direction)
        } else {
            Some(assembly)
        }
    }

    fn board_craft_by_id(&mut self, craft: CraftIdentity, near: Vec3) -> Option<VehicleAssembly> {
        let assembly = self.origin.board_craft_by_id(craft, near)?;
        let (eye, direction) = (assembly.origin(), assembly.heading());
        self.claim_and_record(assembly, eye, direction)
    }

    fn park_vehicle(&mut self, assembly: VehicleAssembly) -> bool {
        let id = assembly.identity();
        let pose = assembly.pose();
        let bp = assembly.blueprint().clone();
        let ok = self.origin.park_vehicle(assembly);
        if ok && id.assigned() {
            if self.journal.register_local_blueprint(bp.clone()) {
                self.journal.inscribe_fact(WorldFact::CraftCommissioned { blueprint: bp });
            }
            self.journal.release_local_helm(id);
            self.record_scoped(pose.origin(), WorldFact::HelmReleased { craft: id, pose });
        }
        ok
    }

    fn park_moving_vehicle(
        &mut self,
        assembly: VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        proper_accel: Vec3,
    ) -> bool {
        let id = assembly.identity();
        let pose = assembly.pose();
        let bp = assembly.blueprint().clone();
        let ok = self.origin.park_moving_vehicle(assembly, linear_vel, angular_vel, proper_accel);
        if ok && id.assigned() {
            if self.journal.register_local_blueprint(bp.clone()) {
                self.journal.inscribe_fact(WorldFact::CraftCommissioned { blueprint: bp });
            }
            self.journal.release_local_helm(id);
            let moving = linear_vel.length_squared() > 1e-4
                || angular_vel.length_squared() > 1e-6
                || proper_accel.length_squared() > 1e-4;
            let fact = if moving {
                let motion = world::BodyMotion::new(pose, linear_vel, angular_vel, proper_accel);
                WorldFact::GridBodyState {
                    state: world::GridBodyState::new(id, motion, None, Vec::new()),
                }
            } else {
                WorldFact::HelmReleased { craft: id, pose }
            };
            self.record_scoped(pose.origin(), fact);
        }
        ok
    }

    fn park_craft_by_id(&mut self, craft: CraftIdentity, pose: CraftPose) -> bool {
        let ok = self.origin.park_craft_by_id(craft, pose);
        if ok {
            self.journal.release_local_helm(craft);
            self.record_scoped(pose.origin(), WorldFact::HelmReleased { craft: id_from(craft), pose });
        }
        ok
    }

    fn park_body_state(&mut self, craft: CraftIdentity, motion: world::BodyMotion) -> bool {
        let ok = self.origin.park_body_state(craft, motion);
        if ok {
            self.journal.release_local_helm(craft);
            let state = world::GridBodyState::new(id_from(craft), motion, None, Vec::new());
            self.record_scoped(motion.pose().origin(), WorldFact::GridBodyState { state });
        }
        ok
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
        let ok = self.origin.enact_offworld(body, fact);
        if ok {
            self.journal.inscribe_fact(WorldFact::OffWorld { body, fact: Box::new(fact.clone()) });
        }
        ok
    }

    fn capture_sector_snapshot(&self, face: u8, gsu: i32, gsv: i32) -> world::SectorSnapshot {
        self.origin.capture_sector_snapshot(face, gsu, gsv)
    }

    fn apply_sector_snapshot(&mut self, snapshot: &world::SectorSnapshot) -> bool {
        let ok = self.origin.apply_sector_snapshot(snapshot);
        if ok {
            self.journal.inscribe_fact(WorldFact::SectorSnapshot { snapshot: snapshot.clone() });
        }
        ok
    }

    fn collect_sector_snapshots(&self, out: &mut Vec<world::SectorSnapshot>) {
        self.origin.collect_sector_snapshots(out);
    }

    fn capture_offworld_snapshot(&mut self, body: BodyId, face: u8, gsu: i32, gsv: i32) -> world::SectorSnapshot {
        self.origin.capture_offworld_snapshot(body, face, gsu, gsv)
    }

    fn collect_offworld_snapshots(&mut self, out: &mut Vec<(BodyId, world::SectorSnapshot)>) {
        self.origin.collect_offworld_snapshots(out);
    }
}

const fn id_from(craft: CraftIdentity) -> CraftIdentity {
    craft
}
