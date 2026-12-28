mod damage;
mod impulse;
mod part;

use glam::{Quat, Vec3};
use crate::MeshTarget;
use super::craft_entity::{
    BlueprintScreen, CockpitScreen, CraftBlueprint, CraftIdentity, CraftPose, HullOptic,
    HullWireframe, LaunchReadiness, LaunchTriptych, OpticMount, PosedHull,
};
pub use self::damage::{HullBreachState, HullStress};
pub(in crate::relief) use self::impulse::{
    CraftPropulsion, MAX_FUSION_ACCEL, MAX_KEEL_FUSION_ACCEL, MAX_THRUST_ACCEL, MIN_CRAFT_MASS,
};
pub use self::impulse::{AttitudeGuidance, CockpitAxes, PilotOrder, RigidImpulse};
pub(crate) use self::part::dock::PartFootprint;
pub use self::part::VehiclePart;

/// Polymorphic mounted cockpit flatscreen feed preserved when perched on a stationary docked seat (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PerchedOptic {
    Absent,
    Mounted(CockpitScreen, (Vec3, Vec3, Vec3)),
}

/// Polymorphic mounted lower-bulkhead launch triptych preserved when perched (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PerchedTriptych {
    Absent,
    Mounted(LaunchTriptych),
}

/// Polymorphic mooring state distinguishing a free-moving vehicle from a rocket clamped to a crane mast (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CraftMooring {
    Free,
    CraneClamped(Vec3),
}

/// Cohesive cockpit flatscreen and launch-triptych mounts keeping `VehicleAssembly` within 4 fields (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CockpitMounts {
    optic: PerchedOptic,
    triptych: PerchedTriptych,
}

impl CockpitMounts {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(optic: PerchedOptic, triptych: PerchedTriptych) -> Self {
        Self { optic, triptych }
    }

    pub const fn absent() -> Self {
        Self::new(PerchedOptic::Absent, PerchedTriptych::Absent)
    }
}

/// Drivable multi-block vehicle assembly uniting its `CraftBlueprint`, `CraftPose`, cockpit mounts, and crane mooring (`4` fields).
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleAssembly {
    blueprint: CraftBlueprint,
    pose: CraftPose,
    mounts: CockpitMounts,
    mooring: CraftMooring,
}

impl VehicleAssembly {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(
        blueprint: CraftBlueprint,
        pose: CraftPose,
        mounts: CockpitMounts,
        mooring: CraftMooring,
    ) -> Self {
        Self { blueprint, pose, mounts, mooring }
    }

    pub const fn from_blueprint(blueprint: CraftBlueprint, pose: CraftPose) -> Self {
        Self::from_parts(blueprint, pose, CockpitMounts::absent(), CraftMooring::Free)
    }

    /// Secondary constructor commissioning a vehicle assembly from components and initial orientation.
    pub fn new(origin: Vec3, orientation: Quat, heading: Vec3, parts: Vec<VehiclePart>) -> Self {
        Self::from_blueprint(CraftBlueprint::commission(origin, parts), CraftPose::parked(origin, orientation, heading))
    }

    /// Secondary constructor preserving an existing `CraftIdentity` when re-boarding a parked vehicle.
    pub fn with_identity(
        identity: CraftIdentity,
        origin: Vec3,
        orientation: Quat,
        heading: Vec3,
        parts: Vec<VehiclePart>,
    ) -> Self {
        let bp = if identity.assigned() {
            CraftBlueprint::new(identity, parts)
        } else {
            CraftBlueprint::commission(origin, parts)
        };
        Self::from_blueprint(bp, CraftPose::parked(origin, orientation, heading))
    }

