use glam::Vec3;
use world::{CraftIdentity, CraftPose, DeckDynamics, InertialForce, MagBootGrip, PlanetaryWorld};
use super::g_load::HighGBurden;

const MICROGRAVITY_ACCEL_SQ: f32 = 0.09;
const MAX_CABIN_FALL_SPEED: f32 = 18.0;
const MAX_FLOAT_SPEED: f32 = 10.0;
const ZERO_G_CABIN_DRAG: f32 = 0.45;

/// Ship-local `InertialForce` adapter delegating to `DeckDynamics` (`ThrustGravity` + `CentrifugalRing` + `CoriolisDeflection`).
#[derive(Clone, Copy, Debug)]
pub(super) struct DeckDynamicsField {
    dynamics: DeckDynamics,
}

impl DeckDynamicsField {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(dynamics: DeckDynamics) -> Self {
        Self { dynamics }
    }
}

impl InertialForce for DeckDynamicsField {
    fn acceleration_at(&self, local_pos: Vec3, local_vel: Vec3) -> Vec3 {
        self.dynamics.fictitious_acceleration(local_pos, local_vel)
    }
}

/// `InertialForce` decorator adding planetary crust gravity in ship-local coordinates (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CrustGravity<F> {
    inner: F,
    local_pull: Vec3,
}

impl<F> CrustGravity<F> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: F, local_pull: Vec3) -> Self {
        Self { inner, local_pull }
    }
}

impl<F: InertialForce> InertialForce for CrustGravity<F> {
    fn acceleration_at(&self, local_pos: Vec3, local_vel: Vec3) -> Vec3 {
        self.inner.acceleration_at(local_pos, local_vel) + self.local_pull
    }
}

/// Immutable ship-local astronaut kinematics snapshot (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CabinState {
    local_pos: Vec3,
    local_vel: Vec3,
    deck_up: Vec3,
}

impl CabinState {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(local_pos: Vec3, local_vel: Vec3, deck_up: Vec3) -> Self {
        Self { local_pos, local_vel, deck_up }
    }

    pub(super) fn transfer<R>(self, f: impl FnOnce(Vec3, Vec3, Vec3) -> R) -> R {
        f(self.local_pos, self.local_vel, self.deck_up)
    }
}

/// Ship-local astronaut locomotion intent (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct DeckOrder {
    local_stride: Vec3,
    vertical_thrust: f32,
    on_hull_deck: bool,
    g_vest: bool,
}

impl DeckOrder {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(local_stride: Vec3, vertical_thrust: f32, on_hull_deck: bool, g_vest: bool) -> Self {
        Self { local_stride, vertical_thrust, on_hull_deck, g_vest }
    }

    pub(super) const fn g_vest_worn(self) -> bool {
        self.g_vest
    }

    pub(super) fn transfer<R>(self, f: impl FnOnce(Vec3, f32, bool) -> R) -> R {
        f(self.local_stride, self.vertical_thrust, self.on_hull_deck)
    }
}

/// Focused contract advancing ship-local astronaut kinematics over `dt`.
pub(super) trait DeckMotion {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState;
}

/// Origin `DeckMotion` simulating `0 g` free-floating cabin drift and kick-off impulse (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct BallisticFloat {
    order: DeckOrder,
    hull_up: Vec3,
}

impl BallisticFloat {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(order: DeckOrder, hull_up: Vec3) -> Self {
        Self { order, hull_up }
    }
}

impl DeckMotion for BallisticFloat {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        let (local_pos, local_vel, _) = state.transfer(|p, v, u| (p, v, u));
        let (local_stride, vertical_thrust, _) = self.order.transfer(|s, v, d| (s, v, d));
        let walk_v = if dt > 1e-6 { local_stride / dt } else { Vec3::ZERO };
        let kick_v = self.hull_up * (vertical_thrust * 3.4);
        let damped = local_vel * (1.0 - (ZERO_G_CABIN_DRAG * dt).clamp(0.0, 1.0));
        let next_vel = (damped + (walk_v + kick_v) * (2.2 * dt).clamp(0.0, 1.0))
            .clamp_length_max(MAX_FLOAT_SPEED);
        CabinState::new(local_pos + next_vel * dt, next_vel, self.hull_up)
    }
}

/// `DeckMotion` decorator integrating local `InertialForce` (`ThrustGravity`, `CentrifugalRing`, `CoriolisDeflection`) (`3` fields).
pub(super) struct InertialDeck<'a, M> {
    inner: M,
    field: &'a dyn InertialForce,
    order: DeckOrder,
}

impl<'a, M> InertialDeck<'a, M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: M, field: &'a dyn InertialForce, order: DeckOrder) -> Self {
        Self { inner, field, order }
    }
}

