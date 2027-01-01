use glam::{Quat, Vec3};
use crate::block::{BlockMedium, GridCell, WedgeHeading};
use crate::grid_body::{BodyMooring, GridBody};
use crate::relief::{CraftBlueprint, CraftIdentity, CraftPose, VehicleAssembly};

/// Maximum distance (`m`) from a rocket's origin to a vacant boarding bridge for auto-docking.
pub const BOARDING_GATE_RANGE: f32 = 28.0;
const OCCUPIED_GATE_RADIUS_SQ: f32 = 20.25;
const COLLAR_CLEARANCE_M: f32 = 0.08;

/// Immutable world-space pose of one cantilevered orbital station boarding bridge (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardingGate {
    station: CraftIdentity,
    number: u8,
    door_world: Vec3,
    axes: (Vec3, Vec3),
}

impl BoardingGate {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(station: CraftIdentity, number: u8, door_world: Vec3, axes: (Vec3, Vec3)) -> Self {
        Self { station, number, door_world, axes }
    }

    pub const fn station(self) -> CraftIdentity { self.station }
    pub const fn number(self) -> u8 { self.number }
    pub const fn door_world(self) -> Vec3 { self.door_world }
    pub const fn outward(self) -> Vec3 { self.axes.0 }
    pub const fn up(self) -> Vec3 { self.axes.1 }

    /// Computes the exact `CraftPose` aligning `blueprint`'s side hatch flush against this boarding bridge.
    pub fn aligned_craft_pose(self, blueprint: &CraftBlueprint) -> CraftPose {
        let (local_door, local_outward) = HatchAnchor::of(blueprint);
        let target_outward = -self.outward();
        let up = self.up().normalize_or_zero();
        let yaw = Quat::from_rotation_arc(local_outward.normalize_or_zero(), target_outward.normalize_or_zero());
        let upright = Quat::from_rotation_arc((yaw * Vec3::Y).normalize_or_zero(), up);
        let orientation = (upright * yaw).normalize();
        let door_target = self.door_world + self.outward() * COLLAR_CLEARANCE_M;
        let origin = door_target - orientation * local_door;
        let heading = (orientation * Vec3::Z).normalize_or_zero();
        CraftPose::parked(origin, orientation, heading)
    }
}

/// Read-only survey resolving vacant boarding bridge gates across anchored orbital stations (`1` field).
pub struct BoardingGateSurvey<'a> {
    bodies: &'a [GridBody],
}

