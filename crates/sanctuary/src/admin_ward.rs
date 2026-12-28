use glam::{Quat, Vec3};
use world::{
    BlockMedium, BlockMold, BodyId, CleaveOutcome, CraftBlueprint, CraftIdentity, CraftPose,
    ExposedStratum, MiningEdge, PlanetaryWorld, PresenceKinematics, SurfaceFind, VehicleAssembly,
    WorldEarthworks, WorldFact,
};

/// Active admin `SpawnStone` coordinates and surface `LaserBeacon` sites (`<= 4` fields).
pub struct SpawnBeacons {
    points: Vec<(Vec3, Vec3)>,
    cursor: usize,
    lasers: Vec<(world::CosmicFrame, Vec3, Vec3)>,
}

impl SpawnBeacons {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_lasers(
        points: Vec<(Vec3, Vec3)>,
        cursor: usize,
        lasers: Vec<(world::CosmicFrame, Vec3, Vec3)>,
    ) -> Self {
        Self { points, cursor, lasers }
    }

    pub const fn new(points: Vec<(Vec3, Vec3)>, cursor: usize) -> Self {
        Self::with_lasers(points, cursor, Vec::new())
    }

    pub const fn empty() -> Self {
        Self::new(Vec::new(), 0)
    }

    pub fn optical_beacons(&self) -> &[(world::CosmicFrame, Vec3, Vec3)] {
        &self.lasers
    }

    pub fn primary_anchor(&self) -> Option<Vec3> {
        self.points.first().map(|&(pos, up)| pos + up)
    }

    pub fn refresh_from(&mut self, world: &dyn PlanetaryWorld) {
        use world::{ArrivalSites, PrioritizedArrivalSites};
        self.points.clear();
        PrioritizedArrivalSites::sanctuary().collect_sites(world, &mut self.points);
        for (_, up) in &mut self.points {
            *up = up.normalize_or(Vec3::Y);
        }
        self.lasers.clear();
        let mut earth_lasers = Vec::new();
        world.collect_optical_beacons(&mut earth_lasers);
        for (pos, n) in earth_lasers {
            self.lasers.push((world.cosmic_frame(), pos, n));
        }
        let mut offworld_lasers = Vec::new();
        world.collect_offworld_medium_sites(BlockMedium::LaserBeacon, &mut offworld_lasers);
        for (body, pos, n) in offworld_lasers {
            self.lasers.push((world::CosmicFrame::Body(body), pos, n));
        }
    }

    pub fn allocate_kinematics(&mut self, fallback_half: f32) -> (PresenceKinematics, Option<Vec3>) {
        if self.points.is_empty() {
            return (
                PresenceKinematics::new(
                    Vec3::new(-0.25, fallback_half + 1.0, -0.25),
                    Quat::IDENTITY,
                    Quat::IDENTITY,
                    (0.0, 0.0),
                ),
                None,
            );
        }
        let idx = self.cursor % self.points.len();
        self.cursor = self.cursor.wrapping_add(1);
        let (pos, up) = self.points[idx];
        let surface_rot = if up.dot(Vec3::Y) < -0.999 {
            Quat::from_rotation_x(std::f32::consts::PI)
        } else {
            Quat::from_rotation_arc(Vec3::Y, up)
        };
        (
            PresenceKinematics::new(pos + up, surface_rot, Quat::IDENTITY, (0.0, 0.0)),
            Some(pos + up),
        )
    }
}

/// Author-stamped guest `WorldFact` binding `HelmClaimed` petitions to the authenticated companion slot.
pub struct GuestFactStamp {
    slot: u32,
    fact: WorldFact,
}

impl GuestFactStamp {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(slot: u32, fact: WorldFact) -> Self {
        Self { slot, fact }
    }

    pub fn stamped(self) -> WorldFact {
        match self.fact {
            WorldFact::HelmClaimed { craft, eye, direction, .. } => {
                WorldFact::HelmClaimed { craft, pilot_slot: self.slot, eye, direction }
            }
            WorldFact::OffWorld { body, fact } => {
                let inner = match *fact {
                    WorldFact::HelmClaimed { craft, eye, direction, .. } => {
                        WorldFact::HelmClaimed { craft, pilot_slot: self.slot, eye, direction }
                    }
                    rest => rest,
                };
                WorldFact::OffWorld { body, fact: Box::new(inner) }
            }
            rest => rest,
        }
    }
}