impl<M: DeckMotion> DeckMotion for InertialDeck<'_, M> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        let (local_pos, mut local_vel, _) = state.transfer(|p, v, u| (p, v, u));
        let static_accel = self.field.acceleration_at(local_pos, Vec3::ZERO);
        let accel_sq = static_accel.length_squared();
        if accel_sq < MICROGRAVITY_ACCEL_SQ {
            return self.inner.advance(state, dt);
        }
        let g_mag = accel_sq.sqrt();
        let apparent_up = -static_accel / g_mag;
        let burden = HighGBurden::from_accel(g_mag, self.order.g_vest_worn());
        let (local_stride, vertical_thrust, on_hull_deck) = self.order.transfer(|s, v, d| (s, v, d));
        let raw_tangent = local_stride - apparent_up * local_stride.dot(apparent_up);
        let tangent_stride = burden.burden_stride(raw_tangent);
        if vertical_thrust > 0.5 && on_hull_deck {
            let jump_v = burden.leap_impulse();
            if jump_v > 0.0 {
                local_vel += apparent_up * (jump_v - local_vel.dot(apparent_up));
            }
        }
        let walk_vel = if dt > 1e-6 { tangent_stride / dt } else { Vec3::ZERO };
        let total_accel = self.field.acceleration_at(local_pos, local_vel + walk_vel);
        let next_vel = (local_vel + total_accel * dt).clamp_length_max(MAX_CABIN_FALL_SPEED);
        CabinState::new(local_pos + tangent_stride + next_vel * dt, next_vel, apparent_up)
    }
}

/// `DeckMotion` decorator clamping astronauts onto a `0 g` hull via `MagBootGrip` until `Space` kick-off (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct MagBootDeck<M> {
    inner: M,
    grip: MagBootGrip,
    order: DeckOrder,
}

impl<M> MagBootDeck<M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(inner: M, grip: MagBootGrip, order: DeckOrder) -> Self {
        Self { inner, grip, order }
    }
}

const MAG_CAPTURE_ACCEL: f32 = 9.81;
const MAG_CAPTURE_MAX_SPEED: f32 = 3.0;
const MAG_CAPTURE_TANGENT_DRAG: f32 = 4.0;

impl<M: DeckMotion> DeckMotion for MagBootDeck<M> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        match self.grip {
            MagBootGrip::Disengaged => self.inner.advance(state, dt),
            MagBootGrip::Capturing { hull_up } => {
                let (pos, vel, up) = self.inner.advance(state, dt).transfer(|p, v, u| (p, v, u));
                let normal_v = vel.dot(hull_up);
                let tangent_v = (vel - hull_up * normal_v) * (1.0 - (MAG_CAPTURE_TANGENT_DRAG * dt).clamp(0.0, 1.0));
                let next_normal_v = (normal_v - MAG_CAPTURE_ACCEL * dt).max(-MAG_CAPTURE_MAX_SPEED);
                let next_vel = tangent_v + hull_up * next_normal_v;
                CabinState::new(pos + (next_vel - vel) * dt, next_vel, up)
            }
            MagBootGrip::Latched { hull_up } => {
                let (local_pos, _, _) = state.transfer(|p, v, u| (p, v, u));
                let (local_stride, _, _) = self.order.transfer(|s, j, d| (s, j, d));
                let tangent_stride = local_stride - hull_up * local_stride.dot(hull_up);
                CabinState::new(local_pos + tangent_stride, Vec3::ZERO, hull_up)
            }
        }
    }
}

/// `DeckMotion` decorator constraining ship-local motion against the `GridBody` hull deck floor (`4` fields).
pub(super) struct HullDeckFloor<'a, M> {
    inner: M,
    craft: CraftIdentity,
    deck_spec: (CraftPose, f32, bool),
    world: &'a dyn PlanetaryWorld,
}

impl<'a, M> HullDeckFloor<'a, M> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        inner: M,
        craft: CraftIdentity,
        deck_spec: (CraftPose, f32, bool),
        world: &'a dyn PlanetaryWorld,
    ) -> Self {
        Self { inner, craft, deck_spec, world }
    }
}

impl<M: DeckMotion> DeckMotion for HullDeckFloor<'_, M> {
    fn advance(&self, state: CabinState, dt: f32) -> CabinState {
        let cand = self.inner.advance(state, dt);
        let (cand_pos, cand_vel, cand_up) = cand.transfer(|p, v, u| (p, v, u));
        let (pose, player_height, mag_latched) = self.deck_spec;
        let world_cand = pose.world_point_at(cand_pos);
        let Some(sup_world) = self.world.constrain_on_craft(self.craft, world_cand, player_height) else {
            return cand;
        };
        let local_sup = pose.local_point_of(sup_world);
        let hull_up = Vec3::Y;
        let lift_delta = (local_sup - cand_pos).dot(hull_up);
        let min_step = if mag_latched { -0.65 } else { -0.02 };
        if (min_step..=0.65).contains(&lift_delta) && cand_vel.dot(hull_up) <= 0.0 {
            let normal_v = cand_vel.dot(hull_up);
            let tangential = cand_vel - hull_up * normal_v;
            let damped = tangential * (1.0 - (12.0 * dt).clamp(0.0, 1.0));
            let settled = if damped.length_squared() < 1e-4 { Vec3::ZERO } else { damped };
            CabinState::new(Vec3::new(cand_pos.x, local_sup.y, cand_pos.z), settled, cand_up)
        } else {
            cand
        }
    }
}
