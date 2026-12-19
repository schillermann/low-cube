use glam::Vec3;
use super::brake_phase::BrakePhase;
use super::transfer_arc::{ARC_NODES, FlipBurnReadout, TransferArc};

/// Polymorphic Newtonian thrust-lead guidance vector eliminating boolean mode flags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BurnVector {
    ForwardLead(Vec3),
    RetroBrake(Vec3),
}

impl BurnVector {
    /// Presents `(unit_burn_dir, hud_color, cue_caption, locked)` against `nose_axis` without getters.
    pub fn present<R>(
        self,
        nose_axis: Vec3,
        f: impl FnOnce(Vec3, Vec3, &'static str, bool) -> R,
    ) -> R {
        let (raw_dir, mode_col, mode_cue) = match self {
            Self::ForwardLead(d) => (d, Vec3::new(1.00, 0.88, 0.20), "AIM"),
            Self::RetroBrake(d) => (d, Vec3::new(1.00, 0.44, 0.16), "BRAKE"),
        };
        let burn_unit = raw_dir.normalize_or_zero();
        let nose_unit = nose_axis.normalize_or_zero();
        if nose_unit.dot(burn_unit) >= 0.9962 {
            f(burn_unit, Vec3::new(0.32, 1.00, 0.64), "ON TARGET", true)
        } else {
            f(burn_unit, mode_col, mode_cue, false)
        }
    }

    /// Polymorphic in-field HUD marker label avoiding string inspection in overlays.
    pub const fn field_caption(self, locked: bool) -> &'static str {
        if locked {
            return "ON TARGET";
        }
        match self {
            Self::ForwardLead(_) => "AIM COURSE",
            Self::RetroBrake(_) => "BRAKE BURN",
        }
    }

    /// Polymorphic lower-compass steering directive `(color, caption)` avoiding string checks.
    pub fn alignment_callout(self, nose_axis: Vec3, fallback_deg: f32, aligned: bool) -> (Vec3, String) {
        self.present(nose_axis, |burn_unit, col, _, locked| {
            let nose_err = nose_axis
                .normalize_or_zero()
                .dot(burn_unit)
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees();
            if locked || (aligned && nose_err <= 8.0) {
                return (Vec3::new(0.32, 1.00, 0.64), "ON TARGET".to_string());
            }
            let shown = if nose_err > 1.0 { nose_err } else { fallback_deg };
            let text = match self {
                Self::ForwardLead(_) => format!("STEER TO AIM  {:.0} DEG", shown),
                Self::RetroBrake(_) => format!("FLIP TO BRAKE  {:.0} DEG", shown),
            };
            (col, text)
        })
    }
}

/// Immutable spacecraft position, nose axis, inertial velocity, and peak burn acceleration (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct FlightKinematics {
    ship_pos: Vec3,
    nose_axis: Vec3,
    velocity: Vec3,
    max_accel: f32,
}

impl FlightKinematics {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn calibrated(ship_pos: Vec3, nose_axis: Vec3, velocity: Vec3, max_accel: f32) -> Self {
        Self { ship_pos, nose_axis, velocity, max_accel }
    }

    pub const fn new(ship_pos: Vec3, nose_axis: Vec3, velocity: Vec3) -> Self {
        Self::calibrated(ship_pos, nose_axis, velocity, 0.0)
    }

    /// Transfers `(ship_pos, nose_axis, velocity)` to a HUD collaborator without getters.
    pub fn transfer<R>(self, f: impl FnOnce(Vec3, Vec3, Vec3) -> R) -> R {
        f(self.ship_pos, self.nose_axis, self.velocity)
    }

    /// Evaluates physical braking phase along `arc` using real craft acceleration `max_accel`.
    pub fn brake_phase(self, arc: &TransferArc) -> BrakePhase {
        arc.sample_range(self.ship_pos, self.velocity, |_, dist_m, rate_mps| {
            let v_close = (-rate_mps).max(0.0);
            let vel_unit = self.velocity.normalize_or_zero();
            let nose_unit = self.nose_axis.normalize_or_zero();
            let nose_dot_retro = if vel_unit.length_squared() > 0.25 {
                nose_unit.dot(-vel_unit)
            } else {
                0.0
            };
            BrakePhase::assess(dist_m, v_close, self.max_accel, nose_dot_retro)
        })
    }

    /// Resolves Newtonian drift-cancelling `BurnVector` lead guidance along `arc`.
    pub fn burn_guidance(self, arc: &TransferArc) -> BurnVector {
        let fb = arc.sample_flip_burn_with_accel(
            self.ship_pos,
            self.velocity,
            self.nose_axis,
            self.max_accel,
        );
        let brake = self.brake_phase(arc);
        let mut aim_pt = self.ship_pos;
        arc.feed_nodes(|nodes, _| {
            let mut closest_idx = 0usize;
            let mut best_sq = f32::MAX;
            for (idx, pt) in nodes.iter().enumerate() {
                let d_sq = (*pt - self.ship_pos).length_squared();
                if d_sq < best_sq {
                    best_sq = d_sq;
                    closest_idx = idx;
                }
            }
            aim_pt = nodes[(closest_idx + 5).min(ARC_NODES - 1)];
        });
        let raw_des = aim_pt - self.ship_pos;
        let u_des = if raw_des.length_squared() > 1e-4 {
            raw_des.normalize()
        } else if self.nose_axis.length_squared() > 1e-4 {
            self.nose_axis.normalize()
        } else {
            Vec3::Y
        };
        let v_par = self.velocity.dot(u_des);
        let v_lat = self.velocity - u_des * v_par;
        let retro = brake.flip_active()
            || matches!(fb, FlipBurnReadout::FlipNow | FlipBurnReadout::BrakeBurn(_));
        if retro && self.velocity.length_squared() > 1.0 {
            let brake_vec = -u_des * v_par.abs().max(12.0) - v_lat * 1.85;
            let dir = brake_vec.normalize_or_zero();
            let fallback = (-self.velocity).normalize_or_zero();
            return BurnVector::RetroBrake(if dir.length_squared() > 0.5 { dir } else { fallback });
        }
        let lead_vec = u_des * v_par.abs().max(26.0) - v_lat * 1.85;
        let dir = lead_vec.normalize_or_zero();
        BurnVector::ForwardLead(if dir.length_squared() > 0.5 { dir } else { u_des })
    }
}
