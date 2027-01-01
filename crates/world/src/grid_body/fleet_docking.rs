use glam::Vec3;
use crate::relief::{CraftIdentity, VehicleAssembly};
use super::docking::DockingClamp;
use super::GridBody;

/// Collaborator coupling, propagating, and separating `2×2×1` `DockingRing`-linked `GridBody`s (`1` field).
pub struct FleetDockyard<'a> {
    bodies: &'a mut Vec<GridBody>,
}

impl<'a> FleetDockyard<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(bodies: &'a mut Vec<GridBody>) -> Self {
        Self { bodies }
    }

    pub fn couple_nearby(&mut self) -> bool {
        if self.bodies.len() < 2 {
            return false;
        }
        let clamp = DockingClamp::orbital();
        let mut coupled_any = false;
        for i in 0..self.bodies.len() {
            for j in (i + 1)..self.bodies.len() {
                if !self.bodies[i].mooring().free_moving() || !self.bodies[j].mooring().free_moving() {
                    continue;
                }
                let (mut ports_i, mut ports_j) = (Vec::new(), Vec::new());
                self.bodies[i].collect_docking_ports(&mut ports_i);
                self.bodies[j].collect_docking_ports(&mut ports_j);
                let mut match_found = None;
                'port_scan: for &pi in &ports_i {
                    for &pj in &ports_j {
                        if let Some(res) = clamp.try_couple(
                            pi,
                            self.bodies[i].motion(),
                            self.bodies[i].total_mass_kg(),
                            pj,
                            self.bodies[j].motion(),
                            self.bodies[j].total_mass_kg(),
                        ) {
                            match_found = Some(res);
                            break 'port_scan;
                        }
                    }
                }
                if let Some((host_m, link, guest_m)) = match_found {
                    self.bodies[i].apply_motion(host_m);
                    self.bodies[j].lock_to_port(link, guest_m);
                    coupled_any = true;
                }
            }
        }
        coupled_any
    }

    pub fn propagate_docked(&mut self) {
        for _pass in 0..2 {
            for idx in 0..self.bodies.len() {
                let Some(link) = self.bodies[idx].mooring().docked_link() else { continue };
                let Some(host) = self.bodies.iter().find(|b| b.identity() == link.host()) else { continue };
                let host_motion = host.motion();
                let cur_pose = self.bodies[idx].pose();
                let synced = link.synced_motion(host_motion, cur_pose);
                self.bodies[idx].apply_motion(synced);
            }
        }
    }

    pub fn undock(&mut self, guest_id: CraftIdentity) -> bool {
        let Some(guest_idx) = self.bodies.iter().position(|b| b.identity() == guest_id) else {
            return false;
        };
        let Some(link) = self.bodies[guest_idx].mooring().docked_link() else {
            return false;
        };
        let sep_dir = self
            .bodies
            .iter()
            .find(|b| b.identity() == link.host())
            .map_or(Vec3::Y, |h| {
                (self.bodies[guest_idx].pose().origin() - h.pose().origin()).normalize_or_zero()
            });
        self.bodies[guest_idx].undock(sep_dir * 0.40)
    }

    /// Removes and returns a drivable `VehicleAssembly` matching `craft` by exact `CraftIdentity`.
    pub fn board_by_id(&mut self, craft: CraftIdentity) -> Option<VehicleAssembly> {
        let idx = self
            .bodies
            .iter()
            .position(|b| b.identity() == craft && !b.mooring().anchored_in_orbit() && b.blueprint().drivable())?;
        let docked_gate = self.bodies[idx].mooring().docked_link().and_then(|link| {
            let mut gates = Vec::new();
            crate::celestial::BoardingGateSurvey::new(self.bodies).collect_gates(&mut gates);
            let origin = self.bodies[idx].pose().origin();
            gates
                .into_iter()
                .filter(|g| g.station() == link.host())
                .min_by(|a, b| (a.door_world() - origin).length_squared().total_cmp(&(b.door_world() - origin).length_squared()))
        });
        let asm = self.bodies.swap_remove(idx).into_assembly();
        Some(match docked_gate {
            Some(g) => asm.with_gate_dock(g.station(), g.number(), g.outward()),
            None => asm,
        })
    }
}

/// Read-only collaborator querying passenger seats across a fleet of `GridBody`s (`1` field).
pub struct FleetPassengerQuery<'a> {
    bodies: &'a [GridBody],
}

impl<'a> FleetPassengerQuery<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bodies: &'a [GridBody]) -> Self {
        Self { bodies }
    }

    pub fn seat_along_ray(&self, eye: Vec3, direction: Vec3) -> Option<(CraftIdentity, Vec3, (Vec3, Vec3, Vec3))> {
        self.bodies.iter().find_map(|body| {
            let local = body.blueprint().passenger_seat_along_ray(body.pose(), eye, direction)?;
            Some((body.identity(), local, body.pose().world_seat_at(local)))
        })
    }

    pub fn seat_frame(&self, id: CraftIdentity, local_seat: Vec3) -> Option<(Vec3, Vec3, Vec3)> {
        let body = self.bodies.iter().find(|b| b.identity() == id)?;
        Some(body.pose().world_seat_at(local_seat))
    }
}

impl super::GridFleet {
    /// Returns `(gate_number, distance_m)` of the nearest vacant station boarding bridge within docking range.
    pub fn nearby_boarding_gate(&self, craft_origin: Vec3) -> Option<(u8, f32)> {
        crate::celestial::BoardingGateSurvey::new(self.bodies())
            .nearest_vacant(craft_origin)
            .map(|(gate, dist)| (gate.number(), dist))
    }

    /// Computes a gate-docked `VehicleAssembly` with the rocket's side hatch aligned flush to the nearest vacant boarding bridge.
    pub fn dock_craft_to_boarding_gate(&self, assembly: &VehicleAssembly) -> Option<VehicleAssembly> {
        crate::celestial::BoardingGateSurvey::new(self.bodies()).dock_assembly(assembly)
    }

    /// Inserts an orbital assembly, locking it rigidly via `DockedLink` when `gate_docked` to an anchored station.
    pub fn insert_orbital_or_docked(
        &mut self,
        assembly: VehicleAssembly,
        linear_vel: Vec3,
        angular_vel: Vec3,
        proper_accel: Vec3,
    ) {
        let gate_host = assembly.gate_docked().and_then(|(station_id, _, _)| {
            self.find(station_id).map(|station| (station_id, station.pose()))
        });
        if let Some((station_id, host_pose)) = gate_host {
            let pose = assembly.pose();
            let local_offset = host_pose.local_point_of(pose.origin());
            let local_rot = (host_pose.hull_rotation().inverse() * pose.hull_rotation()).normalize();
            let link = super::DockedLink::new(station_id, local_offset, local_rot);
            let mut body = GridBody::from_free_assembly(assembly, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
            body.lock_to_port(link, super::BodyMotion::stationary(pose));
            self.insert_body(body);
        } else {
            self.insert_orbital(assembly, linear_vel, angular_vel, proper_accel);
        }
    }
}
