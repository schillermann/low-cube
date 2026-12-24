mod cabin_walls;
#[cfg(test)]
mod confinement_tests;
mod g_load;
mod kinematics;
#[cfg(test)]
mod mag_boot_tests;
#[cfg(test)]
mod tests;

use glam::Vec3;
use world::{CraftIdentity, CraftPose, DeckDynamics, MagBootGrip, PlanetaryWorld};
use crate::order::LocomotionOrder;
use self::cabin_walls::HullCabinWalls;
use self::kinematics::{
    BallisticFloat, CabinState, CrustGravity, DeckDynamicsField, DeckMotion, DeckOrder,
    HullDeckFloor, InertialDeck, MagBootDeck,
};

/// Polymorphic outcome of advancing ship-local deck footing (`Aboard`, Newtonian `Disembarked`, or `Planetary`).
#[derive(Clone, Copy, Debug)]
pub(in crate::avatar) enum DeckStep {
    Aboard { position: Vec3, deck_up: Vec3, proper_g: f32 },
    Disembarked { position: Vec3, deck_up: Vec3, world_vel: Vec3, ship_vel: Vec3 },
    Planetary,
}

struct InertialBootDeck<'a> {
    origin: MagBootDeck<InertialDeck<'a, BallisticFloat>>,
}

impl<'a> InertialBootDeck<'a> {
    const fn new(origin: MagBootDeck<InertialDeck<'a, BallisticFloat>>) -> Self {
        Self { origin }
    }

    fn propelled(force_field: &'a dyn world::InertialForce, grip: MagBootGrip, order: DeckOrder) -> Self {
        let inertial = InertialDeck::new(BallisticFloat::new(order, Vec3::Y), force_field, order);
        Self::new(MagBootDeck::new(inertial, grip, order))
    }
}

impl DeckMotion for InertialBootDeck<'_> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        self.origin.advance(state, dt)
    }
}

/// Active ship-local reference frame advancing an unseated astronaut through the `DeckMotion` decorator chain (`4` fields).
struct ShipDeckFrame {
    craft: CraftIdentity,
    pose: CraftPose,
    dynamics: DeckDynamics,
    kinematics: (Vec3, Vec3, Vec3),
}

impl ShipDeckFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        craft: CraftIdentity,
        pose: CraftPose,
        dynamics: DeckDynamics,
        kinematics: (Vec3, Vec3, Vec3),
    ) -> Self {
        Self { craft, pose, dynamics, kinematics }
    }

    fn advance(
        self,
        order: &LocomotionOrder,
        pace: f32,
        player_height: f32,
        suit_flags: (bool, bool),
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> (DeckFooting, DeckStep) {
        let (mag_boots_armed, g_vest) = suit_flags;
        let (local_pos, local_vel, linear_vel) = self.kinematics;
        let hull_rot = self.pose.hull_rotation();
        let inv_rot = hull_rot.inverse();
        let carried_world = self.pose.world_point_at(local_pos);
        let hull_up_world = self.pose.normal().normalize_or_zero();

        let deck_clearance = world
            .constrain_on_craft(self.craft, carried_world, player_height)
            .map(|sup| (carried_world - sup).dot(hull_up_world));
        let on_hull_deck = deck_clearance.is_some_and(|h| (-0.45..=0.09).contains(&h));

        let on_crust = world.surface_contact(self.pose.origin(), 4.5).landable();
        let crust_pull_local = if on_crust && self.dynamics.local_proper_accel().length_squared() < 0.04 {
            inv_rot * world.apply_pull(carried_world, 1.0)
        } else {
            Vec3::ZERO
        };
        let force_field = CrustGravity::new(DeckDynamicsField::new(self.dynamics), crust_pull_local);
        let static_accel_sq = world::InertialForce::acceleration_at(&force_field, local_pos, Vec3::ZERO).length_squared();
        let grip = if mag_boots_armed {
            MagBootGrip::evaluate_with_clearance(
                deck_clearance,
                Vec3::Y,
                order.jump_active(),
                static_accel_sq,
                local_vel.y,
            )
        } else {
            MagBootGrip::Disengaged
        };

        let world_stride = order.surface_stride(hull_up_world, pace * dt);
        let deck_order = DeckOrder::new(inv_rot * world_stride, order.vertical_thrust(), on_hull_deck, g_vest);
        let deck_motion = InertialBootDeck::propelled(&force_field, grip, deck_order);
        let floor_motion = HullDeckFloor::new(
            deck_motion,
            self.craft,
            (self.pose, player_height, grip.latched()),
            world,
        );
        let motion = HullCabinWalls::new(floor_motion, self.pose, player_height, world);
        let next = motion.advance(CabinState::new(local_pos, local_vel, Vec3::Y), dt);
        let (next_local, next_vel, local_up) = next.transfer(|p, v, u| (p, v, u));
        let final_world = self.pose.world_point_at(next_local);
        let world_up = (hull_rot * local_up).normalize_or_zero();

        if let Some(next_frame) = world.sample_deck_frame(final_world, player_height) {
            let (next_pos, handoff_vel) = if next_frame.craft() != self.craft {
                (
                    next_frame.local_pos(),
                    next_frame.pose().hull_rotation().inverse() * (hull_rot * next_vel),
                )
            } else {
                (next_local, next_vel)
            };
            let footing = DeckFooting::Aboard {
                craft: next_frame.craft(),
                local_pos: next_pos,
                local_vel: handoff_vel,
                mag_latched: grip.latched(),
            };
            let proper_g = self.dynamics.local_proper_accel().length() / 9.81;
            (footing, DeckStep::Aboard { position: final_world, deck_up: world_up, proper_g })
        } else {
            let world_omega = hull_rot * self.dynamics.local_omega();
            let arm = final_world - self.pose.origin();
            let ship_vel = linear_vel + world_omega.cross(arm);
            let world_vel = ship_vel + hull_rot * next_vel;
            (
                DeckFooting::Planetary,
                DeckStep::Disembarked { position: final_world, deck_up: world_up, world_vel, ship_vel },
            )
        }
    }
}

