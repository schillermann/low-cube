use glam::Vec3;
use world::{ClimateZone, PlanetaryWorld};
use super::helmed::{HelmRelease, HelmedCraft};
use super::track::FaceContact;
use super::{GForceHarness, PedalInput, SEAT_EYE_SUPPORT};

impl HelmedCraft {
    pub(super) fn orbital_at(pos: Vec3, world: &dyn PlanetaryWorld) -> bool {
        if !world.surface_contact(pos, 4.5).landable()
            || world.apply_pull(pos, 1.0).length_squared() <= 1e-4
        {
            return true;
        }
        let up = world.surface_up_at(pos);
        (pos - FaceContact::new(pos).ground(0.0, world)).dot(up) > 4.5
    }

    pub(super) fn release_wheel(self, world: &mut dyn PlanetaryWorld) -> HelmRelease {
        if self.assembly.crane_clamped() {
            return HelmRelease::Perched(Self::boarded_in(self.assembly.perch_shell(), world));
        }
        let (lin_vel, ang_vel, proper_accel) = self.drive.flight_dynamics(&self.assembly);
        let parked_steer = if self.assembly.spacefaring() {
            world::GearFold::from_steer_channel(self.drive.motion_channels().1).parked_steer_channel()
        } else {
            0.0
        };
        let raw_origin = self.assembly.origin();
        let in_orbit = Self::orbital_at(raw_origin, world);
        let in_motion = lin_vel.length_squared() > 0.05
            || ang_vel.length_squared() > 1e-5
            || proper_accel.length_squared() > 0.05;
        if self.assembly.spacefaring() && (in_orbit || in_motion) {
            let pose = self.assembly.pose();
            let up = pose.normal().normalize_or_zero();
            let seat_origin = raw_origin + up * self.assembly.seat_floor_offset();
            let world_pos = seat_origin + up * (SEAT_EYE_SUPPORT + 0.12);
            let local_pos = pose.local_point_of(world_pos);
            let initial_id = self.assembly.identity();
            let parked = self.assembly.with_motion(0.0, parked_steer);
            let _ = world.park_moving_vehicle(parked, lin_vel, ang_vel, proper_accel);
            let craft = if initial_id.assigned() {
                initial_id
            } else {
                world.sample_deck_frame(world_pos, SEAT_EYE_SUPPORT).map_or(initial_id, |f| f.craft())
            };
            if GForceHarness::seat_belt().restrains(proper_accel) && craft.assigned() {
                return HelmRelease::Harnessed {
                    craft,
                    local_seat: pose.local_point_of(seat_origin),
                    seat_frame: (seat_origin, pose.heading(), up),
                };
            }
            return HelmRelease::FreeDeck { craft, world_pos, local_pos };
        }
        let mut shell = self.assembly.perch_shell();
        let spacefaring = self.assembly.spacefaring();
        let seat_off = self.assembly.seat_floor_offset();
        let face_up = ClimateZone::dominant(world.surface_up_at(raw_origin)).normal();
        let terrain_base = FaceContact::new(raw_origin).ground(0.0, world);
        let _ = world.park_vehicle(self.assembly.with_motion(0.0, parked_steer));
        if in_orbit {
            return HelmRelease::Perched(Self::boarded_in(shell, world));
        }
        let target_seat = if spacefaring {
            terrain_base + face_up * seat_off
        } else {
            FaceContact::new(raw_origin).ground(0.0, world) - face_up * 0.5
        };
        shell.relocate(target_seat, face_up);
        HelmRelease::Perched(Self::boarded_in(shell, world))
    }

    pub(super) fn dismount_with(&self, pedals: &PedalInput, world: &dyn PlanetaryWorld) -> Vec3 {
        let origin = self.assembly.origin();
        if Self::orbital_at(origin, world) {
            let up = self.assembly.normal().normalize_or_zero();
            let fwd = (self.assembly.heading() - up * self.assembly.heading().dot(up)).normalize_or_zero();
            let right = fwd.cross(up).normalize_or_zero();
            let chosen = pedals.dismount_vector(fwd, right);
            let exit_dir = if chosen.length_squared() > 0.01 { chosen } else { right };
            return origin + exit_dir * 1.15 + up * SEAT_EYE_SUPPORT;
        }
        let face_up = ClimateZone::dominant(world.surface_up_at(origin)).normal();
        let fwd = (self.assembly.heading() - face_up * self.assembly.heading().dot(face_up)).normalize_or_zero();
        let right = fwd.cross(face_up).normalize_or_zero();
        let chosen = pedals.dismount_vector(fwd, right);
        let primary = if chosen.length_squared() > 0.01 { chosen } else { fwd };
        let side = primary.cross(face_up).normalize_or_zero();
        let seat_elev = FaceContact::new(origin).ground(1.0, world).dot(face_up);
        for cand in [
            origin + primary * 0.60, origin + primary * 1.15, origin + primary * 1.65,
            origin + side * 0.60, origin - side * 0.60, origin - primary * 0.60,
            origin + side * 1.15, origin - side * 1.15, origin - primary * 1.15,
        ] {
            let grounded = FaceContact::new(cand).ground(1.0, world);
            let drop = (grounded - origin).dot(face_up);
            if grounded.dot(face_up) < seat_elev - 0.15 && drop > -3.5 {
                return grounded;
            }
        }
        FaceContact::new(origin + primary * 0.60).ground(1.0, world)
    }
}
