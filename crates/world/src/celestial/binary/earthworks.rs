use glam::Vec3;
use crate::{
    BlockMedium, BlockMold, CleaveOutcome, CraftBlueprint, ExposedStratum, GravityField,
    MiningEdge, SurfaceFind, VehicleAssembly, WorldEarthworks,
};
use super::BinaryPlanet;

impl<G: GravityField + Send> WorldEarthworks for BinaryPlanet<G> {
    fn harvest_surface(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        if self.near_moon(eye) {
            self.moon.harvest_surface(eye, direction).or_else(|| self.home.harvest_surface(eye, direction))
        } else {
            self.home.harvest_surface(eye, direction).or_else(|| self.moon.harvest_surface(eye, direction))
        }
    }

    fn loosen_surface(&mut self, eye: Vec3, direction: Vec3, stage: u8) -> Option<BlockMedium> {
        if self.near_moon(eye) {
            self.moon.loosen_surface(eye, direction, stage).or_else(|| self.home.loosen_surface(eye, direction, stage))
        } else {
            self.home.loosen_surface(eye, direction, stage).or_else(|| self.moon.loosen_surface(eye, direction, stage))
        }
    }

    fn surface_yields_to(&self, eye: Vec3, direction: Vec3, edge: MiningEdge) -> bool {
        if self.near_moon(eye) {
            self.moon.surface_yields_to(eye, direction, edge)
        } else {
            self.home.surface_yields_to(eye, direction, edge)
        }
    }

    fn aimed_surface_medium(&self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        if self.near_moon(eye) {
            self.moon.aimed_surface_medium(eye, direction)
        } else {
            self.home.aimed_surface_medium(eye, direction)
        }
    }

    fn aimed_surface_face(&self, eye: Vec3, direction: Vec3) -> Option<crate::AimedFace> {
        if self.near_moon(eye) {
            self.moon.aimed_surface_face(eye, direction)
        } else {
            self.home.aimed_surface_face(eye, direction)
        }
    }

    fn aimed_surface_coat(&self, eye: Vec3, direction: Vec3) -> Option<crate::SurfaceCoat> {
        if self.near_moon(eye) {
            self.moon.aimed_surface_coat(eye, direction)
        } else {
            self.home.aimed_surface_coat(eye, direction)
        }
    }

    fn aimed_surface_integrity(&self, eye: Vec3, direction: Vec3) -> Option<crate::HullIntegrity> {
        if self.near_moon(eye) {
            self.moon.aimed_surface_integrity(eye, direction)
        } else {
            self.home.aimed_surface_integrity(eye, direction)
        }
    }

    fn strike_timber(&mut self, eye: Vec3, direction: Vec3) -> CleaveOutcome {
        if self.near_moon(eye) { CleaveOutcome::Missed } else { self.home.strike_timber(eye, direction) }
    }

    fn forage_surface(&mut self, eye: Vec3, direction: Vec3) -> SurfaceFind {
        if self.near_moon(eye) { SurfaceFind::EmptyHanded } else { self.home.forage_surface(eye, direction) }
    }

    fn cast_surface_find(&mut self, eye: Vec3, direction: Vec3, find: SurfaceFind) -> bool {
        if self.near_moon(eye) {
            self.moon.cast_surface_find(eye, direction, find)
        } else {
            self.home.cast_surface_find(eye, direction, find)
        }
    }

    fn place_molded_surface_block(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, mold: BlockMold) -> bool {
        if self.near_moon(eye) {
            self.moon.place_molded_surface_block(eye, direction, avatar_pos, mold)
        } else {
            self.home.place_molded_surface_block(eye, direction, avatar_pos, mold)
        }
    }

    fn place_scaled_surface_module(&mut self, eye: Vec3, direction: Vec3, avatar_pos: Vec3, spec: crate::ModuleSpec) -> bool {
        if self.near_moon(eye) {
            self.moon.place_scaled_surface_module(eye, direction, avatar_pos, spec)
        } else {
            self.home.place_scaled_surface_module(eye, direction, avatar_pos, spec)
        }
    }

    fn coat_surface(&mut self, eye: Vec3, direction: Vec3, coat: crate::SurfaceCoat) -> bool {
        if self.near_moon(eye) {
            self.moon.coat_surface(eye, direction, coat)
        } else {
            self.home.coat_surface(eye, direction, coat)
        }
    }

