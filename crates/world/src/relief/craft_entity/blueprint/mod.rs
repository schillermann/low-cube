mod digest;
mod mcrn_dart;
mod mount;
mod optics;
mod readiness;
mod screen;
mod silhouette;
mod wire_primitives;
mod wireframe;
use glam::Vec3;
use crate::block::{BlockMedium, ConsoleOrrery};
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::craft_cluster::CraftCluster;
use super::super::vehicle_assembly::{
    CargoBallast, CockpitAxes, ConsoleGyroStage, FusionTorchStage, HullBallast, ImpulseStage,
    MainBellStage, PilotOrder, RigidImpulse, ScalableBellStage, VehiclePart, VernierAttitudeStage,
};
use super::identity::CraftIdentity;
use super::pose::CraftPose;
use self::digest::HullDigest;
pub use self::mcrn_dart::McrnDartBlueprint;
pub use self::mount::{HullOptic, OpticMount};
use self::optics::BlueprintOptics;
pub(in crate::relief::craft_entity) use self::optics::ShiftedMeshTarget;
pub use self::readiness::{LaunchReadiness, LaunchTriptych};
pub use self::screen::{BlueprintScreen, CockpitScreen};
pub use self::wire_primitives::{
    CellRole, ExhaustJet, JetTone, WireframeCell, MAX_EXHAUST_JETS, MAX_WIRE_CELLS, MAX_WIRE_EDGES,
};
pub use self::wireframe::HullWireframe;
const MAX_BLUEPRINT_PARTS: usize = 512;

/// Immutable structural block layout of a vehicle registered once per `CraftIdentity` (`3` fields).
#[derive(Clone, Debug, PartialEq)]
pub struct CraftBlueprint {
    identity: CraftIdentity,
    parts: Vec<VehiclePart>,
    digest: HullDigest,
}

impl CraftBlueprint {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_digest(identity: CraftIdentity, parts: Vec<VehiclePart>, digest: HullDigest) -> Self {
        Self { identity, parts, digest }
    }

    /// Secondary constructor computing `O(1)` `HullDigest` metrics once at blueprint creation.
    pub fn new(identity: CraftIdentity, parts: Vec<VehiclePart>) -> Self {
        let digest = HullDigest::of(&parts);
        Self::from_digest(identity, parts, digest)
    }

    pub fn commission(origin: Vec3, parts: Vec<VehiclePart>) -> Self {
        let id = if parts.is_empty() {
            CraftIdentity::unassigned()
        } else {
            CraftIdentity::from_parts(origin, &parts)
        };
        Self::new(id, parts)
    }

    pub const fn identity(&self) -> CraftIdentity { self.identity }
    pub fn part_count(&self) -> usize { self.parts.len() }
    pub fn drivable(&self) -> bool { !self.parts.is_empty() }
    pub const fn spacefaring(&self) -> bool { self.digest.spacefaring() }
    pub fn fusion_equipped(&self) -> bool { self.parts.iter().any(VehiclePart::fusion_torch) }
    pub fn attitude_capable(&self) -> bool { self.parts.iter().any(VehiclePart::attitude_pod) }
    pub fn aerospace_framed(&self) -> bool {
        self.parts.iter().any(|p| p.block_medium().aerospace_hull())
    }
    pub fn thermal_shielded(&self) -> bool {
        self.parts.iter().any(|p| p.block_medium().thermal_shielded())
    }

    pub fn tally_media(&self, mut sink: impl FnMut(BlockMedium)) {
        for part in &self.parts {
            sink(part.block_medium());
        }
    }

    pub(crate) fn to_face_cluster(&self, frame: &SurfaceFrame) -> CraftCluster {
        let flip_v = frame.tangent().cross(frame.bitangent()).dot(frame.normal()) > 0.0;
        let v_sign = if flip_v { -1 } else { 1 };
        let mut craft = CraftCluster::untouched();
        for part in &self.parts {
            part.insert_rigid(v_sign, flip_v, &mut craft);
        }
        craft
    }

    pub fn camera_equipped(&self) -> bool {
        if self.spacefaring() {
            self.parts.iter().any(VehiclePart::rocket_camera)
        } else {
            self.parts.iter().any(VehiclePart::camera_equipped)
        }
    }

    pub fn push_camera_views(&self, pose: CraftPose, out: &mut Vec<HullOptic>) {
        BlueprintOptics::new(self).push_views(pose, out);
    }

