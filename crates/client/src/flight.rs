use glam::Vec3;
use world::PlanetaryWorld;
use crate::envelope::BodyEnvelope;
use crate::eva_hull::MagBootLock;
use crate::gait::LocomotionGait;
use crate::phase::{
    AirborneFlight, AsymmetricGravity, CanopyBraking, FlightContext, FlightPhase, GroundedFlight,
    InclinePace, SkiLaunch, SlopeSurfing,
};
use crate::threshold::StepThreshold;

/// Interface representing vertical flight and gravitational physics on a planetary surface.
pub trait GravitationalFlight: Send + Sync {
    fn jump(&mut self);
    fn ground(&mut self) {}
    fn inherit_velocity(&mut self, _velocity: Vec3, _reference_velocity: Vec3) {}
    fn apply_envelope(&mut self, _envelope: BodyEnvelope) {}
    fn toggle_mag_boots(&mut self) -> bool { false }
    fn disarm_mag_boots(&mut self) {}
    fn sync_jetpack(&mut self, _equipped: bool) {}
    fn command_vertical_thrust(&mut self, _vertical: f32) {}
    fn jetpack_firing(&self) -> bool { false }
    fn mag_boot_lock(&self) -> MagBootLock { MagBootLock::disengaged() }
    fn sync_mag_boots(&mut self, _boots: MagBootLock) {}
    fn orient_gaze(&mut self, _facing: Vec3) {}
    fn advance(
        &mut self,
        dt: f32,
        position: Vec3,
        stride: Vec3,
        gait: &dyn LocomotionGait,
        surface_up: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> Vec3;
}

struct FlightState {
    phase: FlightPhase,
    jump_strength: f32,
    eye_height: f32,
    jump_queued: bool,
}

struct FlightAerodynamics {
    gravity: AsymmetricGravity,
    canopy: CanopyBraking,
    envelope: BodyEnvelope,
    jetpack: (bool, bool, f32),
}

struct SlopeKinematics {
    surfing: SlopeSurfing,
    ski_launch: SkiLaunch,
    incline: InclinePace,
}

/// Polymorphic planetary flight entity coordinating GroundedFlight and AirborneFlight phases.
pub struct SurfaceFlight {
    state: FlightState,
    aero: FlightAerodynamics,
    slope: SlopeKinematics,
}

impl SurfaceFlight {
    /// Primary constructor doing nothing except assigning arguments to fields.
    #[allow(clippy::too_many_arguments)]
    pub fn with_envelope(
        phase: FlightPhase,
        jump_strength: f32,
        gravity: AsymmetricGravity,
        canopy: CanopyBraking,
        surfing: SlopeSurfing,
        ski_launch: SkiLaunch,
        incline: InclinePace,
        eye_height: f32,
        envelope: BodyEnvelope,
    ) -> Self {
        Self {
            state: FlightState {
                phase,
                jump_strength,
                eye_height,
                jump_queued: false,
            },
            aero: FlightAerodynamics {
                gravity,
                canopy,
                envelope,
                jetpack: (false, true, 0.0),
            },
            slope: SlopeKinematics {
                surfing,
                ski_launch,
                incline,
            },
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        phase: FlightPhase,
        jump_strength: f32,
        gravity: AsymmetricGravity,
        canopy: CanopyBraking,
        surfing: SlopeSurfing,
        ski_launch: SkiLaunch,
        incline: InclinePace,
        eye_height: f32,
    ) -> Self {
        Self::with_envelope(
            phase,
            jump_strength,
            gravity,
            canopy,
            surfing,
            ski_launch,
            incline,
            eye_height,
            BodyEnvelope::youth(),
        )
    }

    /// Secondary constructor calculating jump velocity from configured jump height and gravity.
    pub fn calibrated(jump_height: f32, gravity: f32, eye_height: f32) -> Self {
        let jump_strength = (2.0 * gravity * jump_height).max(0.0).sqrt();
        Self::new(
            FlightPhase::Grounded(GroundedFlight::human()),
            jump_strength,
            AsymmetricGravity::terrestrial(gravity),
            CanopyBraking::calibrated(),
            SlopeSurfing::calibrated(),
            SkiLaunch::calibrated(),
            InclinePace::calibrated(),
            eye_height,
        )
    }

    /// Secondary constructor initializing in grounded state with authentic Earth gravity and realistic human leap.
    #[cfg(test)]
    pub fn terrestrial(eye_height: f32) -> Self {
        Self::calibrated(0.522, 9.81, eye_height)
    }
}

impl GravitationalFlight for SurfaceFlight {
    fn jump(&mut self) {
        self.state.jump_queued = true;
    }

