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

/// Pilot 3D gaze, vertical thruster command, plume timer, and queued/equipped flags (`4` fields).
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
        if on { self.flags |= Self::JETPACK_BIT; } else { self.flags &= !Self::JETPACK_BIT; }
    }
    pub(crate) fn take_kick(&mut self) -> bool {
        let kicked = (self.flags & Self::ASCEND_BIT) != 0;
        self.clear_ascend();
        kicked
    }
    pub(crate) fn take_vertical(&mut self) -> f32 { std::mem::replace(&mut self.vertical, 0.0) }
    pub(crate) fn decay_plume(&mut self, dt: f32) { self.plume_timer = (self.plume_timer - dt).max(0.0); }
    pub(crate) fn fire_jetpack(&mut self) {
        if self.plume_timer <= 0.04 {
            acoustics::AcousticWave::thump(&acoustics::ColdGasPuff::studio());
        }
        self.plume_timer = 0.24;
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

#[cfg(test)]
mod tests {
    use glam::{Quat, Vec3};
    use super::{EvaCollarAttitude, EvaJetpackDrive};

    #[test]
    fn collar_attitude_holds_steady_inside_65_deg_rotates_smoothly_beyond_and_stops_immediately() {
        let collar = EvaCollarAttitude::pressurized();
        let base = Quat::IDENTITY;

        // Inside +-65 deg: head looks freely while torso stays completely steady
        let view_55_up = Quat::from_rotation_x(55.0_f32.to_radians());
        let view_60_dn = Quat::from_rotation_x(-60.0_f32.to_radians());
        assert_eq!(collar.rotate_body(base, view_55_up, 0.0, 0.1), base);
        assert_eq!(collar.rotate_body(base, view_60_dn, 0.0, 0.1), base);

        // Beyond +65 deg (e.g. +85 deg): torso rotates smoothly upward at a capped rate <= ~60 deg/s
        let view_85_up = Quat::from_rotation_x(85.0_f32.to_radians());
        let tilted = collar.rotate_body(base, view_85_up, 0.0, 0.25);
        let delta_deg = base.angle_between(tilted).to_degrees();
        assert!(
            delta_deg > 5.0 && delta_deg < 17.0,
            "Collar follow-through over 0.25 s must rotate smoothly and stay capped (delta={delta_deg:.2} deg)"
        );
        let tilted_up = tilted * Vec3::Y;
        assert!(tilted_up.z > 0.05, "Looking up past +65 deg must tilt body head-back / nozzles-forward (up={tilted_up:?})");

        // Returning head back inside +-65 deg stops body rotation instantaneously (zero overshoot)
        assert_eq!(collar.rotate_body(tilted, view_55_up, 0.0, 0.25), tilted);

        // Sustained hold past +88 deg completes a full overhead loop past 180 deg with zero gimbal lock
        let view_88_up = Quat::from_rotation_x(88.0_f32.to_radians());
        let mut rot = base;
        for _ in 0..160 {
            rot = collar.rotate_body(rot, view_88_up, 0.0, 0.02);
        }
        assert!((rot * Vec3::Y).y < -0.5, "Sustained collar pitch must invert cleanly past 90 deg (up={:?})", rot * Vec3::Y);

        // Alt + D (+1.0) rolls right (+Y tilts toward +X), Alt + A (-1.0) rolls back left
        let rolled_right = collar.rotate_body(base, Quat::IDENTITY, 1.0, 0.3);
        assert!((rolled_right * Vec3::Y).x > 0.30, "Alt + D must roll body clockwise/right (up={:?})", rolled_right * Vec3::Y);
        let rolled_back = collar.rotate_body(rolled_right, Quat::IDENTITY, -1.0, 0.3);
        assert!((rolled_back * Vec3::Y - Vec3::Y).length() < 1e-3, "Alt + A must roll body back counter-clockwise");
    }

    #[test]
    fn cold_gas_space_ascends_smoothly_and_ctrl_or_downward_gaze_flies_back() {
        let drive = EvaJetpackDrive::cold_gas();
        let up = Vec3::Y;
        let gaze_flat = Vec3::NEG_Z;

        // 1. Single tick of Space must accelerate smoothly (~0.14 m/s), never explode to max speed
        let (v1, firing1) = drive.step_free_drift(0.02, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 1.0, gaze_flat, up);
        assert!(firing1);
        assert!(
            v1.y > 0.05 && v1.y < 0.30,
            "Single tick of Space must accelerate smoothly, got vy={:.3}",
            v1.y
        );

        // 2. Holding LCtrl (vertical = -1.0) reverses upward velocity and descends back toward the rocket
        let mut vel = Vec3::new(0.0, 3.0, 0.0);
        for _ in 0..40 {
            let (next, firing) = drive.step_free_drift(0.02, vel, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, -1.0, gaze_flat, up);
            assert!(firing);
            vel = next;
        }
        assert!(vel.y < -1.5, "Holding descend (LCtrl) must reverse upward drift and fly back down (vy={:.2})", vel.y);

        // 3. Looking straight down at the rocket and holding W flies straight downward in 3D
        let gaze_down = Vec3::new(0.0, -0.92, -0.39).normalize();
        let stride_w = Vec3::new(0.0, 0.0, -0.12);
        let (v_down, firing_down) = drive.step_free_drift(0.02, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, stride_w, 0.0, gaze_down, up);
        assert!(firing_down);
        assert!(
            v_down.y < -0.08,
            "Looking down at rocket and pressing W must thrust downward in 3D (vy={:.3})",
            v_down.y
        );

        // 4. Releasing keys smoothly damps velocity back to a calm hover
        let mut coast = Vec3::new(0.0, 4.0, 0.0);
        for _ in 0..80 {
            let (next, firing) = drive.step_free_drift(0.02, coast, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 0.0, gaze_flat, up);
            assert!(!firing);
            coast = next;
        }
        assert!(coast.length() < 0.15, "Idle MMU stabilizer must brake relative drift to hover (v={:.3})", coast.length());
    }

    #[test]
    fn cold_gas_jetpack_preserves_high_speed_moving_ship_reference_velocity() {
        let drive = EvaJetpackDrive::cold_gas();
        let ship_vel = Vec3::new(120.0, 0.0, -45.0);
        let up = Vec3::Y;
        let gaze = Vec3::NEG_Z;

        // Pressing Space beside a 128 m/s moving ship must add smooth upward thrust WITHOUT clamping away ship_vel!
        let (v_after, firing) = drive.step_free_drift(0.02, ship_vel, ship_vel, Vec3::ZERO, Vec3::ZERO, 1.0, gaze, up);
        assert!(firing);
        let rel = v_after - ship_vel;
        assert!(
            (v_after.x - ship_vel.x).abs() < 1e-4 && (v_after.z - ship_vel.z).abs() < 1e-4,
            "Jetpack must preserve moving ship orbital velocity (got {v_after:?}, expected near {ship_vel:?})"
        );
        assert!(rel.y > 0.05 && rel.y < 0.30, "Relative upward thrust must stay smooth (rel={rel:?})");

        // Releasing keys must stabilize relative to ship_vel (still matching 128 m/s), NOT world origin!
        let mut v = ship_vel + Vec3::new(0.0, 3.0, 0.0);
        for _ in 0..80 {
            let (next, _) = drive.step_free_drift(0.02, v, ship_vel, Vec3::ZERO, Vec3::ZERO, 0.0, gaze, up);
            v = next;
        }
        assert!(
            (v - ship_vel).length() < 0.15,
            "Idle stabilizer must hover beside moving ship (rel_err={:.3})",
            (v - ship_vel).length()
        );
    }
}
