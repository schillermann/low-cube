use glam::Vec3;
use world::{AttitudeGuidance, GearFold, PilotOrder, VehicleAssembly};
use crate::controls::LocomotionTarget;
use crate::menu::GuidanceReadout;
use super::acoustics::HullBurnPulse;
use super::ignition::EngineIgnition;
use super::overdrive::{DriveThrottle, OverdriveReadout, OverdriveThrottle};
use super::residue::FlightResidue;
use super::throttle::ThrottleLever;

/// Cockpit 6-DOF directional thruster burn collector implementing `LocomotionTarget` (`4` fields).
pub(super) struct ConsolePedals {
    planar: (f32, f32),
    vertical: f32,
    roll: f32,
    stick: (f32, f32),
}

impl ConsolePedals {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        planar: (f32, f32),
        vertical: f32,
        roll: f32,
        stick: (f32, f32),
    ) -> Self {
        Self { planar, vertical, roll, stick }
    }

    pub(super) const fn idle() -> Self {
        Self::new((0.0, 0.0), 0.0, 0.0, (0.0, 0.0))
    }

    pub(super) const fn throttle_delta(&self) -> f32 {
        self.planar.1
    }

    pub(super) fn stick_channels(&self, flipping: bool, throttle: &dyn DriveThrottle) -> (f32, f32, f32) {
        let stick_z = if flipping && self.stick.1.abs() < 0.85 { 0.85 } else { self.stick.1 };
        let stick_x = if self.stick.0.abs() >= self.roll.abs() { self.stick.0 } else { self.roll };
        (stick_x, stick_z, throttle.applied(self.vertical))
    }

    pub(super) fn to_order(
        &self,
        throttle: &dyn DriveThrottle,
        omega_local: Vec3,
        guidance: AttitudeGuidance,
    ) -> PilotOrder {
        let vert = throttle.applied(self.vertical);
        let linear = Vec3::new(self.planar.0, vert, 0.0);
        let angular = Vec3::new(-self.stick.1, -self.stick.0, self.roll);
        PilotOrder::from_channels(linear, angular, omega_local, guidance)
    }
}

impl LocomotionTarget for ConsolePedals {
    fn travel(&mut self, direction: Vec3) {
        self.planar = (direction.x, direction.y);
    }
    fn jump(&mut self) {}
    fn sneak(&mut self) {
        self.vertical -= 1.0;
    }
    fn sprint(&mut self) {}
    fn roll(&mut self, roll_dir: f32) {
        self.roll = roll_dir.clamp(-1.0, 1.0);
    }
    fn steer_stick(&mut self, yaw: f32, pitch: f32) {
        self.stick = (
            (self.stick.0 + yaw).clamp(-1.0, 1.0),
            (self.stick.1 + pitch).clamp(-1.0, 1.0),
        );
    }
}

/// Smooth hydraulic landing-gear retraction state transitioning `[0.0 = deployed .. 1.0 = stowed]` (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct GearHydraulic {
    stowing: bool,
    fold: f32,
}

impl GearHydraulic {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(stowing: bool, fold: f32) -> Self {
        Self { stowing, fold }
    }

    fn restored(fold: GearFold) -> Self {
        Self::new(fold.retracted(), fold.normalized())
    }

    const fn toggled(self) -> Self {
        Self::new(!self.stowing, self.fold)
    }

    fn advanced(self, dt: f32) -> Self {
        let rate = 1.45 * dt.max(0.0);
        let next = if self.stowing {
            (self.fold + rate).min(1.0)
        } else {
            (self.fold - rate).max(0.0)
        };
        Self::new(self.stowing, next)
    }

    const fn gear_fold(self) -> GearFold {
        GearFold::new(self.fold)
    }
}

/// Encapsulated flight guidance + retro-flip + gear state, `HullBurnPulse`, propulsion trim, and `FlightResidue`.
#[derive(Clone, Copy, Debug)]
pub(super) struct HelmTrim {
    flags: (AttitudeGuidance, bool, GearHydraulic),
    pulse: HullBurnPulse,
    order_ballast: (PilotOrder, f32, OverdriveThrottle<ThrottleLever>, EngineIgnition),
    residue: FlightResidue,
}

