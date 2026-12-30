use glam::Vec3;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use super::heading::CraneHeading;
use super::mesh::{RigGeometry, RigJoystick, RigMotion};
use super::walkway::RigWalkway;
use super::{BLOCK_STEP, MAX_HOIST_STEPS, MAX_REACH_STEPS, MIN_ROCKET_STEP};

const MIN_HOIST_STEPS: i32 = 0;
const INITIAL_HOIST_STEPS: i32 = 5;
const INITIAL_REACH_STEPS: i32 = MIN_ROCKET_STEP;

/// Geometric posture of a cantilever crane's mast, hoist carriage, telescoping boom, and slew heading (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct RigArm {
    ground_top: f32,
    hoist_steps: i32,
    reach_steps: i32,
    heading: CraneHeading,
}

impl RigArm {
    /// Minimum horizontal step (`2` empty clearance blocks) between vertical mast and closest rocket block.
    pub const MIN_CLEARANCE_STEP: i32 = MIN_ROCKET_STEP;

    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn with_heading(ground_top: f32, hoist_steps: i32, reach_steps: i32, heading: CraneHeading) -> Self {
        Self { ground_top, hoist_steps, reach_steps, heading }
    }

    /// Secondary constructor for a resting crane aligned to a discrete quarter-turn `turn`.
    pub const fn new(ground_top: f32, hoist_steps: i32, reach_steps: i32, turn: u8) -> Self {
        Self::with_heading(ground_top, hoist_steps, reach_steps, CraneHeading::resting(turn))
    }

    pub const fn deployed(ground_top: f32, turn: u8) -> Self {
        Self::new(ground_top, INITIAL_HOIST_STEPS, INITIAL_REACH_STEPS, turn & 3)
    }

    /// Low-profile crane-free magnetic assembly flange (`0.5 m` collar above `ground_top`, `0` boom overhang).
    pub const fn magnetic_flange(ground_top: f32, turn: u8) -> Self {
        Self::new(ground_top, 1, 0, turn & 3)
    }

