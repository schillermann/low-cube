use glam::Vec3;
use world::{AttitudeGuidance, GearFold, PilotOrder, VehicleAssembly};
use crate::controls::LocomotionTarget;
use crate::menu::GuidanceReadout;
use super::acoustics::HullBurnPulse;
use super::residue::FlightResidue;

/// Cockpit 6-DOF directional thruster burn collector implementing `LocomotionTarget` for `FlightConsole`.
pub(super) struct ConsolePedals {
    planar: (f32, f32),
    vertical: f32,
    roll: f32,
    strafe_mode: bool,
}

impl ConsolePedals {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        planar: (f32, f32),
        vertical: f32,
        roll: f32,
        strafe_mode: bool,
    ) -> Self {
        Self { planar, vertical, roll, strafe_mode }
    }

    pub(super) const fn idle() -> Self {
        Self::new((0.0, 0.0), 0.0, 0.0, false)
    }

    pub(super) fn stick_channels(&self, flipping: bool) -> (f32, f32, f32) {
        let stick_z = if flipping && self.planar.1.abs() < 0.85 { 0.85 } else { self.planar.1 };
        let stick_x = if self.planar.0.abs() >= self.roll.abs() { self.planar.0 } else { self.roll };
        (stick_x, stick_z, self.vertical)
    }

    pub(super) fn to_order(&self, omega_local: Vec3, guidance: AttitudeGuidance) -> PilotOrder {
        let (linear, angular) = if self.strafe_mode {
            (
                Vec3::new(self.planar.0, self.vertical, self.planar.1),
                Vec3::new(0.0, 0.0, self.roll),
            )
        } else {
            (
                Vec3::new(0.0, self.vertical, self.planar.1 * 0.90),
                Vec3::new(-self.planar.1, -self.planar.0, self.roll),
            )
        };
        PilotOrder::from_channels(linear, angular, omega_local, guidance)
    }
}

impl LocomotionTarget for ConsolePedals {
    fn travel(&mut self, direction: Vec3) {
        self.planar = (direction.x, direction.y);
    }
    fn jump(&mut self) {
        self.vertical += 1.0;
    }
    fn sneak(&mut self) {
        self.vertical -= 1.0;
    }
    fn sprint(&mut self) {}
    fn roll(&mut self, roll_dir: f32) {
        self.roll = roll_dir.clamp(-1.0, 1.0);
    }
    fn strafe_shift(&mut self) {
        self.strafe_mode = true;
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

    const fn deployed() -> Self {
        Self::new(false, 0.0)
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

/// Encapsulated flight guidance + retro-flip + gear/ladder state, `HullBurnPulse`, `(PilotOrder, cargo_mass)`, and `FlightResidue`.
#[derive(Clone, Copy, Debug)]
pub(super) struct HelmTrim {
    flags: (AttitudeGuidance, bool, GearHydraulic, bool),
    pulse: HullBurnPulse,
    order_ballast: (PilotOrder, f32),
    residue: FlightResidue,
}

impl HelmTrim {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        flags: (AttitudeGuidance, bool, GearHydraulic, bool),
        pulse: HullBurnPulse,
        order_ballast: (PilotOrder, f32),
        residue: FlightResidue,
    ) -> Self {
        Self { flags, pulse, order_ballast, residue }
    }

    pub(super) const fn pad_engaged() -> Self {
        Self::new(
            (AttitudeGuidance::Engaged, false, GearHydraulic::deployed(), false),
            HullBurnPulse::silent(),
            (PilotOrder::idle(), 0.0),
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

    pub(super) fn toggle_retro(&mut self, capable: bool, moving: bool) -> bool {
        if !capable || !self.flags.0.engaged() || !moving {
            return false;
        }
        self.flags.1 = !self.flags.1;
        true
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

    pub(super) fn toggle_boarding_ladder(&mut self, spacefaring: bool) -> bool {
        if !spacefaring {
            return false;
        }
        self.flags.3 = !self.flags.3;
        true
    }

    pub(super) fn readout(self) -> GuidanceReadout {
        if self.flags.0.engaged() {
            GuidanceReadout::Engaged
        } else {
            GuidanceReadout::Manual
        }
    }

    pub(super) fn advance_burn(
        &mut self,
        order: PilotOrder,
        assembly: &VehicleAssembly,
        flipping: bool,
        dt: f32,
    ) {
        self.flags.2 = self.flags.2.advanced(dt);
        self.order_ballast.0 = order;
        let jets = assembly.sample_thruster_jets(&order);
        let flip_capable = assembly.attitude_capable() && self.flags.0.engaged();
        self.pulse.advance(&jets, flipping, flip_capable, dt);
    }
}