    pub const fn identity(&self) -> CraftIdentity { self.blueprint.identity() }
    pub const fn blueprint(&self) -> &CraftBlueprint { &self.blueprint }
    pub const fn pose(&self) -> CraftPose { self.pose }
    pub fn into_blueprint_pose(self) -> (CraftBlueprint, CraftPose) { (self.blueprint, self.pose) }
    pub const fn origin(&self) -> Vec3 { self.pose.origin() }
    pub const fn heading(&self) -> Vec3 { self.pose.heading() }
    pub fn normal(&self) -> Vec3 { self.pose.normal() }
    pub fn drivable(&self) -> bool { self.blueprint.drivable() }
    pub fn spacefaring(&self) -> bool { self.blueprint.spacefaring() }
    pub fn fusion_equipped(&self) -> bool { self.blueprint.fusion_equipped() }
    pub fn attitude_capable(&self) -> bool { self.blueprint.attitude_capable() }
    pub fn aerospace_framed(&self) -> bool { self.blueprint.aerospace_framed() }
    pub fn thermal_shielded(&self) -> bool { self.blueprint.thermal_shielded() }
    pub fn hull_breach(&self) -> HullBreachState { self.blueprint.hull_breach() }

    /// Degrades lower/outer hull plating on a hard landing and refreshes blueprint digest.
    pub fn apply_touchdown_impact(&mut self, impact_speed_mps: f32) -> usize {
        self.blueprint.apply_touchdown_impact(impact_speed_mps)
    }

    /// Degrades unshielded outer hull plating during high-speed atmospheric entry and refreshes blueprint digest.
    pub fn apply_reentry_heat(&mut self, speed_mps: f32, density: f32) -> usize {
        self.blueprint.apply_reentry_heat(speed_mps, density)
    }
    pub fn camera_equipped(&self) -> bool { self.blueprint.camera_equipped() }
    pub fn push_camera_views(&self, out: &mut Vec<HullOptic>) { self.blueprint.push_camera_views(self.pose, out); }
    pub fn cockpit_screen(&self) -> Option<CockpitScreen> { BlueprintScreen::new(&self.blueprint).resolve(self.pose) }

    pub fn cockpit_screen_feed(&self) -> Option<(CockpitScreen, (Vec3, Vec3, Vec3))> {
        if let Some(screen) = self.cockpit_screen() {
            let mut views = Vec::new();
            self.push_camera_views(&mut views);
            let nose = views
                .into_iter()
                .find(|v| matches!(v.transfer(|_, _, _, m| m), OpticMount::RocketNose))?;
            return Some((screen, nose.transfer(|eye, fwd, up, _| (eye, fwd, up))));
        }
        match self.mounts.optic {
            PerchedOptic::Mounted(screen, ray) => Some((screen, ray)),
            PerchedOptic::Absent => None,
        }
    }

    pub fn launch_triptych(&self) -> Option<LaunchTriptych> {
        LaunchTriptych::resolve(&self.blueprint, self.pose).or(match self.mounts.triptych {
            PerchedTriptych::Mounted(triptych) => Some(triptych),
            PerchedTriptych::Absent => None,
        })
    }

    pub fn launch_readiness(&self, cargo_mass: f32, gravity: f32) -> LaunchReadiness {
        LaunchReadiness::sampled(&self.blueprint, self.pose, cargo_mass, gravity)
    }

    pub const fn crane_clamped(&self) -> bool {
        matches!(self.mooring, CraftMooring::CraneClamped(_))
    }

    pub const fn clamped_mast(&self) -> Option<Vec3> {
        match self.mooring {
            CraftMooring::CraneClamped(mast) => Some(mast),
            CraftMooring::Free => None,
        }
    }

    pub fn with_crane_clamp(self, mast_world: Vec3) -> Self {
        Self::from_parts(self.blueprint, self.pose, self.mounts, CraftMooring::CraneClamped(mast_world))
    }

    pub fn released_from_crane(self) -> Self {
        Self::from_parts(self.blueprint, self.pose, self.mounts, CraftMooring::Free)
    }

    pub fn with_perched_optic(self, perched_optic: PerchedOptic) -> Self {
        Self::from_parts(
            self.blueprint,
            self.pose,
            CockpitMounts::new(perched_optic, self.mounts.triptych),
            self.mooring,
        )
    }

    pub fn with_perched_triptych(self, triptych: Option<LaunchTriptych>) -> Self {
        let perched = triptych.map_or(PerchedTriptych::Absent, PerchedTriptych::Mounted);
        Self::from_parts(
            self.blueprint,
            self.pose,
            CockpitMounts::new(self.mounts.optic, perched),
            self.mooring,
        )
    }