/// Zero-allocation ship-local deck footing tracking unseated crew across thrust, spin rings, and `0 g` mag-boots.
#[derive(Clone, Copy, Debug)]
pub(in crate::avatar) enum DeckFooting {
    Planetary,
    Aboard {
        craft: CraftIdentity,
        local_pos: Vec3,
        local_vel: Vec3,
        mag_latched: bool,
    },
}

impl DeckFooting {
    pub(in crate::avatar) const fn reset(&mut self) {
        *self = Self::Planetary;
    }

    pub(in crate::avatar) const fn aboard(&self) -> bool {
        matches!(self, Self::Aboard { .. })
    }

    pub(in crate::avatar) const fn mag_latched(&self) -> bool {
        matches!(self, Self::Aboard { mag_latched: true, .. })
    }

    pub(in crate::avatar) const fn boarded(craft: CraftIdentity, local_pos: Vec3) -> Self {
        if craft.assigned() {
            Self::Aboard { craft, local_pos, local_vel: Vec3::ZERO, mag_latched: false }
        } else {
            Self::Planetary
        }
    }

    pub(in crate::avatar) fn active_hull(&self, world: &dyn PlanetaryWorld) -> Option<(CraftIdentity, CraftPose)> {
        match *self {
            Self::Aboard { craft, .. } if craft.assigned() => {
                world.resolve_deck_dynamics(craft).map(|(pose, _, _)| (craft, pose))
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
    ) -> Option<ShipDeckFrame> {
        match *self {
            Self::Aboard { craft, local_pos, local_vel, .. } => {
                if let Some((pose, dynamics, linear_vel)) = world.resolve_deck_dynamics(craft) {
                    Some(ShipDeckFrame::new(craft, pose, dynamics, (local_pos, local_vel, linear_vel)))
                } else if let Some(frame) = world.sample_deck_frame(pos, player_height) {
                    let linear_vel = world
                        .resolve_deck_dynamics(frame.craft())
                        .map_or(Vec3::ZERO, |(_, _, lv)| lv);
                    Some(ShipDeckFrame::new(
                        frame.craft(),
                        frame.pose(),
                        frame.dynamics(),
                        (frame.local_pos(), local_vel, linear_vel),
                    ))
                } else {
                    *self = Self::Planetary;
                    None
                }
            }
            Self::Planetary => {
                let frame = world.sample_deck_frame(pos, player_height)?;
                let linear_vel = world
                    .resolve_deck_dynamics(frame.craft())
                    .map_or(Vec3::ZERO, |(_, _, lv)| lv);
                Some(ShipDeckFrame::new(
                    frame.craft(),
                    frame.pose(),
                    frame.dynamics(),
                    (frame.local_pos(), Vec3::ZERO, linear_vel),
                ))
            }
        }
    }

    pub(in crate::avatar) fn step_aboard(
        &mut self,
        pos: Vec3,
        order: &LocomotionOrder,
        pace: f32,
        player_height: f32,
        suit_flags: (bool, bool),
        dt: f32,
        world: &dyn PlanetaryWorld,
    ) -> DeckStep {
        let Some(frame) = self.resolve_deck(pos, player_height, world) else {
            return DeckStep::Planetary;
        };
        let was_latched = self.mag_latched();
        let (next_footing, outcome) = frame.advance(order, pace, player_height, suit_flags, dt, world);
        if !was_latched && next_footing.mag_latched() {
            acoustics::AcousticWave::thump(&acoustics::MagBootClack::engage());
        }
        *self = next_footing;
        outcome
    }
}