/// `WorldEarthworks` decorator forbidding non-admin guests from placing, loosening, or harvesting `SpawnStone` blocks.
pub struct AdminBlockWard<W> {
    origin: W,
}

impl<W> AdminBlockWard<W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: W) -> Self {
        Self { origin }
    }
}

impl<W: WorldEarthworks> AdminBlockWard<W> {
    fn aimed_admin_block(&mut self, eye: Vec3, direction: Vec3) -> bool {
        if self
            .origin
            .loosen_surface(eye, direction, 1)
            .is_some_and(BlockMedium::admin_restricted)
        {
            let _ = self.origin.loosen_surface(eye, direction, 0);
            true
        } else {
            false
        }
    }
}

impl<W: WorldEarthworks> WorldEarthworks for AdminBlockWard<W> {
    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> {
        let loosened = self.origin.loosen_surface(eye, direction, stage)?;
        if loosened.admin_restricted() {
            let _ = self.origin.loosen_surface(eye, direction, 0);
            return None;
        }
        Some(loosened)
    }

    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        if self.aimed_admin_block(eye, direction) {
            return None;
        }
        self.origin.harvest_surface(eye, direction)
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

    fn aimed_surface_coat(&self, eye: Vec3, direction: Vec3) -> Option<world::SurfaceCoat> { self.origin.aimed_surface_coat(eye, direction) }
    fn aimed_surface_integrity(&self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> { self.origin.aimed_surface_integrity(eye, direction) }

    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome {
        self.origin.strike_timber(eye, direction)
    }

    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind {
        self.origin.forage_surface(eye, direction)
    }

    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool {
        self.origin.cast_surface_find(eye, direction, find)
    }

    fn place_molded_surface_block(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> bool {
        if mold.medium().admin_restricted() {
            return false;
        }
        self.origin.place_molded_surface_block(eye, direction, avatar_pos, mold)
    }

    fn place_scaled_surface_module(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, spec: world::ModuleSpec) -> bool {
        if spec.medium().admin_restricted() {
            return false;
        }
        self.origin.place_scaled_surface_module(eye, direction, avatar_pos, spec)
    }

    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: world::SurfaceCoat) -> bool { self.origin.coat_surface(eye, direction, coat) }
    fn weld_frame(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> { self.origin.weld_frame(eye, direction) }
    fn damage_hull(&mut self, eye: Vec3, direction: Vec3) -> Option<world::HullIntegrity> { self.origin.damage_hull(eye, direction) }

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
        self.origin.adjust_rig(eye, direction, delta_steps, rotate_quarter)
    }

    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool { self.origin.lower_rig(eye, direction) }
    fn query_crane_mooring(&self, order: world::CraneDockQueryOrder) -> world::CraneDockQueryReply {
        self.origin.query_crane_mooring(order)
    }
    fn enact_crane_mooring(&mut self, order: world::CraneDockOrder<'_>) -> world::CraneDockResult {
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
        self.origin.register_craft_blueprint(blueprint)
    }

    fn claim_vehicle_helm(&mut self, craft: CraftIdentity, pilot_slot: u32, eye: Vec3, direction: Vec3) -> bool {
        self.origin.claim_vehicle_helm(craft, pilot_slot, eye, direction)
    }

    fn park_craft_by_id(&mut self, craft: CraftIdentity, pose: CraftPose) -> bool {
        self.origin.park_craft_by_id(craft, pose)
    }

    fn park_body_state(&mut self, craft: CraftIdentity, motion: world::BodyMotion) -> bool {
        self.origin.park_body_state(craft, motion)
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

    fn harvest_offworld(&mut self, body: BodyId, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        self.origin.harvest_offworld(body, eye, direction)
    }

    fn enact_offworld(&mut self, body: BodyId, fact: &WorldFact) -> bool {
        match *fact {
            WorldFact::MoldPlaced { mold, .. } if mold.medium().admin_restricted() => false,
            WorldFact::ModulePlaced { spec, .. } if spec.medium().admin_restricted() => false,
            _ => self.origin.enact_offworld(body, fact),
        }
    }
}
