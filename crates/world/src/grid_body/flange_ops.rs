use glam::Vec3;
use crate::MeshTarget;
use crate::block::GridCell;
use crate::brick_arena::BrickStructure;
use crate::frame::SurfaceFrame;
use crate::relief::{CraftBlueprint, CraftCluster, MoldedStructure, RigArm, RigJoystick};

const BLOCK_STEP: f32 = GridCell::SPAN;

/// Read-only magnetic assembly flange survey over a `MagneticFlange` `GridBody` (`2` fields).
pub struct FlangeSurvey<'a> {
    grid: &'a BrickStructure,
    arm: RigArm,
}

impl<'a> FlangeSurvey<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(grid: &'a BrickStructure, arm: RigArm) -> Self {
        Self { grid, arm }
    }

    pub fn snapshot_at(&self, mast_u: i32, mast_v: i32, gsu: i32, gsv: i32) -> crate::RigSnapshot {
        let uv = crate::SectorSnapshot::pack_uv(mast_u, mast_v, gsu, gsv);
        let craft = CraftCluster::new(self.grid.clone());
        crate::RigSnapshot::new(uv, self.arm.posture_tuple(), craft.snapshot_relative(mast_u, mast_v))
    }

    pub fn occupies_mast_layer(&self, layer_elev: f32) -> bool {
        self.arm.occupies_mast_layer(layer_elev)
    }

    pub fn boom_or_craft_at(&self, mast_u: i32, mast_v: i32, u: i32, v: i32) -> bool {
        self.arm.occupies_boom_cell(mast_u, mast_v, u, v) || self.grid.present_at(u, v)
    }

    pub fn boom_slot_at(&self, mast_u: i32, mast_v: i32, u: i32, v: i32, layer_elev: f32) -> bool {
        let hoist_z = self.arm.hoist_elevation();
        self.arm.hoisted()
            && (u, v) != (mast_u, mast_v)
            && !self.grid.layer_occupied_at(u, v, hoist_z + 0.25)
            && self.arm.occupies_boom_cell(mast_u, mast_v, u, v)
            && (layer_elev - (hoist_z + 0.25)).abs() <= 0.30
    }

    pub fn aimed_empty_boom(&self, mast_u: i32, mast_v: i32, u: i32, v: i32) -> bool {
        self.grid.vacant() && self.arm.occupies_boom_cell(mast_u, mast_v, u, v)
    }

    pub fn mount_first_target(&self, mast_u: i32, mast_v: i32, u: i32, v: i32) -> Option<(i32, i32, f32)> {
        (self.grid.vacant() && self.arm.hoisted() && self.arm.near_boom(mast_u, mast_v, u, v)).then(|| {
            let (eu, ev) = self.arm.gripped_cell(mast_u, mast_v);
            (eu, ev, self.arm.hoist_elevation())
        })
    }

    fn touches_placement(&self, u: i32, v: i32, floor_elev: f32) -> bool {
        let datum = self.grid.datum();
        [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().any(|(du, dv)| {
            self.grid.bricks().inner().any_in_column(u + du, v + dv, |c, _| {
                (c.floor_elev(datum) - floor_elev).abs() <= BLOCK_STEP + 0.12
            })
        })
    }

    fn adjacent_hoisted_floor(&self, u: i32, v: i32) -> Option<f32> {
        let datum = self.grid.datum();
        let mut adj_min = None::<f32>;
        for (du, dv) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            self.grid.bricks().inner().visit_column(u + du, v + dv, |coord, _| {
                let f = coord.floor_elev(datum);
                adj_min = Some(adj_min.map_or(f, |cur| cur.min(f)));
            });
        }
        let adj = adj_min?;
        let mut min_z = f32::MAX;
        self.grid.bricks().inner().visit_occupied_cells(|coord, _| {
            min_z = min_z.min(coord.floor_elev(datum));
        });
        self.arm.above_base(min_z).then_some(adj)
    }

    pub fn resolve_craft_attach(
        &self,
        mast_u: i32,
        mast_v: i32,
        u: i32,
        v: i32,
        ground_top: f32,
        sub: bool,
        raw_floor: f32,
    ) -> Option<f32> {
        if self.grid.vacant() || ((u, v) == (mast_u, mast_v) && self.arm.claw_slot(mast_u, mast_v) != (mast_u, mast_v)) {
            return None;
        }
        let mut floor_elev = if sub { raw_floor } else { raw_floor.max(ground_top) };
        if !self.touches_placement(u, v, floor_elev) {
            if !sub && (floor_elev - ground_top).abs() <= 0.05 {
                floor_elev = self.adjacent_hoisted_floor(u, v)?;
            } else {
                return None;
            }
        }
        while self.grid.layer_occupied_at(u, v, floor_elev + 0.25) {
            floor_elev += if sub { -BLOCK_STEP } else { BLOCK_STEP };
        }
        Some(floor_elev)
    }

    pub fn constrain_at(
        &self,
        mast_u: i32,
        mast_v: i32,
        cell: GridCell,
        planar: (f32, f32),
        h: f32,
        span: (f32, f32),
    ) -> f32 {
        let next_h = self.arm.constrain_footprint((mast_u, mast_v), cell, planar, h, span.0);
        self.grid.constrain_support(cell, planar, next_h, span)
    }

    pub fn occupies_desk_at(&self, mast_u: i32, mast_v: i32, u: i32, v: i32, layer_elev: f32) -> bool {
        self.arm.occupies_desk_at((mast_u, mast_v), u, v, layer_elev)
    }

    pub fn hit_joystick(
        &self,
        mast_u: i32,
        mast_v: i32,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> Option<RigJoystick> {
        if self.arm.reach_steps() <= 0 {
            return None;
        }
        self.arm.geometry().hit_joystick(GridCell::new(mast_u, mast_v), frame, eye, dir)
    }

    pub fn hit_joystick_anchor(
        &self,
        mast_u: i32,
        mast_v: i32,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> Option<(RigJoystick, Vec3)> {
        if self.arm.reach_steps() <= 0 {
            return None;
        }
        self.arm.geometry().hit_joystick_anchor(GridCell::new(mast_u, mast_v), frame, eye, dir)
    }

    pub fn layer_occupied_at(&self, mast_u: i32, mast_v: i32, u: i32, v: i32, layer_elev: f32) -> bool {
        ((u, v) == (mast_u, mast_v) && self.arm.occupies_mast_layer(layer_elev))
            || self.grid.layer_occupied_at(u, v, layer_elev)
    }

    pub fn hit_boom_or_craft(
        &self,
        mast_u: i32,
        mast_v: i32,
        (cu, cv): (i32, i32),
        (u, v): (f32, f32),
        ray_elev: f32,
    ) -> Option<f32> {
        if let Some(craft_top) = self.grid.hit_top_at(cu, cv, u, v, ray_elev) {
            return Some(craft_top);
        }
        if (cu, cv) == (mast_u, mast_v) && self.arm.occupies_mast_layer(ray_elev) {
            return Some(self.arm.mast_ceiling());
        }
        if self.occupies_desk_at(mast_u, mast_v, cu, cv, ray_elev) {
            return Some(self.arm.desk_ceiling());
        }
        self.boom_slot_at(mast_u, mast_v, cu, cv, ray_elev)
            .then_some(self.arm.hoist_elevation() + BLOCK_STEP)
    }

    /// Emits strictly the static ground-anchored crane mast; hoisted vessels present via `VesselSink`.
    pub fn emit_mast(
        &self,
        mast_u: i32,
        mast_v: i32,
        cell: GridCell,
        frame: &SurfaceFrame,
        target: &mut dyn MeshTarget,
    ) -> bool {
        let (u, v) = cell.feed_coordinates(|gu, gv| (gu, gv));
        if (u, v) == (mast_u, mast_v) {
            let lamp = if self.grid.vacant() {
                crate::relief::ClampLamp::Idle
            } else {
                crate::relief::ClampLamp::Docked
            };
            self.arm.geometry_with_lamp(lamp).emit(cell, frame, target);
            true
        } else {
            false
        }
    }

    pub fn capture_blueprint(&self, eu: f32, ev: f32, frame: &SurfaceFrame) -> Option<CraftBlueprint> {
        CraftCluster::new(self.grid.clone()).capture_blueprint(eu, ev, frame)
    }

    /// Presents the hoisted blueprint to `VesselSink` with smooth slew rotation around `mast`.
    pub fn present_vessel(
        &self,
        mast: (i32, i32),
        blueprint: &CraftBlueprint,
        frame: &SurfaceFrame,
        sink: &mut dyn crate::VesselSink,
    ) {
        if blueprint.part_count() == 0 {
            return;
        }
        let origin = frame.point_at(0.25, 0.25, -blueprint.wheel_ground_lift());
        sink.receive_vessel(blueprint, self.arm.slew_pose(mast, origin, frame));
    }
}