    pub fn posture_tuple(self) -> (i16, i8, i8, u8) {
        let gq = (self.ground_top * 4.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        (gq, self.hoist_steps.clamp(-16, 64) as i8, self.reach_steps.clamp(-16, 64) as i8, self.heading.committed_turn())
    }

    pub fn from_posture((gq, hs, rs, turn): (i16, i8, i8, u8)) -> Self {
        Self::new((gq as f32) * 0.25, i32::from(hs), i32::from(rs), turn & 3)
    }

    pub fn above_base(&self, floor_elev: f32) -> bool {
        floor_elev > self.ground_top + 0.05
    }

    pub const fn hoisted(&self) -> bool {
        self.hoist_steps > 0
    }

    pub const fn reach_steps(&self) -> i32 {
        self.reach_steps
    }

    pub fn hoist_meters(&self) -> f32 {
        (self.hoist_steps as f32) * BLOCK_STEP
    }

    pub fn reach_meters(&self) -> f32 {
        (self.reach_steps as f32) * BLOCK_STEP
    }

    pub fn slew_degrees(&self) -> i16 {
        (self.heading.visual_angle_rad().to_degrees().round() as i32).rem_euclid(360) as i16
    }

    pub const fn slewing(&self) -> bool {
        self.heading.active()
    }

    pub fn slew_pose(&self, mast: (i32, i32), origin: Vec3, frame: &SurfaceFrame) -> crate::CraftPose {
        let slew_rad = self.heading.slew_angle_rad();
        if slew_rad.abs() <= 1e-5 {
            return crate::CraftPose::parked(origin, frame.orientation(), frame.bitangent());
        }
        let pivot = frame.point_at(mast.0 as f32 * 0.5 + 0.25, mast.1 as f32 * 0.5 + 0.25, 0.0);
        let axis = frame.tangent().cross(frame.bitangent()).normalize_or_zero();
        let rot = glam::Quat::from_axis_angle(axis, slew_rad);
        crate::CraftPose::parked(pivot + rot * (origin - pivot), rot * frame.orientation(), rot * frame.bitangent())
    }

    pub fn kick_lever(&mut self, stick: RigJoystick, delta: i32) {
        self.heading.kick_lever(stick, delta);
    }

    pub fn commit_slew(&mut self, delta: i32) -> Option<i32> {
        self.heading.commit_slew(delta)
    }

    pub fn advance_motion(&mut self, dt: f32) -> (bool, bool) {
        self.heading.advance(dt)
    }

    pub fn settle_motion(&mut self) -> bool {
        self.heading.settle()
    }

    pub fn dock_mast(&mut self, next_ground_top: f32, target_hoist: f32, next_reach: i32) {
        self.ground_top = next_ground_top;
        self.reach_steps = next_reach.clamp(MIN_ROCKET_STEP, MAX_REACH_STEPS);
        let raw_steps = ((target_hoist - next_ground_top) / BLOCK_STEP).round() as i32;
        self.hoist_steps = raw_steps.clamp(1, MAX_HOIST_STEPS);
    }

    pub fn dock_to_step(&mut self, next_reach: i32) {
        self.reach_steps = next_reach.clamp(MIN_ROCKET_STEP, MAX_REACH_STEPS);
    }

    pub fn shift_reach(&mut self, delta: i32) -> i32 {
        let prev = self.reach_steps;
        self.reach_steps = (prev + delta).clamp(MIN_ROCKET_STEP, MAX_REACH_STEPS);
        self.reach_steps - prev
    }

    fn local_planar(&self, mast: (i32, i32), planar: (f32, f32)) -> (f32, f32) {
        let (mx, my) = GridCell::new(mast.0, mast.1).center();
        let (du, dv) = self.step_vectors();
        let (rx, ry) = (planar.0 - mx, planar.1 - my);
        let (fu, fv) = (du as f32, dv as f32);
        (rx * fu + ry * fv, rx * (-fv) + ry * fu)
    }

    fn walkway(&self) -> RigWalkway {
        let arm_len = (self.reach_steps as f32) * BLOCK_STEP - 0.25;
        RigWalkway::new(self.ground_top, self.hoist_elevation(), arm_len, self.reach_steps)
    }

    pub fn occupies_desk_at(&self, mast: (i32, i32), u: i32, v: i32, layer_elev: f32) -> bool {
        let (fwd, lat) = self.local_planar(mast, GridCell::new(u, v).center());
        self.walkway().occupies_desk(fwd, lat, layer_elev)
    }

    pub fn occupies_ladder_cell(&self, mast: (i32, i32), u: i32, v: i32, layer_elev: f32) -> bool {
        if self.reach_steps <= 0 {
            return false;
        }
        let (du, dv) = self.step_vectors();
        let (lu, lv) = (-dv, du);
        let ladder_col = (u == mast.0 + lu && v == mast.1 + lv)
            || (u == mast.0 + 2 * lu && v == mast.1 + 2 * lv);
        ladder_col && layer_elev >= self.ground_top - 0.05 && layer_elev <= self.hoist_elevation() + 0.25
    }

    pub fn hit_rig_top(&self, mast: (i32, i32), planar: (f32, f32), ray_elev: f32) -> Option<f32> {
        let (fwd, lat) = self.local_planar(mast, planar);
        self.walkway().hit_top(fwd, lat, ray_elev)
    }

    pub fn constrain_footprint(
        &self,
        mast: (i32, i32),
        _cell: GridCell,
        planar: (f32, f32),
        support_h: f32,
        foot_elev: f32,
    ) -> f32 {
        let (fwd, lat) = self.local_planar(mast, planar);
        self.walkway().constrain_support(fwd, lat, support_h, foot_elev)
    }

    pub fn reset(&mut self) {
        self.hoist_steps = INITIAL_HOIST_STEPS;
        self.reach_steps = INITIAL_REACH_STEPS;
    }

    pub fn reset_reach(&mut self) {
        self.reach_steps = INITIAL_REACH_STEPS;
    }

    pub const fn step_vectors(&self) -> (i32, i32) {
        match self.heading.committed_turn() {
            0 => (1, 0),
            1 => (0, 1),
            2 => (-1, 0),
            _ => (0, -1),
        }
    }

    pub const fn hoist_elevation(&self) -> f32 {
        self.ground_top + (self.hoist_steps as f32) * BLOCK_STEP
    }

    pub fn mast_ceiling(&self) -> f32 {
        if self.reach_steps <= 0 {
            self.hoist_elevation() + 0.65
        } else {
            self.walkway().tower_top()
        }
    }

    pub const fn ground_top(&self) -> f32 {
        self.ground_top
    }

    pub fn mast_world(&self, mast: (i32, i32), frame: &SurfaceFrame) -> Vec3 {
        let (mx, my) = GridCell::new(mast.0, mast.1).center();
        frame.point_at(mx, my, self.ground_top)
    }

    pub fn dock_distance(&self, mast: (i32, i32), probe: Vec3, frame: &SurfaceFrame) -> Option<f32> {
        if self.reach_steps <= 0 || self.slewing() {
            return None;
        }
        let mast_world = self.mast_world(mast, frame);
        let (mu, mv) = frame.decompose(mast_world);
        let (pu, pv) = frame.decompose(probe);
        let (du, dv) = (pu - mu, pv - mv);
        let (su, sv) = self.step_vectors();
        let forward = du * (su as f32) + dv * (sv as f32);
        let lateral = (du * (sv as f32) - dv * (su as f32)).abs();
        if forward <= 0.0 || forward < lateral {
            return None;
        }
        let planar = du.hypot(dv);
        let vert = frame.elevation_of(probe) - frame.elevation_of(mast_world);
        let ok = planar <= super::MAX_CRANE_DOCK_RADIUS && (-1.5..=super::MAX_CRANE_DOCK_ALTITUDE).contains(&vert);
        ok.then_some(planar)
    }

    pub fn geometry(&self) -> RigGeometry {
        self.geometry_with_lamp(super::mesh::ClampLamp::Idle)
    }

    pub fn geometry_with_lamp(&self, lamp: super::mesh::ClampLamp) -> RigGeometry {
        RigGeometry::with_motion(
            self.ground_top,
            self.hoist_elevation(),
            self.reach_steps,
            RigMotion::with_lamp(
                self.heading.visual_angle_rad(),
                self.heading.active(),
                self.heading.lever_tilts(),
                lamp,
            ),
        )
    }

    pub const fn gripped_cell(&self, mast_u: i32, mast_v: i32) -> (i32, i32) {
        let (du, dv) = self.step_vectors();
        (mast_u + du * self.reach_steps, mast_v + dv * self.reach_steps)
    }

    pub const fn claw_slot(&self, mast_u: i32, mast_v: i32) -> (i32, i32) {
        let (du, dv) = self.step_vectors();
        let step = self.reach_steps - 1;
        (mast_u + du * step, mast_v + dv * step)
    }

    pub const fn occupies_boom_cell(&self, mast_u: i32, mast_v: i32, u: i32, v: i32) -> bool {
        let (du, dv) = self.step_vectors();
        let mut step = 0;
        while step <= self.reach_steps {
            if u == mast_u + du * step && v == mast_v + dv * step {
                return true;
            }
            step += 1;
        }
        false
    }

    pub const fn near_boom(&self, mast_u: i32, mast_v: i32, u: i32, v: i32) -> bool {
        let (du, dv) = self.step_vectors();
        let mut step = 0;
        while step <= self.reach_steps {
            let (bu, bv) = (mast_u + du * step, mast_v + dv * step);
            if (u - bu).abs() <= 1 && (v - bv).abs() <= 1 {
                return true;
            }
            step += 1;
        }
        false
    }

    pub fn occupies_mast_layer(&self, layer_elev: f32) -> bool {
        layer_elev >= self.ground_top - 0.05 && layer_elev <= self.mast_ceiling()
    }

    pub fn clamped_step_delta(&self, delta_steps: i32) -> f32 {
        let target = (self.hoist_steps + delta_steps).clamp(MIN_HOIST_STEPS, MAX_HOIST_STEPS);
        ((target - self.hoist_steps) as f32) * BLOCK_STEP
    }

    pub fn apply_vertical_shift(&mut self, dz: f32) {
        let delta_steps = (dz / BLOCK_STEP).round() as i32;
        self.hoist_steps = (self.hoist_steps + delta_steps).clamp(MIN_HOIST_STEPS, MAX_HOIST_STEPS);
    }
}
