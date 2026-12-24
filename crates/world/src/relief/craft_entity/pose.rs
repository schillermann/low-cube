use glam::{Mat4, Quat, Vec3};
use crate::frame::SurfaceFrame;
use crate::wire_vector::{WireSlice, WireVector};

/// Compact 48-byte quaternion pose and wheel state of a living vehicle (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraftPose {
    origin: Vec3,
    orientation: Quat,
    heading: Vec3,
    wheel_motion: (f32, f32),
}

impl CraftPose {
    pub const WIRE_BYTES: usize = 48;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: Vec3, orientation: Quat, heading: Vec3, wheel_motion: (f32, f32)) -> Self {
        Self { origin, orientation, heading, wheel_motion }
    }

    pub const fn parked(origin: Vec3, orientation: Quat, heading: Vec3) -> Self {
        Self::new(origin, orientation, heading, (0.0, 0.0))
    }

    pub const fn origin(self) -> Vec3 { self.origin }
    pub const fn hull_rotation(self) -> Quat { self.orientation }
    pub const fn heading(self) -> Vec3 { self.heading }
    pub fn normal(self) -> Vec3 { self.orientation * Vec3::Y }
    pub const fn wheel_spin(self) -> f32 { self.wheel_motion.0 }
    pub const fn steer_turn(self) -> f32 { self.wheel_motion.1 }

    pub fn stationary(self) -> bool {
        self.wheel_motion.0.abs() <= 1e-4 && self.wheel_motion.1.abs() <= 1e-4
    }

    pub const fn with_origin(self, origin: Vec3) -> Self {
        Self::new(origin, self.orientation, self.heading, self.wheel_motion)
    }

    pub const fn with_motion(self, wheel_spin: f32, steer_turn: f32) -> Self {
        Self::new(self.origin, self.orientation, self.heading, (wheel_spin, steer_turn))
    }

    pub(in crate::relief) fn surface_frame(self) -> SurfaceFrame {
        SurfaceFrame::new(
            self.orientation * Vec3::X,
            self.orientation * Vec3::Z,
            self.orientation * Vec3::Y,
            0.0,
        )
    }

    pub fn model_matrix(self) -> Mat4 {
        let frame = self.surface_frame();
        let shift = self.origin - frame.point_at(0.25, 0.25, 0.0);
        Mat4::from_cols(
            frame.tangent().extend(0.0),
            frame.normal().extend(0.0),
            frame.bitangent().extend(0.0),
            shift.extend(1.0),
        )
    }

    pub fn world_seat_at(self, local_seat: Vec3) -> (Vec3, Vec3, Vec3) {
        (self.world_point_at(local_seat), self.heading, self.normal())
    }

    pub fn world_point_at(self, local_pt: Vec3) -> Vec3 {
        self.origin + self.orientation * local_pt
    }

    pub fn local_point_of(self, world_pos: Vec3) -> Vec3 {
        self.orientation.inverse() * (world_pos - self.origin)
    }

    pub(crate) fn grid_basis(self, frame: &SurfaceFrame) -> (i32, i32, i32, i32) {
        let unfold = Quat::from_rotation_arc(self.normal().normalize_or_zero(), frame.normal());
        let (t_flat, b_flat) = (unfold * (self.orientation * Vec3::X), unfold * (self.orientation * Vec3::Z));
        let (du, dv) = (t_flat.dot(frame.tangent()), t_flat.dot(frame.bitangent()));
        let (rxx, rxy) = if du.abs() >= dv.abs() {
            (if du >= 0.0 { 1 } else { -1 }, 0)
        } else {
            (0, if dv >= 0.0 { 1 } else { -1 })
        };
        let (bu, bv) = (b_flat.dot(frame.tangent()), b_flat.dot(frame.bitangent()));
        let (ryx, ryy) = if rxx != 0 {
            (0, if bv >= 0.0 { 1 } else { -1 })
        } else {
            (if bu >= 0.0 { 1 } else { -1 }, 0)
        };
        (rxx, rxy, ryx, ryy)
    }

    pub fn steered(self, delta_yaw: f32) -> Self {
        self.rotated(Quat::from_axis_angle(self.normal(), delta_yaw))
    }

    pub fn rotated(self, rot: Quat) -> Self {
        Self::new(
            self.origin,
            (rot * self.orientation).normalize(),
            (rot * self.heading).normalize_or_zero(),
            self.wheel_motion,
        )
    }

    pub fn relocated(self, next_origin: Vec3, next_up: Vec3) -> Self {
        let up = self.normal();
        if up.dot(next_up) < 0.99999 {
            let rot = Quat::from_rotation_arc(up, next_up);
            Self::new(
                next_origin,
                (rot * self.orientation).normalize(),
                (rot * self.heading).normalize_or_zero(),
                self.wheel_motion,
            )
        } else {
            Self::new(next_origin, self.orientation, self.heading, self.wheel_motion)
        }
    }

    pub fn interpolated(self, target: Self, alpha: f32) -> Self {
        let t = alpha.clamp(0.0, 1.0);
        if (target.origin - self.origin).length_squared() > 36_000_000.0
            || self.normal().dot(target.normal()) < -0.5
        {
            return target;
        }
        let origin = self.origin.lerp(target.origin, t);
        let orientation = self.orientation.slerp(target.orientation, t).normalize();
        let next_up = orientation * Vec3::Y;
        let raw_h = self.heading.lerp(target.heading, t);
        let h_ortho = raw_h - next_up * raw_h.dot(next_up);
        let heading = if h_ortho.length_squared() > 1e-6 { h_ortho.normalize() } else { target.heading };
        let spin = if (target.wheel_motion.0 - self.wheel_motion.0).abs() <= 24.0 {
            self.wheel_motion.0 + (target.wheel_motion.0 - self.wheel_motion.0) * t
        } else {
            target.wheel_motion.0
        };
        let steer = if target.wheel_motion.1.abs() >= 3.5 || self.wheel_motion.1.abs() >= 3.5 {
            target.wheel_motion.1
        } else {
            self.wheel_motion.1 + (target.wheel_motion.1 - self.wheel_motion.1) * t
        };
        Self::new(origin, orientation, heading, (spin, steer))
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        WireVector::new(self.origin).inscribe(out);
        for c in self.orientation.to_array() {
            out.extend_from_slice(&c.to_le_bytes());
        }
        WireVector::new(self.heading).inscribe(out);
        out.extend_from_slice(&self.wheel_motion.0.to_le_bytes());
        out.extend_from_slice(&self.wheel_motion.1.to_le_bytes());
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < Self::WIRE_BYTES {
            return None;
        }
        let origin = WireSlice::new(&bytes[0..12]).vec3()?;
        let q = Quat::from_xyzw(
            f32::from_le_bytes(bytes[12..16].try_into().ok()?),
            f32::from_le_bytes(bytes[16..20].try_into().ok()?),
            f32::from_le_bytes(bytes[20..24].try_into().ok()?),
            f32::from_le_bytes(bytes[24..28].try_into().ok()?),
        );
        if !q.is_finite() || q.length_squared() < 0.25 {
            return None;
        }
        let heading = WireSlice::new(&bytes[28..40]).vec3()?;
        if heading.length_squared() < 0.25 {
            return None;
        }
        let spin = f32::from_le_bytes(bytes[40..44].try_into().ok()?);
        let steer = f32::from_le_bytes(bytes[44..48].try_into().ok()?);
        if !spin.is_finite() || !steer.is_finite() {
            return None;
        }
        Some((Self::new(origin, q.normalize(), heading.normalize(), (spin, steer)), Self::WIRE_BYTES))
    }
}

/// Polymorphic vehicle crew occupancy state avoiding `Option<u32>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatOccupancy {
    Vacant,
    Helmed { pilot_slot: u32 },
    Crewed { pilot_slot: u32, guests: [u32; 3] },
}

impl SeatOccupancy {
    pub const fn helmed_by(self, slot: u32) -> bool {
        match self {
            Self::Vacant => false,
            Self::Helmed { pilot_slot } | Self::Crewed { pilot_slot, .. } => pilot_slot == slot,
        }
    }

    pub const fn vacant(self) -> bool {
        matches!(self, Self::Vacant)
    }

    pub const fn try_claim_helm(self, slot: u32) -> Option<Self> {
        match self {
            Self::Vacant => Some(Self::Helmed { pilot_slot: slot }),
            Self::Helmed { pilot_slot } if pilot_slot == slot => Some(self),
            Self::Crewed { pilot_slot, .. } if pilot_slot == slot => Some(self),
            Self::Helmed { .. } | Self::Crewed { .. } => None,
        }
    }
}
