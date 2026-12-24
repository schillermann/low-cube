#[cfg(test)]
mod tests;

use glam::{Quat, Vec3};

const COLD_GAS_ACCEL: f32 = 6.8;
const COLD_GAS_MAX_REL_SPEED: f32 = 7.5;
const COLD_GAS_BOOST_ACCEL: f32 = 11.2;
const COLD_GAS_BOOST_MAX_SPEED: f32 = 13.5;
const COLD_GAS_STABILIZER_DAMP: f32 = 2.4;
const COLLAR_DEADZONE_RAD: f32 = 1.1345; // 65 degrees: free helmet look before suit RCS pitches body
const COLLAR_LIMIT_RAD: f32 = 1.54;
const COLLAR_MAX_RATE_RAD_S: f32 = 1.05; // ~60 deg/s capped, zero-overshoot follow-through
const EVA_ROLL_RATE_RAD_S: f32 = 1.35; // ~77 deg/s smooth Alt+A/D roll in free 0g space

/// Concrete pressurized-collar EVA attitude controller handling `±65°` collar pitch and `Alt + A/D` roll (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct EvaCollarAttitude {
    deadzone_rad: f32,
    max_rate_rad_s: f32,
    roll_rate_rad_s: f32,
}

impl EvaCollarAttitude {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(deadzone_rad: f32, max_rate_rad_s: f32, roll_rate_rad_s: f32) -> Self {
        Self { deadzone_rad, max_rate_rad_s, roll_rate_rad_s }
    }

    /// Secondary constructor calibrated for an EVA helmet neck-ring (`±65°` deadzone, max `~60°/s` pitch, `~77°/s` roll).
    pub const fn pressurized() -> Self {
        Self::new(COLLAR_DEADZONE_RAD, COLLAR_MAX_RATE_RAD_S, EVA_ROLL_RATE_RAD_S)
    }

    /// Rotates `surface_rot` smoothly past `±65°` collar pitch and rolls around gaze forward on `Alt + A/D`.
    pub fn rotate_body(self, surface_rot: Quat, local_view: Quat, roll_input: f32, dt: f32) -> Quat {
        if dt <= 0.0 {
            return surface_rot;
        }
        let mut next = surface_rot;
        let local_fwd = local_view * Vec3::NEG_Z;
        let pitch = local_fwd.y.clamp(-1.0, 1.0).asin();
        let abs_pitch = pitch.abs();
        if abs_pitch > self.deadzone_rad {
            let span = (COLLAR_LIMIT_RAD - self.deadzone_rad).max(0.05);
            let excess = ((abs_pitch - self.deadzone_rad) / span).clamp(0.0, 1.0);
            let angle = pitch.signum() * self.max_rate_rad_s * (excess * excess) * dt;
            let world_right = ((next * local_view) * Vec3::X).normalize_or_zero();
            if world_right.length_squared() >= 1e-6 {
                next = (Quat::from_axis_angle(world_right, angle) * next).normalize();
            }
        }
        if roll_input.abs() > 1e-4 {
            let world_fwd = ((next * local_view) * Vec3::NEG_Z).normalize_or_zero();
            if world_fwd.length_squared() >= 1e-6 {
                let roll_angle = roll_input.clamp(-1.0, 1.0) * self.roll_rate_rad_s * dt;
                next = (Quat::from_axis_angle(world_fwd, roll_angle) * next).normalize();
            }
        }
        next
    }
}

/// Pilot 3D gaze, vertical thruster command, plume timer, and queued/equipped/firing/cadence flags (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct EvaPilotCue {
    gaze: Vec3,
    vertical: f32,
    plume_timer: f32,
    flags: u8,
}

impl EvaPilotCue {
    const ASCEND_BIT: u8 = 0x01;
    const JETPACK_BIT: u8 = 0x02;
    const FIRING_BIT: u8 = 0x04;
    const LOW_MASK: u8 = 0x0F;

    pub(crate) const fn new(gaze: Vec3, vertical: f32, plume_timer: f32, flags: u8) -> Self {
        Self { gaze, vertical, plume_timer, flags }
    }

    pub(crate) const fn calm() -> Self { Self::new(Vec3::NEG_Z, 0.0, 0.0, 0) }
    pub(crate) const fn gaze(self) -> Vec3 { self.gaze }
    pub(crate) const fn jetpack_equipped(self) -> bool { (self.flags & Self::JETPACK_BIT) != 0 }
    pub(crate) fn jetpack_firing(self) -> bool { self.jetpack_equipped() && self.plume_timer > 0.0 }
    pub(crate) fn queue_ascend(&mut self) { self.flags |= Self::ASCEND_BIT; }
    pub(crate) fn clear_ascend(&mut self) { self.flags &= !Self::ASCEND_BIT; }
    pub(crate) fn set_vertical(&mut self, vertical: f32) { self.vertical = vertical; }

    pub(crate) fn set_gaze(&mut self, facing: Vec3) {
        if facing.length_squared() > 1e-4 {
            self.gaze = facing.normalize();
        }
    }

    pub(crate) fn set_jetpack(&mut self, on: bool) {
        if on {
            self.flags |= Self::JETPACK_BIT;
        } else {
            self.flags &= !Self::JETPACK_BIT;
            self.release_jetpack();
        }
    }

    pub(crate) fn take_kick(&mut self) -> bool {
        let kicked = (self.flags & Self::ASCEND_BIT) != 0;
        self.clear_ascend();
        kicked
    }

    pub(crate) fn take_vertical(&mut self) -> f32 { std::mem::replace(&mut self.vertical, 0.0) }
    pub(crate) fn decay_plume(&mut self, dt: f32) { self.plume_timer = (self.plume_timer - dt).max(0.0); }