impl<'a> BoardingGateSurvey<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bodies: &'a [GridBody]) -> Self {
        Self { bodies }
    }

    pub fn collect_gates(&self, out: &mut Vec<BoardingGate>) {
        for body in self.bodies {
            if !matches!(body.mooring(), BodyMooring::OrbitalAnchor) {
                continue;
            }
            let pose = body.pose();
            let up = pose.normal().normalize_or_zero();
            let mut raw: Vec<(i32, i32, Vec3, Vec3)> = Vec::new();
            for part in body.blueprint().parts() {
                if !hatch_medium(part.block_medium()) {
                    continue;
                }
                let (ox, oy, elev_q, stamp) = part.canonical_key();
                if oy.abs() < super::bridges::BRIDGE_TIP_Z {
                    continue;
                }
                let heading = WedgeHeading::from_code(stamp[1] & 0x03);
                let local_out = heading_local_vector(heading);
                let local_door = Vec3::new(
                    (ox as f32) * GridCell::SPAN,
                    (elev_q as f32) * 0.25,
                    (oy as f32) * GridCell::SPAN,
                ) + local_out * (GridCell::SPAN * 0.5);
                let world_door = pose.world_point_at(local_door);
                let world_out = (pose.hull_rotation() * local_out).normalize_or_zero();
                raw.push((oy.signum(), ox, world_door, world_out));
            }
            raw.sort_by_key(|&(side, ox, _, _)| (if side < 0 { 0 } else { 1 }, ox));
            for (idx, (_, _, door_world, outward)) in raw.into_iter().enumerate() {
                out.push(BoardingGate::new(body.identity(), (idx as u8) + 1, door_world, (outward, up)));
            }
        }
    }

    pub fn vacant(&self, gate: BoardingGate) -> bool {
        !self.bodies.iter().any(|body| {
            let Some(link) = body.mooring().docked_link() else { return false };
            link.host() == gate.station()
                && (body.pose().origin() - gate.door_world()).length_squared() <= OCCUPIED_GATE_RADIUS_SQ
        })
    }

    pub fn nearest_vacant(&self, craft_origin: Vec3) -> Option<(BoardingGate, f32)> {
        let mut best: Option<(BoardingGate, f32)> = None;
        for body in self.bodies {
            if !matches!(body.mooring(), BodyMooring::OrbitalAnchor) {
                continue;
            }
            if (body.pose().origin() - craft_origin).length_squared() > 90.0 * 90.0 {
                continue;
            }
            let pose = body.pose();
            let up = pose.normal().normalize_or_zero();
            for part in body.blueprint().parts() {
                if !hatch_medium(part.block_medium()) {
                    continue;
                }
                let (ox, oy, elev_q, stamp) = part.canonical_key();
                if oy.abs() < super::bridges::BRIDGE_TIP_Z {
                    continue;
                }
                let gate_num = gate_number_for(ox, oy);
                let heading = WedgeHeading::from_code(stamp[1] & 0x03);
                let local_out = heading_local_vector(heading);
                let local_door = Vec3::new(
                    (ox as f32) * GridCell::SPAN,
                    (elev_q as f32) * 0.25,
                    (oy as f32) * GridCell::SPAN,
                ) + local_out * (GridCell::SPAN * 0.5);
                let door_world = pose.world_point_at(local_door);
                let outward = (pose.hull_rotation() * local_out).normalize_or_zero();
                let dist = (door_world - craft_origin).length();
                if dist > BOARDING_GATE_RANGE {
                    continue;
                }
                let gate = BoardingGate::new(body.identity(), gate_num, door_world, (outward, up));
                if !self.vacant(gate) {
                    continue;
                }
                if best.is_none_or(|(_, d)| dist < d) {
                    best = Some((gate, dist));
                }
            }
        }
        best
    }

    pub fn dock_assembly(&self, assembly: &VehicleAssembly) -> Option<VehicleAssembly> {
        let (gate, _) = self.nearest_vacant(assembly.origin())?;
        let pose = gate.aligned_craft_pose(assembly.blueprint());
        Some(
            VehicleAssembly::from_blueprint(assembly.blueprint().clone(), pose)
                .with_gate_dock(gate.station(), gate.number(), gate.outward()),
        )
    }
}

pub(crate) fn heading_local_vector(heading: WedgeHeading) -> Vec3 {
    match heading {
        WedgeHeading::North => Vec3::Z,
        WedgeHeading::South => -Vec3::Z,
        WedgeHeading::East => Vec3::X,
        WedgeHeading::West => -Vec3::X,
    }
}

fn hatch_medium(medium: BlockMedium) -> bool {
    matches!(
        medium,
        BlockMedium::CockpitHatch
            | BlockMedium::UnnHatch
            | BlockMedium::BelterHatch
            | BlockMedium::CommercialHatch
    )
}

fn gate_number_for(ox: i32, oy: i32) -> u8 {
    let slot = super::spine::GATE_X_CELLS
        .iter()
        .position(|&gx| gx == ox)
        .unwrap_or(0) as u8;
    if oy < 0 { slot + 1 } else { slot + 6 }
}

/// Stateless projector resolving a `CraftBlueprint`'s side cabin hatch anchor (`0` fields).
pub struct HatchAnchor;

impl HatchAnchor {
    /// Returns `(local_door_floor_center, local_outward_normal)` of `blueprint`'s side cabin hatch.
    pub fn of(blueprint: &CraftBlueprint) -> (Vec3, Vec3) {
        for part in blueprint.parts() {
            if !hatch_medium(part.block_medium()) {
                continue;
            }
            let (ox, oy, elev_q, stamp) = part.canonical_key();
            let heading = WedgeHeading::from_code(stamp[1] & 0x03);
            let outward = heading_local_vector(heading);
            let center = Vec3::new(
                (ox as f32) * GridCell::SPAN,
                (elev_q as f32) * 0.25,
                (oy as f32) * GridCell::SPAN,
            ) + outward * (GridCell::SPAN * 0.5);
            return (center, outward);
        }
        (Vec3::new(0.0, blueprint.seat_floor_offset(), -1.25), -Vec3::Z)
    }
}