    fn ground(&mut self) {
        self.state.phase = FlightPhase::Grounded(GroundedFlight::human());
        self.state.jump_queued = false;
        self.aero.jetpack.1 = true;
        self.aero.jetpack.2 = 0.0;
    }

    fn sync_jetpack(&mut self, equipped: bool) {
        self.aero.jetpack.0 = equipped;
    }

    fn jetpack_firing(&self) -> bool {
        self.aero.jetpack.0 && self.aero.jetpack.2 > 0.0
    }

    fn apply_envelope(&mut self, envelope: BodyEnvelope) {
        self.aero.envelope = envelope;
    }

    fn advance(
        &mut self,
        dt: f32,
        position: Vec3,
        stride: Vec3,
        gait: &dyn LocomotionGait,
        surface_up: Vec3,
        world: &dyn PlanetaryWorld,
    ) -> Vec3 {
        let crust = self.aero.envelope.crust(world);
        let in_shaft = crust.in_deep_shaft(position, surface_up, self.state.eye_height);
        self.aero.jetpack.2 = (self.aero.jetpack.2 - dt).max(0.0);
        if matches!(self.state.phase, FlightPhase::Grounded(_)) {
            self.aero.jetpack.1 = true;
        }
        if std::mem::take(&mut self.state.jump_queued) {
            let leap_speed = gait.pace_leap(self.state.jump_strength);
            if matches!(self.state.phase, FlightPhase::Airborne(_)) {
                if self.aero.jetpack.0 && self.aero.jetpack.1 {
                    self.aero.jetpack.1 = false;
                    self.aero.jetpack.2 = 0.24;
                    acoustics::AcousticWave::thump(&acoustics::ColdGasPuff::studio());
                    self.state.phase = FlightPhase::Airborne(AirborneFlight::new(
                        leap_speed * 1.18,
                        StepThreshold::human_stride(),
                    ));
                }
            } else if in_shaft {
                self.state.phase = FlightPhase::Airborne(AirborneFlight::new(
                    leap_speed,
                    StepThreshold::human_stride(),
                ));
            } else {
                let (launch_speed, launch_momentum) = self.slope.ski_launch.evaluate_launch(
                    leap_speed,
                    stride,
                    surface_up,
                    position,
                    dt,
                    self.state.eye_height,
                    world,
                );
                self.state.phase = self.state.phase.launch(launch_speed, launch_momentum);
            }
        }

        let context = FlightContext::new(
            dt,
            position,
            stride,
            surface_up,
            self.state.eye_height,
            self.aero.envelope,
            &self.aero.gravity,
            self.aero.canopy,
            self.slope.surfing,
            self.slope.incline,
            gait,
            world,
        );
        let advanced = self.state.phase.advance(&context).apply(&mut self.state.phase);
        let next_pos = if in_shaft {
            context.confine_crust(advanced)
        } else {
            advanced
        };
        if let Some(rim) = crust.catch_shaft_rim(position, next_pos, surface_up, self.state.eye_height) {
            self.state.phase = FlightPhase::Grounded(GroundedFlight::human());
            return rim;
        }
        if world.lethal_at(next_pos) || world.lethal_at(position) {
            self.state.phase = FlightPhase::Airborne(AirborneFlight::new(0.0, StepThreshold::human_stride()));
            return if world.lethal_at(position) { position } else { next_pos };
        }
        next_pos
    }
}