    pub(in crate::relief) fn mass_center(&self, lift: f32, frame: &SurfaceFrame) -> Vec3 {
        let (weighted, total_mass) = self.parts.iter().fold((Vec3::ZERO, 0.0f32), |(sum, m_acc), p| {
            let m = p.part_mass();
            (sum + p.world_mass_center(lift, frame) * m, m_acc + m)
        });
        if total_mass > 1e-5 { weighted / total_mass } else { Vec3::ZERO }
    }

    pub(in crate::relief) fn rcs_demands(
        &self,
        order: &PilotOrder,
        pose: CraftPose,
        frame: &SurfaceFrame,
    ) -> (Vec3, Vec3) {
        let axes = CockpitAxes::from_pose(pose);
        let raw_lin = order.world_linear(axes);
        let lift_dir = frame.normal().normalize_or_zero();
        let main_lifting = order.vertical_burn() > 0.02 && self.parts.iter().any(VehiclePart::main_bell);
        let rcs_lin = if main_lifting {
            raw_lin - lift_dir * raw_lin.dot(lift_dir).max(0.0)
        } else {
            raw_lin
        };
        (rcs_lin, order.world_torque(axes))
    }

    pub fn sample_impulse(&self, order: &PilotOrder, pose: CraftPose) -> RigidImpulse {
        self.sample_loaded_impulse(order, pose, 0.0)
    }

    pub fn sample_loaded_impulse(&self, order: &PilotOrder, pose: CraftPose, cargo_mass: f32) -> RigidImpulse {
        if self.parts.is_empty() {
            return RigidImpulse::zero();
        }
        let car_frame = pose.surface_frame();
        let lift = self.wheel_ground_lift();
        let com = self.mass_center(lift, &car_frame);
        let axes = CockpitAxes::from_pose(pose);
        let hull = (&self.parts[..], &car_frame);
        let trim = (lift, com);
        let cmd = (*order, axes);
        let ballast = CargoBallast::new(HullBallast::new(hull.0, hull.1, trim), cargo_mass);
        let gyro = ConsoleGyroStage::new(ballast, hull.0, cmd);
        let bell = MainBellStage::new(gyro, hull, trim, cmd);
        let scaled = ScalableBellStage::new(bell, hull, trim, cmd);
        let fusion = FusionTorchStage::new(scaled, hull, trim, cmd);
        VernierAttitudeStage::new(fusion, hull, trim, cmd).resolve()
    }

    pub fn sample_wireframe(&self, order: &PilotOrder, pose: CraftPose) -> HullWireframe {
        HullWireframe::sample(self, order, pose)
    }

    pub fn sample_thruster_jets(&self, order: &PilotOrder, pose: CraftPose) -> HullWireframe {
        HullWireframe::sample_jets(self, order, pose)
    }

    pub fn parts(&self) -> &[VehiclePart] { &self.parts }
    pub fn into_parts(self) -> Vec<VehiclePart> { self.parts }

    pub const fn wheel_ground_lift(&self) -> f32 {
        self.digest.wheel_lift()
    }

    pub fn seat_floor_offset(&self) -> f32 {
        let helm_floor = self.parts.iter().find_map(VehiclePart::helm_floor);
        let seat_off = if let Some(hf) = helm_floor {
            self.parts
                .iter()
                .filter_map(VehiclePart::origin_seat_floor)
                .min_by(|a, b| (a - hf).abs().total_cmp(&(b - hf).abs()))
                .unwrap_or(0.0)
        } else {
            self.parts
                .iter()
                .filter_map(VehiclePart::origin_seat_floor)
                .fold(0.0f32, f32::max)
        };
        seat_off + self.wheel_ground_lift()
    }

    pub fn wheel_radius(&self) -> f32 {
        self.parts.iter().filter_map(VehiclePart::wheel_radius).fold(0.0f32, f32::max).max(0.16)
    }

    pub fn hull_envelope(&self) -> (f32, f32) {
        let lift = self.wheel_ground_lift();
        let part_top = self.parts.iter().filter_map(|p| p.any_ceiling(lift).map(|(_, c)| c + 0.15)).fold(0.5f32, f32::max);
        let hull_top = part_top.max(self.seat_floor_offset() + 1.35);
        let mut bounds = (0, 0, 0, 0);
        for part in &self.parts {
            part.expand_span((1, 0, 0, 1), &mut bounds);
        }
        let max_cell = bounds.0.abs().max(bounds.1.abs()).max(bounds.2.abs()).max(bounds.3.abs()) as f32;
        (hull_top, (max_cell * 0.5 + 0.35).max(0.55))
    }