    pub(crate) fn thrust_jetpack(&mut self, boosted: bool) {
        if (self.flags & Self::FIRING_BIT) == 0 {
            let cadence = u32::from(self.flags >> 4);
            acoustics::AcousticWave::thump(&acoustics::ColdGasPuff::valve_open(cadence));
            let next_cadence = ((cadence.wrapping_add(1)) & 0x0F) as u8;
            self.flags = (self.flags & Self::LOW_MASK) | Self::FIRING_BIT | (next_cadence << 4);
        }
        acoustics::JetpackDemand::firing(boosted).publish();
        self.plume_timer = 0.16;
    }

    pub(crate) fn release_jetpack(&mut self) {
        if (self.flags & Self::FIRING_BIT) != 0 {
            self.flags &= !Self::FIRING_BIT;
            acoustics::JetpackDemand::silent().publish();
            acoustics::AcousticWave::thump(&acoustics::ColdGasPuff::shutoff());
        }
    }
}

/// Concrete 6-way cold-gas MMU jetpack velocity controller operating relative to a ship reference velocity (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct EvaJetpackDrive {
    thrust_accel: f32,
    max_rel_speed: f32,
    damp_rate: f32,
}

impl EvaJetpackDrive {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(thrust_accel: f32, max_rel_speed: f32, damp_rate: f32) -> Self {
        Self { thrust_accel, max_rel_speed, damp_rate }
    }

    /// Secondary constructor calibrated for EVA cold-gas nitrogen MMU maneuvering around spacecraft.
    pub const fn cold_gas() -> Self {
        Self::new(COLD_GAS_ACCEL, COLD_GAS_MAX_REL_SPEED, COLD_GAS_STABILIZER_DAMP)
    }

    /// Secondary constructor calibrated for full main-nozzle cold-gas overdrive boost (`Sprint` held).
    pub const fn cold_gas_boost() -> Self {
        Self::new(COLD_GAS_BOOST_ACCEL, COLD_GAS_BOOST_MAX_SPEED, COLD_GAS_STABILIZER_DAMP)
    }

    fn gaze_aligned_command(stride: Vec3, gaze: Vec3, active_up: Vec3) -> Vec3 {
        if stride.length_squared() <= 1e-8 {
            return Vec3::ZERO;
        }
        let flat_gaze = gaze - active_up * gaze.dot(active_up);
        let dir = if flat_gaze.length_squared() > 1e-4 {
            let fwd_flat = flat_gaze.normalize();
            let right_axis = fwd_flat.cross(active_up).normalize_or_zero();
            gaze.normalize_or_zero() * stride.dot(fwd_flat) + right_axis * stride.dot(right_axis)
        } else {
            stride
        };
        if dir.length_squared() > 1e-8 { dir.normalize() } else { Vec3::ZERO }
    }

    /// Steps relative cold-gas velocity using full 3D gaze `W/S`, lateral `A/D`, vertical `Space/Ctrl`, and idle stabilization.
    pub fn step_free_drift(
        self,
        dt: f32,
        velocity: Vec3,
        anchor_vel: Vec3,
        g_dv: Vec3,
        stride: Vec3,
        vertical: f32,
        gaze: Vec3,
        active_up: Vec3,
    ) -> (Vec3, bool) {
        let rel_v = velocity - anchor_vel;
        let cmd_3d = Self::gaze_aligned_command(stride, gaze, active_up);
        let vert_cmd = if vertical.abs() > 0.1 { active_up * vertical.clamp(-1.0, 1.0) } else { Vec3::ZERO };
        let combined = cmd_3d + vert_cmd;
        if combined.length_squared() > 1e-6 {
            let jet_dv = combined.normalize() * (self.thrust_accel * dt);
            let next_rel = (rel_v + jet_dv).clamp_length_max(self.max_rel_speed) + g_dv;
            (anchor_vel + next_rel, true)
        } else {
            let damp = (1.0 - self.damp_rate * dt).clamp(0.0, 1.0);
            (anchor_vel + rel_v * damp + g_dv, false)
        }
    }
}

/// Polymorphic EVA velocity regime preserving ship reference velocity (`anchor`) for Galilean jetpack flight.
#[derive(Clone, Copy, Debug)]
pub(crate) enum EvaTrajectory {
    Inertial { velocity: Vec3, anchor: Vec3 },
    FreeFall { velocity: Vec3, anchor: Vec3 },
}

impl EvaTrajectory {
    pub(crate) const fn resting() -> Self {
        Self::Inertial { velocity: Vec3::ZERO, anchor: Vec3::ZERO }
    }

    pub(crate) const fn velocity(self) -> Vec3 {
        match self {
            Self::Inertial { velocity, .. } | Self::FreeFall { velocity, .. } => velocity,
        }
    }

    pub(crate) const fn anchor(self) -> Vec3 {
        match self {
            Self::Inertial { anchor, .. } | Self::FreeFall { anchor, .. } => anchor,
        }
    }

    pub(crate) const fn with_velocity(self, velocity: Vec3) -> Self {
        match self {
            Self::Inertial { anchor, .. } => Self::Inertial { velocity, anchor },
            Self::FreeFall { anchor, .. } => Self::FreeFall { velocity, anchor },
        }
    }

    pub(crate) const fn with_anchor(self, anchor: Vec3) -> Self {
        match self {
            Self::Inertial { velocity, .. } => Self::Inertial { velocity, anchor },
            Self::FreeFall { velocity, .. } => Self::FreeFall { velocity, anchor },
        }
    }

    pub(crate) const fn free_fall(self) -> bool {
        matches!(self, Self::FreeFall { .. })
    }
}