impl HelmTrim {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        flags: (AttitudeGuidance, bool, GearHydraulic),
        pulse: HullBurnPulse,
        order_ballast: (PilotOrder, f32, OverdriveThrottle<ThrottleLever>, EngineIgnition),
        residue: FlightResidue,
    ) -> Self {
        Self { flags, pulse, order_ballast, residue }
    }

    pub(super) fn boarded(ignition: EngineIgnition, gear: GearFold) -> Self {
        Self::new(
            (AttitudeGuidance::Engaged, false, GearHydraulic::restored(gear)),
            HullBurnPulse::silent(),
            (PilotOrder::idle(), 0.0, OverdriveThrottle::nominal(ThrottleLever::off()), ignition),
            FlightResidue::clean(),
        )
    }

    pub(super) fn pose_channels(self) -> (f32, f32) {
        let (spin, turn) = self.order_ballast.0.pose_motion();
        let code = (turn - 4.0).round().max(0.0) as u32;
        let packed = code | (self.flags.2.gear_fold().pack_step() << 21);
        (spin, 4.0 + (packed as f32))
    }

    pub(super) const fn active_order(self) -> PilotOrder {
        self.order_ballast.0
    }

    pub(super) const fn cargo_ballast(self) -> f32 {
        self.order_ballast.1
    }

    pub(super) fn sync_cargo_ballast(&mut self, cargo_mass: f32) {
        self.order_ballast.1 = cargo_mass.max(0.0);
    }

    pub(super) fn adjust_throttle(&mut self, delta_cmd: f32, dt: f32) -> OverdriveThrottle<ThrottleLever> {
        self.order_ballast.2 = self.order_ballast.2.adjusted(delta_cmd, dt);
        self.order_ballast.2
    }

    pub(super) fn toggle_engine(&mut self) -> bool {
        self.order_ballast.3 = self.order_ballast.3.toggled();
        self.order_ballast.2 = self.order_ballast.2.cutoff();
        self.order_ballast.0 = PilotOrder::from_channels(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Manual);
        self.flags.1 = false;
        true
    }

    pub(super) fn cutoff_engine(&mut self) {
        self.order_ballast.3 = EngineIgnition::Offline;
        self.order_ballast.2 = self.order_ballast.2.cutoff();
        self.order_ballast.0 = PilotOrder::from_channels(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Manual);
        self.flags.1 = false;
    }

    pub(super) const fn engine_ignition(self) -> EngineIgnition {
        self.order_ballast.3
    }

    pub(super) const fn engine_live(self) -> bool {
        self.order_ballast.3.live()
    }

    pub(super) fn advance_ignition(&mut self, dt: f32) {
        self.order_ballast.3 = self.order_ballast.3.advanced(dt);
    }

    pub(super) fn residue_mut(&mut self) -> &mut FlightResidue {
        &mut self.residue
    }

    pub(super) const fn attitude_guidance(self) -> AttitudeGuidance {
        self.flags.0
    }

    pub(super) fn cancel_flip(&mut self) {
        self.flags.1 = false;
    }

    pub(super) const fn flipping(self) -> bool {
        self.flags.1
    }

    pub(super) fn toggle_retro(&mut self, capable: bool, moving: bool) -> super::super::RetroFlipOutcome {
        if !capable || !self.engine_live() || !self.flags.0.engaged() || !moving {
            return super::super::RetroFlipOutcome::Rejected;
        }
        self.flags.1 = !self.flags.1;
        if self.flags.1 {
            super::super::RetroFlipOutcome::Engaged
        } else {
            super::super::RetroFlipOutcome::Cancelled
        }
    }

    pub(super) fn toggle_guidance(&mut self, spacefaring: bool) -> bool {
        if !spacefaring {
            return false;
        }
        self.flags.0 = self.flags.0.toggled();
        if !self.flags.0.engaged() {
            self.flags.1 = false;
        }
        true
    }

    pub(super) fn toggle_landing_gear(&mut self, spacefaring: bool) -> bool {
        if !spacefaring {
            return false;
        }
        self.flags.2 = self.flags.2.toggled();
        true
    }

    pub(super) fn gear_stowed(self) -> bool {
        self.flags.2.gear_fold().stowed_flush()
    }

    pub(super) fn readout(self) -> GuidanceReadout {
        if self.flags.0.engaged() {
            GuidanceReadout::Engaged
        } else {
            GuidanceReadout::Manual
        }
    }

    pub(super) fn toggle_overdrive(&mut self, fusion_equipped: bool) -> bool {
        let (next, changed) = self.order_ballast.2.toggle_overdrive(fusion_equipped, self.engine_live());
        self.order_ballast.2 = next;
        changed
    }

    pub(super) const fn overdrive_active(self) -> bool {
        self.order_ballast.2.overdrive_active()
    }

    pub(super) fn onset_g(self, crash_couch: bool) -> f32 {
        self.order_ballast.2.onset_g(crash_couch)
    }

    pub(super) fn overdrive_readout(self) -> OverdriveReadout {
        self.order_ballast.2.readout()
    }

    pub(super) fn advance_burn(
        &mut self,
        order: PilotOrder,
        assembly: &VehicleAssembly,
        proper_g: f32,
        flipping: bool,
        dt: f32,
    ) {
        self.flags.2 = self.flags.2.advanced(dt);
        self.order_ballast.2 = self.order_ballast.2.advance_thermal(
            proper_g,
            assembly.crash_couch_equipped(),
            assembly.thermal_fin_count(),
            dt,
        );
        self.order_ballast.0 = order;
        let jets = assembly.sample_thruster_jets(&order);
        let flip_capable = assembly.attitude_capable() && self.flags.0.engaged();
        self.pulse.advance(&jets, flipping, flip_capable, dt);
    }
}