    pub fn passenger_seat_along_ray(&self, pose: CraftPose, eye: Vec3, direction: Vec3) -> Option<Vec3> {
        super::spatial::PosedHull::new(self, pose).passenger_seat_along_ray(eye, direction)
    }

    pub fn constrain_at(&self, pose: CraftPose, position: Vec3, player_height: f32) -> Option<Vec3> {
        super::spatial::PosedHull::new(self, pose).constrain_at(position, player_height)
    }

    pub(crate) fn clamped_seat(
        &self,
        raw_seat: (i32, i32),
        basis: (i32, i32, i32, i32),
        half_cells: i32,
    ) -> (i32, i32) {
        if half_cells < 8 {
            return raw_seat;
        }
        let mut bounds = (0, 0, 0, 0);
        for part in &self.parts {
            part.expand_span(basis, &mut bounds);
        }
        (
            raw_seat.0.clamp(-half_cells - bounds.0, half_cells - 1 - bounds.1),
            raw_seat.1.clamp(-half_cells - bounds.2, half_cells - 1 - bounds.3),
        )
    }

    pub fn emit_at(&self, pose: CraftPose, target: &mut dyn MeshTarget) {
        let car_frame = pose.surface_frame();
        let shift = pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let lift = self.wheel_ground_lift();
        let space = self.spacefaring();
        let com = if space { self.mass_center(lift, &car_frame) } else { Vec3::ZERO };
        let order = PilotOrder::from_pose_motion(pose.wheel_spin(), pose.steer_turn());
        let (rcs_lin, rcs_torque) = if space {
            self.rcs_demands(&order, pose, &car_frame)
        } else {
            (Vec3::ZERO, Vec3::ZERO)
        };
        {
            let mut shifted = ShiftedMeshTarget::new(shift, target);
            let (top_col, wall_col) = (Vec3::new(0.45, 0.30, 0.17), Vec3::new(0.41, 0.27, 0.15));
            for part in &self.parts {
                if !space || !part.emit_space_kinematic(lift, &car_frame, com, &order, rcs_lin, rcs_torque, &mut shifted) {
                    part.emit_driven(lift, pose.wheel_spin(), pose.steer_turn(), &car_frame, top_col, wall_col, &mut shifted);
                }
            }
        }
        for part in &self.parts {
            if let Some(base) = part.console_base_at(lift, &car_frame) {
                ConsoleOrrery::new(pose.origin(), shift + base, (pose.heading(), pose.normal())).emit(target);
            }
        }
    }

    pub fn emit_local_hull(&self, target: &mut dyn MeshTarget) {
        super::spatial::PosedHull::emit_local(self, target);
    }

    pub fn emit_stationary_hull(&self, target: &mut dyn MeshTarget) {
        super::spatial::PosedHull::emit_local_stationary(self, target);
    }

    /// Deterministic `O(1)` 64-bit FNV-1a fingerprint detecting block edits, coats, or Expanse hatch stage changes.
    pub const fn hull_fingerprint(&self) -> u64 {
        self.digest.fingerprint()
    }

    pub fn emit_kinematic_parts(&self, pose: CraftPose, target: &mut dyn MeshTarget) {
        super::spatial::PosedHull::new(self, pose).emit_kinematic(target);
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        self.identity.inscribe(out);
        let count = self.parts.len().min(MAX_BLUEPRINT_PARTS);
        out.extend_from_slice(&(count as u16).to_le_bytes());
        for part in self.parts.iter().take(count) {
            part.inscribe(out);
        }
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 10 {
            return None;
        }
        let (identity, _) = CraftIdentity::decode(&bytes[0..8])?;
        let count = u16::from_le_bytes(bytes[8..10].try_into().ok()?) as usize;
        if count == 0 || count > MAX_BLUEPRINT_PARTS {
            return None;
        }
        let mut cursor = 10;
        let mut parts = Vec::with_capacity(count);
        for _ in 0..count {
            let (part, used) = VehiclePart::decode(&bytes[cursor..])?;
            parts.push(part);
            cursor += used;
        }
        Some((Self::new(identity, parts), cursor))
    }
}
