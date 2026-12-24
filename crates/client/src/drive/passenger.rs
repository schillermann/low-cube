use glam::{Mat3, Quat, Vec3};
use world::{CraftIdentity, PlanetaryWorld};
use crate::attire::BodyPose;
use super::track::FaceContact;
use super::{GForceHarness, PedalInput, SEAT_EYE_SUPPORT};

/// Seated companion passenger berth tracking a live `CraftIdentity` across turns and 90° cube seams.
#[derive(Clone, Copy, Debug)]
pub struct PassengerBerth {
    craft: CraftIdentity,
    local_seat: Vec3,
    seat_pos: Vec3,
    orientation: (Vec3, Vec3),
}

impl PassengerBerth {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        craft: CraftIdentity,
        local_seat: Vec3,
        seat_pos: Vec3,
        orientation: (Vec3, Vec3),
    ) -> Self {
        Self { craft, local_seat, seat_pos, orientation }
    }

    pub fn mounted(craft: CraftIdentity, local_seat: Vec3, frame: (Vec3, Vec3, Vec3)) -> (Self, Vec3, Vec3) {
        let (seat, heading, up) = frame;
        let eye_pos = seat + up.normalize_or_zero() * (SEAT_EYE_SUPPORT + 0.12);
        (Self::new(craft, local_seat, seat, (heading, up)), eye_pos, heading)
    }

    pub const fn craft_id(&self) -> CraftIdentity {
        self.craft
    }

    pub fn proper_g_load(&self, world: &dyn PlanetaryWorld) -> f32 {
        world
            .resolve_deck_dynamics(self.craft)
            .map_or(0.0, |(_, dyn_, _)| dyn_.local_proper_accel().length() / 9.81)
    }

    pub fn apply_handoff(self, handoff: world::FrameHandoff) -> (Self, Vec3) {
        let next_seat = self.seat_pos + handoff.pos_shift();
        let up = self.orientation.1.normalize_or_zero();
        (
            Self::new(self.craft, self.local_seat, next_seat, self.orientation),
            next_seat + up * (SEAT_EYE_SUPPORT + 0.12),
        )
    }

    pub fn shape_pose(&self, pose: BodyPose) -> BodyPose {
        let (raw_fwd, raw_up) = self.orientation;
        let up = raw_up.normalize_or_zero();
        let fwd = (raw_fwd - up * raw_fwd.dot(up)).normalize_or_zero();
        let right = fwd.cross(up).normalize_or_zero();
        let rot = Quat::from_mat3(&Mat3::from_cols(right, up, -fwd)).normalize();
        pose.with_surface_rotation(rot).with_seated(1.0)
    }

    /// Advances passenger berth or dismounts onto solid ground, returning `(next_berth_if_seated, eye_pos, up, steer_px)`.
    pub fn step(self, pedals: &PedalInput, world: &dyn PlanetaryWorld) -> (Option<Self>, Vec3, Vec3, f32) {
        let Some((seat, heading, up_raw)) = world.passenger_seat_frame(self.craft, self.local_seat) else {
            let pos = FaceContact::new(self.seat_pos).ground(SEAT_EYE_SUPPORT, world);
            return (None, pos, world.surface_up_at(pos), 0.0);
        };
        let (prev_heading, prev_up_raw) = self.orientation;
        let prev_up = prev_up_raw.normalize_or_zero();
        let up = up_raw.normalize_or_zero();
        let transported = Quat::from_rotation_arc(prev_up, up) * prev_heading;
        let flat_prev = (transported - up * transported.dot(up)).normalize_or_zero();
        let flat_cur = (heading - up * heading.dot(up)).normalize_or_zero();
        let yaw_delta = flat_prev.cross(flat_cur).dot(up).clamp(-1.0, 1.0).asin();
        let deck_dyn = world.resolve_deck_dynamics(self.craft);
        let high_g = deck_dyn
            .is_some_and(|(_, dyn_, _)| GForceHarness::seat_belt().restrains(dyn_.local_proper_accel()));
        if pedals.dismount_requested() && !high_g {
            let fwd = (heading - up * heading.dot(up)).normalize_or_zero();
            let right = fwd.cross(up).normalize_or_zero();
            let chosen = pedals.dismount_vector(fwd, right);
            let dir = if chosen.length_squared() > 0.01 { chosen } else { right };
            if world.sample_deck_frame(seat + up * SEAT_EYE_SUPPORT, SEAT_EYE_SUPPORT).is_some() {
                let raw_exit = seat + up * (SEAT_EYE_SUPPORT + 0.12);
                let exit = deck_dyn
                    .and_then(|(pose, _, _)| {
                        let cand = self.local_seat + Vec3::Y * (SEAT_EYE_SUPPORT + 0.12);
                        let sup_y = world.deck_floor_y(self.craft, cand, SEAT_EYE_SUPPORT)?;
                        Some(pose.world_point_at(Vec3::new(cand.x, sup_y, cand.z)))
                    })
                    .unwrap_or(raw_exit);
                return (None, exit, up, 0.0);
            }
            let exit = FaceContact::new(seat + dir * 1.15).ground(SEAT_EYE_SUPPORT, world);
            return (None, exit, world.surface_up_at(exit), 0.0);
        }
        let next = Self::new(self.craft, self.local_seat, seat, (heading, up_raw));
        (Some(next), seat + up * (SEAT_EYE_SUPPORT + 0.12), up, -yaw_delta / 0.003)
    }
}