    fn weld_frame(&mut self, eye: Vec3, direction: Vec3) -> Option<BlockMedium> {
        if self.near_moon(eye) {
            self.moon.weld_frame(eye, direction)
        } else {
            self.home.weld_frame(eye, direction)
        }
    }

    fn damage_hull(&mut self, eye: Vec3, direction: Vec3) -> Option<crate::HullIntegrity> {
        if self.near_moon(eye) {
            self.moon.damage_hull(eye, direction)
        } else {
            self.home.damage_hull(eye, direction)
        }
    }

    fn inscribe_display(
        &mut self,
        probe: Vec3,
        anchor: crate::SignAnchor,
        inscription: crate::SignInscription,
    ) -> bool {
        if self.near_moon(probe) {
            self.moon.inscribe_display(probe, anchor, inscription)
        } else {
            self.home.inscribe_display(probe, anchor, inscription)
        }
    }

    fn apply_signal_at(&mut self, world_pos: Vec3, command: crate::SignalCommand) -> Option<bool> {
        if self.near_moon(world_pos) {
            self.moon.apply_signal_at(world_pos, command)
        } else {
            self.home.apply_signal_at(world_pos, command)
        }
    }

    fn adjust_rig(&mut self, eye: Vec3, direction: Vec3, delta_steps: i32, rotate_quarter: bool) -> bool {
        if self.near_moon(eye) {
            self.moon.adjust_rig(eye, direction, delta_steps, rotate_quarter)
        } else {
            self.home.adjust_rig(eye, direction, delta_steps, rotate_quarter)
        }
    }

    fn settle_rigs(&mut self) {
        self.home.settle_rigs();
        self.moon.settle_rigs();
    }

    fn lower_rig(&mut self, eye: Vec3, direction: Vec3) -> bool {
        if self.near_moon(eye) {
            self.moon.lower_rig(eye, direction)
        } else {
            self.home.lower_rig(eye, direction)
        }
    }

    fn query_crane_mooring(&self, order: crate::CraneDockQueryOrder) -> crate::CraneDockQueryReply {
        if self.near_moon(order.probe_point()) {
            self.moon.query_crane_mooring(order)
        } else {
            self.home.query_crane_mooring(order)
        }
    }

    fn enact_crane_mooring(&mut self, order: crate::CraneDockOrder<'_>) -> crate::CraneDockResult {
        if self.near_moon(order.probe_point()) {
            self.moon.enact_crane_mooring(order)
        } else {
            self.home.enact_crane_mooring(order)
        }
    }

    fn build_rig_blueprint(&mut self, eye: Vec3, direction: Vec3, blueprint: &CraftBlueprint) -> bool {
        if self.near_moon(eye) {
            self.moon.build_rig_blueprint(eye, direction, blueprint)
        } else {
            self.home.build_rig_blueprint(eye, direction, blueprint)
        }
    }

    fn board_vehicle(&mut self, eye: Vec3, direction: Vec3, holding_block: bool) -> Option<VehicleAssembly> {
        if self.near_moon(eye) {
            self.moon.board_vehicle(eye, direction, holding_block)
        } else {
            self.home.board_vehicle(eye, direction, holding_block)
        }
    }

    fn board_craft_by_id(&mut self, craft: crate::CraftIdentity, near: Vec3) -> Option<VehicleAssembly> {
        if self.near_moon(near) {
            self.moon.board_craft_by_id(craft, near)
        } else {
            self.home.board_craft_by_id(craft, near)
        }
    }

    fn park_vehicle(&mut self, assembly: VehicleAssembly) -> bool {
        if self.near_moon(assembly.origin()) {
            self.moon.park_vehicle(assembly)
        } else {
            self.home.park_vehicle(assembly)
        }
    }

    fn disclose_stratum(&mut self, face_index: usize, stratum: ExposedStratum) {
        if face_index < 6 {
            self.home.disclose_stratum(face_index, stratum);
        } else {
            self.moon.disclose_stratum(face_index - 6, stratum);
        }
    }

    fn capture_sector_snapshot(&self, face: u8, gsu: i32, gsv: i32) -> crate::SectorSnapshot {
        self.home.capture_sector_snapshot(face, gsu, gsv)
    }

    fn apply_sector_snapshot(&mut self, snapshot: &crate::SectorSnapshot) -> bool {
        self.home.apply_sector_snapshot(snapshot)
    }

    fn collect_sector_snapshots(&self, out: &mut Vec<crate::SectorSnapshot>) {
        self.home.collect_sector_snapshots(out);
    }
}
