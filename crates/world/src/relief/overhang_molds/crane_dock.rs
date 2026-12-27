use glam::Vec3;
use crate::frame::SurfaceFrame;
use super::super::{
    CraftBlueprint, CraftIdentity, DeskControlCue, NaturalStrata, RigClampOutcome, ShaftExcavation,
    SurfaceSightRay, VehicleAssembly,
};
use super::blueprints::BlueprintSite;
use super::OverhangMolds;

impl OverhangMolds {
    pub fn board_craft_by_id(&mut self, craft: CraftIdentity) -> Option<VehicleAssembly> {
        self.fleet.board_by_id(craft)
    }

    pub fn park_vehicle(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        assembly: VehicleAssembly,
    ) -> (i32, i32) {
        self.fleet.park_settled(strata, shafts, frame, assembly)
    }

    pub fn capture_blueprint(
        &self,
        frame: &SurfaceFrame,
        u: i32,
        v: i32,
        layer_elev: f32,
        ray: SurfaceSightRay,
    ) -> Option<CraftBlueprint> {
        BlueprintSite::new(&self.rigs, &self.fleet).capture(frame, u, v, layer_elev, ray)
    }

    pub fn aimed_rig_control(&self, frame: &SurfaceFrame, eye: Vec3, dir: Vec3) -> Option<(DeskControlCue, Vec3)> {
        self.rigs.aimed_control(&self.fleet, frame, eye, dir)
    }

    pub fn collect_crane_terminals(
        &self,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        out: &mut Vec<crate::CraneTerminal>,
    ) {
        self.rigs.collect_terminals(&self.fleet, frame, eye, dir, out);
    }

    pub fn collect_wall_displays(
        &self,
        frame: &SurfaceFrame,
        center: Vec3,
        radius: f32,
        out: &mut Vec<crate::WallDisplayBoard>,
    ) {
        use crate::block::{BlockMedium, WallDisplayMesh};
        use crate::brick_arena::BrickCell;
        let max_sq = radius * radius;
        let datum = self.crust_body.structure().datum();
        self.crust_body.structure().bricks().inner().visit_occupied_cells(|coord, cell| {
            let BrickCell::RawAtom(atom) = cell else { return };
            if atom.medium() != BlockMedium::WallDisplay {
                return;
            }
            let grid_cell = coord.grid_cell();
            let floor_elev = coord.floor_elev(datum);
            let (cx, cy) = grid_cell.center();
            let block_center = frame.point_at(cx, cy, floor_elev + 0.25);
            if (block_center - center).length_squared() > max_sq {
                return;
            }
            let screen = WallDisplayMesh::new(atom.heading()).screen_at(grid_cell, floor_elev, frame);
            let key = crate::SignAnchor::quantize(block_center);
            let inscription = self.crust_body.blueprint().sign_at(key);
            out.push(crate::WallDisplayBoard::new(screen, inscription));
        });
    }

    pub fn inscribe_display(&mut self, anchor: crate::SignAnchor, inscription: crate::SignInscription) -> bool {
        match anchor {
            crate::SignAnchor::World(coords) => {
                self.crust_body.blueprint_mut().inscribe_sign(coords, inscription);
                true
            }
            crate::SignAnchor::Vessel(craft, local) => {
                if let Some(body) = self.fleet.bodies_mut().iter_mut().find(|b| b.identity() == craft) {
                    body.blueprint_mut().inscribe_sign(local, inscription);
                    return true;
                }
                self.rigs.inscribe_vessel_sign(craft, local, inscription)
            }
        }
    }

    pub fn display_inscription(&self, anchor: crate::SignAnchor) -> Option<crate::SignInscription> {
        match anchor {
            crate::SignAnchor::World(coords) => {
                let ins = self.crust_body.blueprint().sign_at(coords);
                (!ins.vacant()).then_some(ins)
            }
            crate::SignAnchor::Vessel(craft, local) => self
                .fleet
                .find(craft)
                .map(|b| b.blueprint().sign_at(local))
                .or_else(|| self.rigs.vessel_sign(craft, local)),
        }
    }

    pub fn nearby_vacant_crane(&self, frame: &SurfaceFrame, craft_origin: Vec3) -> Option<f32> {
        self.rigs.nearby_vacant_crane(&self.fleet, frame, craft_origin)
    }

    pub fn toggle_rig_clamp(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> (RigClampOutcome, Option<(i32, i32)>) {
        self.rigs.toggle_clamp(&mut self.fleet, strata, shafts, frame, eye, dir)
    }

    pub fn undock_crane_craft(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        mast_world: Vec3,
    ) -> Option<(VehicleAssembly, (i32, i32))> {
        self.rigs.undock_at_mast(&mut self.fleet, strata, shafts, frame, mast_world)
    }

    pub fn dock_craft_to_rig(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        assembly: &VehicleAssembly,
    ) -> Option<(VehicleAssembly, (i32, i32), Vec3)> {
        self.rigs.dock_assembly(&mut self.fleet, strata, shafts, frame, assembly)
    }

    pub fn dock_craft_by_id(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        craft: CraftIdentity,
        rig_origin: Vec3,
        fallback: Option<&CraftBlueprint>,
    ) -> Option<(i32, i32)> {
        self.rigs.dock_craft_by_id(&mut self.fleet, strata, shafts, frame, craft, rig_origin, fallback)
    }
}