    pub fn with_motion(self, wheel_spin: f32, steer_turn: f32) -> Self {
        Self::from_parts(
            self.blueprint,
            self.pose.with_motion(wheel_spin, steer_turn),
            self.mounts,
            self.mooring,
        )
    }
    pub fn visit_hull_soles(&self, pose: CraftPose, visitor: impl FnMut(Vec3)) {
        PosedHull::new(&self.blueprint, pose).visit_soles(visitor);
    }
    pub fn sample_impulse(&self, order: &PilotOrder) -> RigidImpulse { self.blueprint.sample_impulse(order, self.pose) }
    pub fn sample_loaded_impulse(&self, order: &PilotOrder, cargo_mass: f32) -> RigidImpulse {
        self.blueprint.sample_loaded_impulse(order, self.pose, cargo_mass)
    }
    pub fn sample_wireframe(&self, order: &PilotOrder) -> HullWireframe { self.blueprint.sample_wireframe(order, self.pose) }
    pub fn sample_thruster_jets(&self, order: &PilotOrder) -> HullWireframe { self.blueprint.sample_thruster_jets(order, self.pose) }
    pub fn seat_floor_offset(&self) -> f32 { self.blueprint.seat_floor_offset() }
    pub fn wheel_radius(&self) -> f32 { self.blueprint.wheel_radius() }
    pub fn hull_envelope(&self) -> (f32, f32) { self.blueprint.hull_envelope() }

    pub fn perch_shell(&self) -> Self {
        let optic = self
            .cockpit_screen_feed()
            .map_or(PerchedOptic::Absent, |(s, r)| PerchedOptic::Mounted(s, r));
        let triptych = self.launch_triptych();
        let seat_off = self.seat_floor_offset();
        Self::new(
            self.pose.origin() + self.pose.normal() * seat_off,
            self.pose.hull_rotation(),
            self.pose.heading(),
            Vec::new(),
        )
        .with_perched_optic(optic)
        .with_perched_triptych(triptych)
    }

    pub fn steer(&mut self, delta_yaw: f32) {
        self.pose = self.pose.steered(delta_yaw);
    }

    pub fn rotate_3d(&mut self, rot: Quat) {
        self.pose = self.pose.rotated(rot);
    }

    pub fn translate_to(&mut self, next_origin: Vec3) {
        self.pose = self.pose.with_origin(next_origin);
    }

    pub fn relocate(&mut self, next_origin: Vec3, next_up: Vec3) {
        self.pose = self.pose.relocated(next_origin, next_up);
    }

    pub fn interpolated(&self, target: &Self, alpha: f32) -> Self {
        Self::from_blueprint(target.blueprint.clone(), self.pose.interpolated(target.pose, alpha))
    }

    pub fn crash_couch_equipped(&self) -> bool {
        self.blueprint.parts().iter().any(|p| p.block_medium() == crate::block::BlockMedium::CrashCouch)
    }

    pub fn thermal_fin_count(&self) -> u32 {
        self.blueprint
            .parts()
            .iter()
            .filter(|p| p.block_medium() == crate::block::BlockMedium::ThermalFin)
            .count() as u32
    }

    pub fn emit(&self, target: &mut dyn MeshTarget) {
        self.blueprint.emit_at(self.pose.with_motion(0.0, 0.0), target);
    }

    pub fn emit_driven(&self, wheel_spin: f32, steer_turn: f32, target: &mut dyn MeshTarget) {
        self.blueprint.emit_at(self.pose.with_motion(wheel_spin, steer_turn), target);
    }

    pub fn emit_driven_at(&self, render_origin: Vec3, wheel_spin: f32, steer_turn: f32, target: &mut dyn MeshTarget) {
        self.blueprint.emit_at(
            self.pose.with_origin(render_origin).with_motion(wheel_spin, steer_turn),
            target,
        );
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        self.blueprint.inscribe(out);
        self.pose.inscribe(out);
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        let (blueprint, bp_used) = CraftBlueprint::decode(bytes)?;
        let (pose, pose_used) = CraftPose::decode(&bytes[bp_used..])?;
        Some((Self::from_blueprint(blueprint, pose), bp_used + pose_used))
    }
}
