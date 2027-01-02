use glam::Vec3;
use crate::block::GridCell;
use crate::grid_body::DeckDynamics;
use super::blueprint::CraftBlueprint;
use super::identity::CraftIdentity;
use super::pose::CraftPose;

/// Ship-local deck reference frame for unseated astronauts experiencing thrust, spin, or `0 g` mag-boots (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct DeckFrame {
    craft: CraftIdentity,
    pose: CraftPose,
    local_pos: Vec3,
    dynamics: DeckDynamics,
}

impl DeckFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_dynamics(
        craft: CraftIdentity,
        pose: CraftPose,
        local_pos: Vec3,
        dynamics: DeckDynamics,
    ) -> Self {
        Self { craft, pose, local_pos, dynamics }
    }

    pub const fn new(craft: CraftIdentity, pose: CraftPose, local_pos: Vec3, thrust_g: f32) -> Self {
        Self::with_dynamics(craft, pose, local_pos, DeckDynamics::thrust_only(thrust_g))
    }

    pub const fn craft(self) -> CraftIdentity {
        self.craft
    }

    pub const fn pose(self) -> CraftPose {
        self.pose
    }

    pub const fn local_pos(self) -> Vec3 {
        self.local_pos
    }

    pub const fn dynamics(self) -> DeckDynamics {
        self.dynamics
    }

    pub const fn thrust_g(self) -> f32 {
        let ay = self.dynamics.local_proper_accel().y;
        if ay > 0.0 { ay } else { 0.0 }
    }

    pub fn thrust_active(self) -> bool {
        self.thrust_g() > 0.2
    }

    /// Evaluates ship-local fictitious acceleration (`ThrustGravity` + `CentrifugalRing` + `CoriolisDeflection`).
    pub fn local_acceleration(self, local_vel: Vec3) -> Vec3 {
        self.dynamics.fictitious_acceleration(self.local_pos, local_vel)
    }

    /// Converts ship-local fictitious acceleration into world-space acceleration (`m/s^2`).
    pub fn world_acceleration(self, world_vel: Vec3, body_linear_vel: Vec3) -> Vec3 {
        let rot = self.pose.hull_rotation();
        let local_vel = rot.inverse() * (world_vel - body_linear_vel);
        rot * self.local_acceleration(local_vel)
    }

    pub fn deck_up(self) -> Vec3 {
        self.pose.normal().normalize_or_zero()
    }

    /// Evaluates artificial thrust gravity (`m/s^2`) from `CraftPose` vertical main-thruster channel.
    pub fn thrust_from_pose(pose: CraftPose) -> f32 {
        let burn = pose.wheel_spin();
        if burn > 0.05 {
            (burn * 9.81).clamp(0.0, 162.0)
        } else {
            0.0
        }
    }

    /// Probes whether `world_pos` lies inside `blueprint`'s multi-deck cabin envelope at `pose`.
    pub fn probe(
        blueprint: &CraftBlueprint,
        pose: CraftPose,
        world_pos: Vec3,
        player_height: f32,
    ) -> Option<Self> {
        Self::probe_with_dynamics(
            blueprint,
            pose,
            DeckDynamics::thrust_only(Self::thrust_from_pose(pose)),
            world_pos,
            player_height,
            false,
        )
    }

    /// Probes whether `world_pos` lies on or inside a spacefaring craft or orbital `GridBody` deck.
    pub fn probe_with_dynamics(
        blueprint: &CraftBlueprint,
        pose: CraftPose,
        dynamics: DeckDynamics,
        world_pos: Vec3,
        player_height: f32,
        orbital_body: bool,
    ) -> Option<Self> {
        if !orbital_body && !blueprint.spacefaring() {
            return None;
        }
        if blueprint.part_count() == 0 {
            return None;
        }
        let local = pose.local_point_of(world_pos);
        let spatial = blueprint.spatial();
        let foot_y = local.y - player_height;
        if (!spatial.encloses_point(local) && !spatial.encloses_point(local - Vec3::Y * player_height))
            || foot_y > spatial.max_y() + 3.0
        {
            return None;
        }
        let (u, v) = (local.x + 0.25, local.z + 0.25);
        let (cu, cv) = GridCell::at_planar(u, v).feed_coordinates(|gu, gv| (gu, gv));
        let lift = blueprint.wheel_ground_lift();
        let mut deck_below = false;
        let mut in_hatch_threshold = false;
        spatial.visit_region(
            blueprint.parts(),
            (cu - 1, cu + 1),
            (cv - 1, cv + 1),
            |part| {
                if part.block_medium() == crate::block::BlockMedium::BoardingLadder {
                    return false;
                }
                if part.covers_hatch_cell((cu, cv), local.y, lift) {
                    in_hatch_threshold = true;
                    return true;
                }
                if let Some((floor_h, _)) = part.cell_top_at(cu, cv, lift) {
                    if floor_h <= foot_y + 0.75 {
                        deck_below = true;
                    }
                }
                false
            },
        );
        if !deck_below || in_hatch_threshold {
            return None;
        }
        Some(Self::with_dynamics(blueprint.identity(), pose, local, dynamics))
    }
}

