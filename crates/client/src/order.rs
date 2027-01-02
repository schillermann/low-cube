use glam::Vec3;
use world::PlanetaryWorld;
use crate::attire::SatchelBurden;
use crate::controls::LocomotionTarget;
use crate::flight::GravitationalFlight;
use crate::gait::{BurdenedGait, LocomotionGait, SneakGait, SprintGait, WalkGait};
use crate::lens::PerspectiveLens;
use crate::phase::{FlightContext, FlightProgress};
use crate::posture::AvatarPosture;
use crate::threshold::StepThreshold;

/// Polymorphic intention to initiate vertical leap flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LeapIntent {
    Resting,
    Active,
}

impl LeapIntent {
    pub fn apply(&self, flight: &mut dyn GravitationalFlight) {
        match self {
            Self::Resting => {}
            Self::Active => flight.jump(),
        }
    }
}

/// Active locomotion gait mode selecting between walking, sneaking, and sprinting.
#[derive(Clone, Copy, Debug)]
pub enum ActiveGait {
    Walk(WalkGait),
    Sneak(SneakGait),
    Sprint(SprintGait),
}

impl LocomotionGait for ActiveGait {
    fn pace_distance(&self, distance: f32) -> f32 {
        match self {
            Self::Walk(g) => g.pace_distance(distance),
            Self::Sneak(g) => g.pace_distance(distance),
            Self::Sprint(g) => g.pace_distance(distance),
        }
    }

    fn pace_leap(&self, leap_speed: f32) -> f32 {
        match self {
            Self::Walk(g) => g.pace_leap(leap_speed),
            Self::Sneak(g) => g.pace_leap(leap_speed),
            Self::Sprint(g) => g.pace_leap(leap_speed),
        }
    }

    fn shape_posture(&self, posture: AvatarPosture, dt: f32) -> AvatarPosture {
        match self {
            Self::Walk(g) => g.shape_posture(posture, dt),
            Self::Sneak(g) => g.shape_posture(posture, dt),
            Self::Sprint(g) => g.shape_posture(posture, dt),
        }
    }

    fn shape_lens(&self, lens: PerspectiveLens, dt: f32) -> PerspectiveLens {
        match self {
            Self::Walk(g) => g.shape_lens(lens, dt),
            Self::Sneak(g) => g.shape_lens(lens, dt),
            Self::Sprint(g) => g.shape_lens(lens, dt),
        }
    }

    fn permits_seam_fold(&self) -> bool {
        match self {
            Self::Walk(g) => g.permits_seam_fold(),
            Self::Sneak(g) => g.permits_seam_fold(),
            Self::Sprint(g) => g.permits_seam_fold(),
        }
    }

    fn boosted(&self) -> bool {
        matches!(self, Self::Sprint(_))
    }

    fn resolve_precipice(
        &self,
        ctx: &FlightContext,
        threshold: StepThreshold,
        horizontal: Vec3,
    ) -> FlightProgress {
        match self {
            Self::Walk(g) => g.resolve_precipice(ctx, threshold, horizontal),
            Self::Sneak(g) => g.resolve_precipice(ctx, threshold, horizontal),
            Self::Sprint(g) => g.resolve_precipice(ctx, threshold, horizontal),
        }
    }
}

/// Encapsulated navigational order commanded by input controls for a single simulation step (`4` fields).
pub struct LocomotionOrder {
    direction: Vec3,
    leap: LeapIntent,
    gait: BurdenedGait<ActiveGait>,
    eva_roll: (f32, bool),
}

impl LocomotionOrder {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(direction: Vec3, leap: LeapIntent, gait: BurdenedGait<ActiveGait>) -> Self {
        Self {
            direction,
            leap,
            gait,
            eva_roll: (0.0, false),
        }
    }

    /// Secondary constructor initializing with idle state and weightless walking gait.
    pub fn idle() -> Self {
        Self::new(
            Vec3::ZERO,
            LeapIntent::Resting,
            BurdenedGait::new(ActiveGait::Walk(WalkGait::upright()), SatchelBurden::weightless()),
        )
    }

    /// Decorates this order's gait with the given carried satchel burden.
    pub fn with_burden(self, burden: SatchelBurden) -> Self {
        Self {
            direction: self.direction,
            leap: self.leap,
            gait: self.gait.with_burden(burden),
            eva_roll: self.eva_roll,
        }
    }

    /// Returns active `Alt + A/D` EVA roll command (`-1.0` left, `+1.0` right), ignoring `Q/E` tool keys.
    pub const fn eva_roll(&self) -> f32 {
        if self.eva_roll.1 { self.eva_roll.0 } else { 0.0 }
    }

    /// Computes the horizontal stride aligned with a surface normal for a given distance scaled by gait pace.
    pub fn surface_stride(&self, surface_up: Vec3, distance: f32) -> Vec3 {
        let tangent = self.direction - surface_up * self.direction.dot(surface_up);
        if tangent.length_squared() > 1e-4 {
            let effective = self.gait.pace_distance(distance);
            tangent.normalize() * effective
        } else {
            Vec3::ZERO
        }
    }

    /// Dispatches leap command to flight entity.
    pub fn dispatch_jump(&self, flight: &mut dyn GravitationalFlight) {
        self.leap.apply(flight);
    }

    /// Indicates whether a jump impulse was requested on this step.
    pub const fn jump_active(&self) -> bool {
        matches!(self.leap, LeapIntent::Active)
    }

    /// Net vertical thruster command in zero-gravity (`+1.0` jump/up, `-1.0` crouch/down, `0.0` neutral).
    pub fn vertical_thrust(&self) -> f32 {
        match (self.jump_active(), !self.gait.permits_seam_fold()) {
            (true, false) => 1.0,
            (false, true) => -1.0,
            _ => 0.0,
        }
    }

    /// Reports whether any translation, vertical thrust, or roll input is commanded in free space.
    pub fn thrust_commanded(&self) -> bool {
        self.direction.length_squared() > 1e-4
            || self.vertical_thrust().abs() > 1e-4
            || self.eva_roll().abs() > 1e-4
    }

    /// Advances avatar posture towards this order's active gait across elapsed time.
    pub fn advance_posture(&self, posture: AvatarPosture, dt: f32) -> AvatarPosture {
        self.gait.shape_posture(posture, dt)
    }

    /// Advances projection lens towards this order's active gait across elapsed time.
    pub fn advance_lens(&self, lens: PerspectiveLens, dt: f32) -> PerspectiveLens {
        self.gait.shape_lens(lens, dt)
    }

    /// Advances gravitational flight using commanded stride and active gait.
    pub fn advance_flight(
        &self,
        flight: &mut dyn GravitationalFlight,
        dt: f32,
        position: Vec3,
        surface_up: Vec3,
        base_speed: f32,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        let stride = self.surface_stride(surface_up, base_speed * dt);
        flight.advance(dt, position, stride, &self.gait, surface_up, world)
    }
}

impl LocomotionTarget for LocomotionOrder {
    fn travel(&mut self, direction: Vec3) {
        self.direction = direction;
    }

    fn jump(&mut self) {
        self.leap = LeapIntent::Active;
    }

    fn sneak(&mut self) {
        self.gait = self.gait.with_origin(ActiveGait::Sneak(SneakGait::crouching()));
    }

    fn sprint(&mut self) {
        self.gait = self.gait.with_origin(ActiveGait::Sprint(SprintGait::swift()));
    }

    fn roll(&mut self, roll_dir: f32) {
        self.eva_roll.0 = roll_dir.clamp(-1.0, 1.0);
    }

    fn strafe_shift(&mut self) {
        self.eva_roll.1 = true;
    }
}
