use glam::Vec3;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use crate::grid_body::{FleetSight, GridBody, GridFleet, SightBody};
use super::super::cantilever_rig::{RigJoystick, RigRegistry, SightLine};
use super::super::{
    CraftBlueprint, CraftIdentity, DeskControlCue, MoldedStructure, NaturalStrata, RigClampOutcome,
    ShaftExcavation, SurfaceSightRay, VehicleAssembly,
};
use super::blueprints::BlueprintSite;
use super::OverhangMolds;

/// Natural ground column and sight origin paired for line-of-sight marching (`4` fields).
struct TerrainSight<'a> {
    strata: &'a NaturalStrata,
    shafts: &'a ShaftExcavation,
    frame: &'a SurfaceFrame,
    eye: Vec3,
}

impl<'a> TerrainSight<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        strata: &'a NaturalStrata,
        shafts: &'a ShaftExcavation,
        frame: &'a SurfaceFrame,
        eye: Vec3,
    ) -> Self {
        Self { strata, shafts, frame, eye }
    }

    fn ground_top(&self, cu: i32, cv: i32) -> f32 {
        (self.shafts.elevation_at(self.strata, cu, cv) as f32) * GridCell::SPAN
    }
}

/// Line-of-sight guard verifying no terrain, placed block, parked craft, or docked hull occludes a crane control (`4` fields).
pub(super) struct DeskSightLine<'a> {
    crust: &'a GridBody,
    fleet: &'a GridFleet,
    rigs: &'a RigRegistry,
    terrain: TerrainSight<'a>,
}

impl<'a> DeskSightLine<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        crust: &'a GridBody,
        fleet: &'a GridFleet,
        rigs: &'a RigRegistry,
        terrain: TerrainSight<'a>,
    ) -> Self {
        Self { crust, fleet, rigs, terrain }
    }

    pub(super) const fn from_molds(
        molds: &'a OverhangMolds,
        strata: &'a NaturalStrata,
        shafts: &'a ShaftExcavation,
        frame: &'a SurfaceFrame,
        eye: Vec3,
    ) -> Self {
        Self::new(
            &molds.crust_body,
            &molds.fleet,
            &molds.rigs,
            TerrainSight::new(strata, shafts, frame, eye),
        )
    }
}

impl SightLine for DeskSightLine<'_> {
    fn unobstructed(&self, anchor: Vec3) -> bool {
        let delta = anchor - self.terrain.eye;
        let dist = delta.length();
        if dist <= 0.25 {
            return true;
        }
        let step_dir = delta / dist;
        let fleet_sight = FleetSight::new(self.fleet.bodies());
        let mut t = 0.16_f32;
        while t < dist - 0.12 {
            let pt = self.terrain.eye + step_dir * t;
            let (u, v) = self.terrain.frame.decompose(pt);
            let elev = self.terrain.frame.elevation_of(pt);
            let (cu, cv) = GridCell::at_planar(u, v).feed_coordinates(|gu, gv| (gu, gv));
            if elev < self.terrain.ground_top(cu, cv) - 0.02
                || self.crust.structure().hit_top_at(cu, cv, u, v, elev).is_some()
                || self.rigs.craft_solid_at(cu, cv, u, v, elev)
                || fleet_sight.solid_at(pt)
            {
                return false;
            }
            t += 0.16;
        }
        true
    }
}

impl OverhangMolds {
    pub fn board_craft_by_id(&mut self, frame: &SurfaceFrame, craft: CraftIdentity) -> Option<VehicleAssembly> {
        self.fleet
            .board_by_id(craft)
            .or_else(|| self.rigs.board_clamped_by_id(frame, craft))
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

    pub fn aimed_rig_control(
        &self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> Option<(DeskControlCue, Vec3)> {
        let sight = DeskSightLine::from_molds(self, strata, shafts, frame, eye);
        self.rigs.aimed_control(&self.fleet, frame, eye, dir, &sight)
    }

    pub fn collect_crane_terminals(
        &self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
        out: &mut Vec<crate::CraneTerminal>,
    ) {
        let sight = DeskSightLine::from_molds(self, strata, shafts, frame, eye);
        self.rigs.collect_terminals(&self.fleet, frame, eye, dir, &sight, out);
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

    pub fn nearby_occupied_crane(&self, frame: &SurfaceFrame, probe: Vec3) -> Option<(Vec3, u32, u32)> {
        self.rigs.nearby_occupied_crane(frame, probe)
    }

    pub fn turntable_spin(&self, frame: &SurfaceFrame, probe: Vec3) -> Option<crate::relief::TurntableSpin> {
        self.rigs.turntable_spin(frame, probe)
    }

    pub fn weld_next_crane_layer(&mut self, frame: &SurfaceFrame, mast_world: Vec3) -> Option<(u32, Vec3, (i32, i32))> {
        self.rigs.weld_next_crane_layer(frame, mast_world)
    }

    pub fn coat_docked_crane_hull(
        &mut self,
        frame: &SurfaceFrame,
        mast_world: Vec3,
        coat: crate::SurfaceCoat,
    ) -> Option<(u32, Vec3, (i32, i32))> {
        self.rigs.coat_docked_crane_hull(frame, mast_world, coat)
    }

    pub fn toggle_rig_clamp(
        &mut self,
        strata: &NaturalStrata,
        shafts: &ShaftExcavation,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> (RigClampOutcome, Option<(i32, i32)>) {
        let hit = {
            let sight = DeskSightLine::from_molds(self, strata, shafts, frame, eye);
            self.rigs.nearest_desk_hit(&self.fleet, frame, eye, dir, &sight)
        };
        let Some((mast, RigJoystick::MagLock)) = hit else {
            return (RigClampOutcome::Unchanged, None);
        };
        self.rigs.toggle_clamp_at(&mut self.fleet, strata, shafts, frame, mast)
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
