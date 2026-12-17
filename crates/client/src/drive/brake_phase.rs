use glam::Vec3;

const BRAKE_MARGIN: f32 = 1.20;
const FLIP_LEAD_SECS: f32 = 15.0;
const MIN_CLOSE_SPEED: f32 = 2.0;
const ARRIVAL_STOP_DIST: f32 = 8.0;
const FALLBACK_ACCEL: f32 = 5.0;

/// Polymorphic braking-assistant state eliminating `Option` and aerospace jargon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BrakePhase {
    Silent,
    Coasting { time_secs: f32, brake_dist_m: f32 },
    FlipReady { time_secs: f32, brake_dist_m: f32 },
    Braking { brake_dist_m: f32, required_ratio: f32, aligned: bool },
    Overspeed { brake_dist_m: f32, required_ratio: f32 },
}

impl BrakePhase {
    /// Evaluates physical stopping distance `d_brake = 1.20 * v^2 / (2 * a_max)` and phase.
    pub fn assess(rem_dist_m: f32, v_close_mps: f32, max_accel: f32, nose_dot_retro: f32) -> Self {
        if rem_dist_m <= ARRIVAL_STOP_DIST || v_close_mps <= MIN_CLOSE_SPEED {
            return Self::Silent;
        }
        let accel = if max_accel > 0.1 { max_accel.max(1.0) } else { FALLBACK_ACCEL };
        let raw_stop = (v_close_mps * v_close_mps) / (2.0 * accel);
        let brake_dist_m = BRAKE_MARGIN * raw_stop;
        let required_ratio = raw_stop / rem_dist_m.max(1.0);
        if required_ratio > 1.0 {
            return Self::Overspeed { brake_dist_m, required_ratio };
        }
        if rem_dist_m <= brake_dist_m {
            return Self::Braking {
                brake_dist_m,
                required_ratio: (required_ratio * BRAKE_MARGIN).min(1.0),
                aligned: nose_dot_retro >= 0.70,
            };
        }
        let time_secs = ((rem_dist_m - brake_dist_m) / v_close_mps).max(0.0);
        if time_secs <= FLIP_LEAD_SECS {
            Self::FlipReady { time_secs, brake_dist_m }
        } else {
            Self::Coasting { time_secs, brake_dist_m }
        }
    }

    pub const fn flip_active(self) -> bool {
        matches!(self, Self::FlipReady { .. } | Self::Braking { .. } | Self::Overspeed { .. })
    }

    pub const fn brake_distance_m(self) -> f32 {
        match self {
            Self::Silent => 0.0,
            Self::Coasting { brake_dist_m, .. }
            | Self::FlipReady { brake_dist_m, .. }
            | Self::Braking { brake_dist_m, .. }
            | Self::Overspeed { brake_dist_m, .. } => brake_dist_m,
        }
    }

    pub const fn brake_demand(self) -> f32 {
        match self {
            Self::Braking { required_ratio, .. } | Self::Overspeed { required_ratio, .. } => required_ratio,
            Self::Silent | Self::Coasting { .. } | Self::FlipReady { .. } => 0.0,
        }
    }

    /// Presents `(caption, accent_color)` for the Nose-Cam braking banner without getters.
    pub fn present<R>(self, main_throttle: f32, f: impl FnOnce(String, Vec3) -> R) -> Option<R> {
        let (label, color) = match self {
            Self::Silent => return None,
            Self::Coasting { time_secs, .. } => (
                format!("BRAKE IN {}", Self::format_time(time_secs)),
                Vec3::new(0.62, 0.94, 1.00),
            ),
            Self::FlipReady { time_secs, .. } => (
                format!("TURN TO BRAKE - {}", Self::format_time(time_secs)),
                Vec3::new(1.00, 0.80, 0.22),
            ),
            Self::Braking { required_ratio, aligned, .. } => {
                if aligned && main_throttle >= (required_ratio - 0.06).max(0.15) {
                    ("BRAKING OK".to_string(), Vec3::new(0.32, 1.00, 0.64))
                } else {
                    ("BRAKE NOW".to_string(), Vec3::new(1.00, 0.44, 0.16))
                }
            }
            Self::Overspeed { .. } => (
                "TOO FAST - MAX BRAKE".to_string(),
                Vec3::new(1.00, 0.24, 0.20),
            ),
        };
        Some(f(label, color))
    }

    /// Accent color for the braking-distance line projected onto the `BoresightTape`.
    pub const fn line_color(self) -> Vec3 {
        match self {
            Self::Silent => Vec3::ZERO,
            Self::Coasting { .. } => Vec3::new(0.56, 0.92, 1.00),
            Self::FlipReady { .. } => Vec3::new(1.00, 0.80, 0.22),
            Self::Braking { .. } => Vec3::new(1.00, 0.46, 0.18),
            Self::Overspeed { .. } => Vec3::new(1.00, 0.24, 0.20),
        }
    }

    fn format_time(secs: f32) -> String {
        let total = secs.round().max(0.0) as u32;
        if total >= 120 {
            format!("{}M {:02}S", total / 60, total % 60)
        } else {
            format!("{}S", total)
        }
    }
}