/// Focused 3D ship-local hull solidity probe evaluating bulkheads, walls, ceilings, and hatches (`1` field).
pub struct HullVolume<'a> {
    blueprint: &'a CraftBlueprint,
}

impl<'a> HullVolume<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(blueprint: &'a CraftBlueprint) -> Self {
        Self { blueprint }
    }

    /// Evaluates whether `local_point` in ship-local coordinates lies inside a solid hull, bulkhead, or sealed hatch.
    pub fn local_solid(&self, local_point: Vec3) -> bool {
        let spatial = self.blueprint.spatial();
        if !spatial.encloses_point(local_point) {
            return false;
        }
        let (u, v) = (local_point.x + 0.25, local_point.z + 0.25);
        let cell = GridCell::at_planar(u, v).feed_coordinates(|cu, cv| (cu, cv));
        let lift = self.blueprint.wheel_ground_lift();
        let mut hit = false;
        spatial.visit_region(
            self.blueprint.parts(),
            (cell.0 - 1, cell.0 + 1),
            (cell.1 - 1, cell.1 + 1),
            |part| {
                if part.solid_at((u, v), cell, local_point.y, lift) {
                    hit = true;
                    return true;
                }
                false
            },
        );
        hit
    }

    /// Returns whether `local_point` lies inside the approach corridor of an open airlock hatch.
    pub fn open_hatch_approach(&self, local_point: Vec3) -> bool {
        let spatial = self.blueprint.spatial();
        let reach = Vec3::splat(4.2);
        if !spatial.overlaps_box(local_point - reach, local_point + reach) {
            return false;
        }
        let (u, v) = (local_point.x + 0.25, local_point.z + 0.25);
        let (cu, cv) = GridCell::at_planar(u, v).feed_coordinates(|gu, gv| (gu, gv));
        let lift = self.blueprint.wheel_ground_lift();
        let mut hit = false;
        spatial.visit_region(
            self.blueprint.parts(),
            (cu - 9, cu + 9),
            (cv - 9, cv + 9),
            |part| {
                if super::super::PartFootprint::new(part).open_hatch_approach((u, v), local_point.y, lift) {
                    hit = true;
                    return true;
                }
                false
            },
        );
        hit
    }

    /// Resolves ship-local standing support elevation (`floor_top + player_height`) directly without world round-trips.
    pub fn local_floor_y(&self, local_pos: Vec3, player_height: f32) -> Option<f32> {
        let spatial = self.blueprint.spatial();
        if !spatial.encloses_point(local_pos - Vec3::Y * player_height)
            && !spatial.encloses_point(local_pos)
        {
            return None;
        }
        let (u, v) = (local_pos.x + 0.25, local_pos.z + 0.25);
        let cell = GridCell::at_planar(u, v);
        let (cu, cv) = cell.feed_coordinates(|gu, gv| (gu, gv));
        let frac = cell.local_fraction(u, v);
        let lift = self.blueprint.wheel_ground_lift();
        let foot_elev = local_pos.y - player_height;
        let mut top_support: Option<f32> = None;
        spatial.visit_region(
            self.blueprint.parts(),
            (cu - 1, cu + 1),
            (cv - 1, cv + 1),
            |part| {
                let cur = top_support.unwrap_or(f32::NEG_INFINITY);
                if let Some(next) = part.constrain_support_at((cu, cv), frac, lift, cur, (foot_elev, player_height)) {
                    if next.is_finite() {
                        top_support = Some(next);
                    }
                }
                false
            },
        );
        top_support.map(|h| h + player_height)
    }

    /// Resolves ship-local capsule `(a, b, radius)` against all solid blocks and hatch frames, returning push-out vector.
    pub fn resolve_capsule(&self, a: Vec3, b: Vec3, radius: f32) -> Vec3 {
        super::capsule::HullCapsule::new(a, b, radius).resolve_blueprint(self.blueprint)
    }
}
