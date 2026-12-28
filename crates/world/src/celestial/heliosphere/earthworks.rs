use glam::Vec3;
use crate::{
    BlockMedium, BlockMold, CleaveOutcome, CraftBlueprint, CraftIdentity, CraftPose,
    ExposedStratum, MiningEdge, ModuleSpec, SurfaceFind, VehicleAssembly, WorldEarthworks, WorldFact,
};
use super::vessel_deck::{NearBody, NearBodyView};
use super::HeliosphereWorld;

impl WorldEarthworks for HeliosphereWorld {
    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        NearBody::new(self).enact_recorded(
            eye,
            |w| w.harvest_surface(eye, direction),
            Option::is_some,
            |c| WorldFact::Harvested { eye: eye - c, direction },
        )
    }

    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> {
        NearBody::new(self).enact_recorded(
            eye,
            |w| w.loosen_surface(eye, direction, stage),
            |out| out.is_some() && stage >= 4,
            |c| WorldFact::Harvested { eye: eye - c, direction },
        )
    }

    fn surface_yields_to(&self, eye: Vec3, direction: Vec3, edge: MiningEdge) -> bool {
        NearBodyView::new(self).query(eye, |w| w.surface_yields_to(eye, direction, edge))
    }

    fn aimed_surface_medium(&self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        NearBodyView::new(self).query(eye, |w| w.aimed_surface_medium(eye, direction))
    }

    fn aimed_surface_face(&self, eye: Vec3, direction: Vec3) -> Option<crate::AimedFace> {
        NearBodyView::new(self).query(eye, |w| w.aimed_surface_face(eye, direction))
    }

    fn aimed_surface_coat(&self, eye: Vec3, direction: Vec3) -> Option<crate::SurfaceCoat> {
        NearBodyView::new(self).query(eye, |w| w.aimed_surface_coat(eye, direction))
    }

    fn aimed_surface_integrity(&self, eye: Vec3, direction: Vec3) -> Option<crate::HullIntegrity> {
        NearBodyView::new(self).query(eye, |w| w.aimed_surface_integrity(eye, direction))
    }

    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome {
        if self.near_earth(eye) { self.earth.strike_timber(eye, direction) } else { CleaveOutcome::Missed }
    }

    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind {
        if self.near_earth(eye) { self.earth.forage_surface(eye, direction) } else { SurfaceFind::EmptyHanded }
    }

    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool {
        NearBody::new(self).enact(eye, |w| w.cast_surface_find(eye, direction, find))
    }

    fn place_molded_surface_block(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> bool {
        NearBody::new(self).enact_chronicled(
            eye,
            |w| w.place_molded_surface_block(eye, direction, avatar_pos, mold),
            |c| WorldFact::MoldPlaced { eye: eye - c, direction, avatar_pos: avatar_pos - c, mold },
        )
    }

    fn place_scaled_surface_module(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, spec: ModuleSpec) -> bool {
        NearBody::new(self).enact_chronicled(
            eye,
            |w| w.place_scaled_surface_module(eye, direction, avatar_pos, spec),
            |c| WorldFact::ModulePlaced { eye: eye - c, direction, avatar_pos: avatar_pos - c, spec },
        )
    }

    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: crate::SurfaceCoat) -> bool {
        NearBody::new(self).enact_chronicled(
            eye,
            |w| w.coat_surface(eye, direction, coat),
            |c| WorldFact::SurfaceCoated { eye: eye - c, direction, coat },
        )
    }

    fn weld_frame(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        let mut welded = None;
        let _ = NearBody::new(self).enact_chronicled(
            eye,
            |w| {
                welded = w.weld_frame(eye, direction);
                welded.is_some()
            },
            |c| WorldFact::FrameWelded { eye: eye - c, direction },
        );
        welded
    }

    fn damage_hull(&mut self, eye: Vec3, direction: Vec3) -> Option<crate::HullIntegrity> {
        let mut next = None;
        let _ = NearBody::new(self).enact_chronicled(
            eye,
            |w| {
                next = w.damage_hull(eye, direction);
                next.is_some()
            },
            |c| WorldFact::HullDamaged { eye: eye - c, direction },
        );
        next
    }

    fn inscribe_display(
        &mut self,
        probe: Vec3,
        anchor: crate::SignAnchor,
        inscription: crate::SignInscription,
    ) -> bool {
        NearBody::new(self).enact_chronicled(
            probe,
            |w| w.inscribe_display(probe, anchor, inscription.clone()),
            |c| WorldFact::SignInscribed {
                probe: probe - c,
                anchor: anchor.translated_by(-c),
                inscription: inscription.clone(),
            },
        )
    }

    fn apply_signal_at(&mut self, world_pos: Vec3, command: crate::SignalCommand) -> Option<bool> {
        NearBody::new(self).enact(world_pos, |w| w.apply_signal_at(world_pos, command))
    }

    fn adjust_rig(&mut self, eye: Vec3, direction: Vec3, delta_steps: i32, rotate_quarter: bool) -> bool {
        NearBody::new(self).enact_chronicled(
            eye,
            |w| w.adjust_rig(eye, direction, delta_steps, rotate_quarter),
            |c| WorldFact::RigAdjusted { eye: eye - c, direction, delta_steps, rotate_quarter },
        )
    }

    fn settle_rigs(&mut self) {
        self.earth.settle_rigs();
        self.vicinity.borrow_mut().settle_rigs();
    }

    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool {
        NearBody::new(self).enact_chronicled(
            eye,
            |w| w.lower_rig(eye, direction),
            |c| WorldFact::RigLowered { eye: eye - c, direction },
        )
    }

    fn query_crane_mooring(&self, order: crate::CraneDockQueryOrder) -> crate::CraneDockQueryReply {
        NearBodyView::new(self).query(order.probe_point(), |w| w.query_crane_mooring(order))
    }

    fn enact_crane_mooring(&mut self, order: crate::CraneDockOrder<'_>) -> crate::CraneDockResult {
        NearBody::new(self).enact(order.probe_point(), |w| w.enact_crane_mooring(order))
    }

    fn build_rig_blueprint(&mut self, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> bool {
        NearBody::new(self).enact(eye, |w| w.build_rig_blueprint(eye, direction, blueprint))
    }

    fn board_vehicle(&mut self, eye: Vec3, direction: Vec3, holding_block: bool) -> Option<VehicleAssembly> {
        NearBody::new(self).enact(eye, |w| w.board_vehicle(eye, direction, holding_block))
    }

    fn board_craft_by_id(&mut self, craft: CraftIdentity, near: Vec3) -> Option<VehicleAssembly> {
        let mut vic = self.vicinity.borrow_mut();
        if let Some(body) = vic.ensure_near_mut(near, self.ephemeris) {
            if let Some(out) = body.planet_mut().board_craft_by_id(craft, near) {
                return Some(out);
            }
        }
        drop(vic);
        self.earth.board_craft_by_id(craft, near)
    }

    fn park_vehicle(&mut self, assembly: VehicleAssembly) -> bool {
        NearBody::new(self).enact(assembly.origin(), |w| w.park_vehicle(assembly))
    }

    fn register_craft_blueprint(&mut self, blueprint: CraftBlueprint) -> bool {
        let mut ok = self.earth.register_craft_blueprint(blueprint.clone());
        let mut vic = self.vicinity.borrow_mut();
        for slot in 0..2 {
            if let Some(body) = vic.slot_body_mut(slot) {
                ok |= body.planet_mut().register_craft_blueprint(blueprint.clone());
            }
        }
        ok
    }

    fn claim_vehicle_helm(&mut self, craft: CraftIdentity, pilot_slot: u32, eye: Vec3, direction: Vec3) -> bool {
        NearBody::new(self).enact(eye, |w| w.claim_vehicle_helm(craft, pilot_slot, eye, direction))
    }

    fn park_craft_by_id(&mut self, craft: CraftIdentity, pose: CraftPose) -> bool {
        NearBody::new(self).enact(pose.origin(), |w| w.park_craft_by_id(craft, pose))
    }

    fn disclose_stratum(&mut self, face_index: usize, stratum: ExposedStratum) {
        if face_index < 6 {
            self.earth.disclose_stratum(face_index, stratum);
        } else if face_index < 12 {
            if let Some(body) = self.vicinity.borrow_mut().slot_body_mut(0) {
                body.planet_mut().disclose_stratum(face_index - 6, stratum);
            }
        } else if (18..24).contains(&face_index) {
            if let Some(body) = self.vicinity.borrow_mut().slot_body_mut(1) {
                body.planet_mut().disclose_stratum(face_index - 18, stratum);
            }
        }
    }

    fn offworld_frame(&self, probe: Vec3) -> Option<(crate::BodyId, Vec3)> {
        if self.near_earth(probe) {
            return None;
        }
        self.vicinity.borrow_mut().ensure_near(probe, self.ephemeris).map(|b| (b.body_id(), b.center()))
    }

    fn body_center(&self, body: crate::BodyId) -> Option<Vec3> {
        if body == crate::BodyId::EARTH && self.ephemeris.frame().earth_centered() {
            return Some(Vec3::ZERO);
        }
        if self.ephemeris.frame().anchored_body() == Some(body) {
            return Some(Vec3::ZERO);
        }
        if let Some(active) = self.vicinity.borrow().find_body(body) {
            return Some(active.center());
        }
        self.ephemeris.snapshot_all(0.0).into_iter().find(|s| s.id() == body).map(|s| s.center().as_vec3())
    }

    fn harvest_offworld(&mut self, body: crate::BodyId, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        if body == crate::BodyId::EARTH {
            return self.earth.harvest_surface(eye, direction);
        }
        self.vicinity.borrow_mut().harvest_on_body(body, eye, direction, self.ephemeris.proportions())
    }

    fn enact_offworld(&mut self, body: crate::BodyId, fact: &WorldFact) -> bool {
        if body == crate::BodyId::EARTH {
            return fact.enact_on(&mut self.earth);
        }
        self.vicinity.borrow_mut().enact_on_body(body, fact, self.ephemeris.proportions())
    }

    fn capture_sector_snapshot(&self, face: u8, gsu: i32, gsv: i32) -> crate::SectorSnapshot {
        self.earth.capture_sector_snapshot(face, gsu, gsv)
    }

    fn apply_sector_snapshot(&mut self, snapshot: &crate::SectorSnapshot) -> bool {
        self.earth.apply_sector_snapshot(snapshot)
    }

    fn collect_sector_snapshots(&self, out: &mut Vec<crate::SectorSnapshot>) {
        self.earth.collect_sector_snapshots(out);
    }

    fn capture_offworld_snapshot(&mut self, body: crate::BodyId, face: u8, gsu: i32, gsv: i32) -> crate::SectorSnapshot {
        if body == crate::BodyId::EARTH {
            return self.earth.capture_sector_snapshot(face, gsu, gsv);
        }
        self.vicinity.borrow_mut().capture_body_sector(body, (face, gsu, gsv), self.ephemeris.proportions())
    }

    fn collect_offworld_snapshots(&mut self, out: &mut Vec<(crate::BodyId, crate::SectorSnapshot)>) {
        self.vicinity.borrow_mut().collect_offworld_snapshots(self.ephemeris.proportions(), out);
    }
}
