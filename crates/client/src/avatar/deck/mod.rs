mod kinematics;
#[cfg(test)]
mod tests;

use glam::Vec3;
use world::{CraftIdentity, CraftPose, DeckDynamics, InertialForce, MagBootGrip, PlanetaryWorld};
use crate::order::LocomotionOrder;
use self::kinematics::{
    BallisticFloat, CabinState, CrustGravity, DeckDynamicsField, DeckMotion, DeckOrder,
    HullDeckFloor, InertialDeck, MagBootDeck,
};

/// Zero-allocation ship-local deck footing tracking unseated crew across thrust, spin rings, and `0 g` mag-boots.
#[derive(Clone, Copy, Debug)]
pub(in crate::avatar) enum DeckFooting {
    Planetary,
    Aboard {
        craft: CraftIdentity,
        local_pos: Vec3,
        local_vel: Vec3,
    },
}

impl DeckFooting {
    pub(in crate::avatar) const fn reset(&mut self) {
        *self = Self::Planetary;
    }

    pub(in crate::avatar) const fn boarded(craft: CraftIdentity, local_pos: Vec3) -> Self {
        if craft.assigned() {
            Self::Aboard { craft, local_pos, local_vel: Vec3::ZERO }
        } else {
            Self::Planetary
        }
    }

    pub(in crate::avatar) fn active_hull(&self, world: &dyn PlanetaryWorld) -> Option<(CraftIdentity, CraftPose)> {
        match *self {
            Self::Aboard { craft, .. } if craft.assigned() => {
                world.resolve_deck_pose(craft).map(|(pose, _)| (craft, pose))
            }
            _ => None,
        }
    }

    pub(in crate::avatar) fn active_flight_momentum(
        &self,
        world: &dyn PlanetaryWorld,
    ) -> Option<(Vec3, Vec3)> {
        let Self::Aboard { craft, .. } = *self else {
            return None;
        };
        if !craft.assigned() {
            return None;
        }
        let (pose, dynamics, linear_vel) = world.resolve_deck_dynamics(craft)?;
        let on_crust = world.surface_contact(pose.origin(), 4.5).landable();
        let moving = linear_vel.length_squared() > 0.05
            || dynamics.local_omega().length_squared() > 1e-5
            || dynamics.local_proper_accel().length_squared() > 0.05;
        if on_crust && !moving {
            return None;
        }
        let world_omega = pose.hull_rotation() * dynamics.local_omega();
        Some((linear_vel, world_omega))
    }

    fn resolve_deck(
        &mut self,
        pos: Vec3,
        player_height: f32,
        world: &dyn PlanetaryWorld,
    ) -> Option<(CraftIdentity, CraftPose, DeckDynamics, Vec3, Vec3)> {
        match *self {
            Self::Aboard { craft, local_pos, local_vel } => {
                if let Some((pose, dynamics, _)) = world.resolve_deck_dynamics(craft) {
                    Some((craft, pose, dynamics, local_pos, local_vel))
                } else if let Some(frame) = world.sample_deck_frame(pos, player_height) {
                    Some((frame.craft(), frame.pose(), frame.dynamics(), frame.local_pos(), local_vel))
                } else {
                    *self = Self::Planetary;
                    None
                }
            }
            Self::Planetary => {
                let frame = world.sample_deck_frame(pos, player_height)?;
                Some((frame.craft(), frame.pose(), frame.dynamics(), frame.local_pos(), Vec3::ZERO))
            }
        }
    }

    pub(in crate::avatar) fn step_aboard(
        &mut self,
        pos: Vec3,
        order: &LocomotionOrder,
        pace: f32,
        player_height: f32,
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> Option<(Vec3, Vec3)> {
        let (craft, pose, dynamics, local_pos, local_vel) = self.resolve_deck(pos, player_height, world)?;
        let hull_rot = pose.hull_rotation();
        let inv_rot = hull_rot.inverse();
        let carried_world = pose.world_point_at(local_pos);
        let hull_up_world = pose.normal().normalize_or_zero();

        let on_hull_deck = world
            .constrain_on_craft(craft, carried_world, player_height)
            .is_some_and(|sup| (carried_world - sup).dot(hull_up_world).abs() <= 0.09);

        let on_crust = world.surface_contact(pose.origin(), 4.5).landable();
        let crust_pull_local = if on_crust && dynamics.local_proper_accel().length_squared() < 0.04 {
            inv_rot * world.apply_pull(carried_world, 1.0)
        } else {
            Vec3::ZERO
        };
        let force_field = CrustGravity::new(DeckDynamicsField::new(dynamics), crust_pull_local);
        let static_accel_sq = force_field.acceleration_at(local_pos, Vec3::ZERO).length_squared();
        let grip = MagBootGrip::evaluate(on_hull_deck, Vec3::Y, order.jump_active(), static_accel_sq);

        let world_stride = order.surface_stride(hull_up_world, pace * dt);
        let deck_order = DeckOrder::new(inv_rot * world_stride, order.jump_active(), on_hull_deck);
        let motion = HullDeckFloor::new(
            MagBootDeck::new(
                InertialDeck::new(BallisticFloat::new(deck_order, Vec3::Y), &force_field, deck_order),
                grip,
                deck_order,
            ),
            craft,
            (pose, player_height),
            world,
        );
        let next = motion.advance(CabinState::new(local_pos, local_vel, Vec3::Y), dt);
        let (next_local, next_vel, local_up) = next.transfer(|p, v, u| (p, v, u));
        let final_world = pose.world_point_at(next_local);
        let world_up = (hull_rot * local_up).normalize_or_zero();

        if let Some(next_frame) = world.sample_deck_frame(final_world, player_height) {
            let handoff_vel = if next_frame.craft() != craft {
                next_frame.pose().hull_rotation().inverse() * (hull_rot * next_vel)
            } else {
                next_vel
            };
            *self = Self::Aboard {
                craft: next_frame.craft(),
                local_pos: next_frame.local_pos(),
                local_vel: handoff_vel,
            };
        } else {
            *self = Self::Planetary;
        }
        Some((final_world, world_up))
    }
}
