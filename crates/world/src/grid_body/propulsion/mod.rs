mod stages;

use glam::DVec3;
use crate::block::GridCell;
use crate::brick_arena::{CellCoord, ModuleSpan, SteinerMass};
use super::motion::BodyMotion;
pub use self::stages::{
    AtmosphericNozzle, CoastingHull, GimbalTrimDrive, NozzleOutput, PropulsionDrive,
    ScalableBellArray, VacuumNozzle,
};

pub(super) const EARTH_SURFACE_G: f64 = 9.81;
const THRUST_PER_SQM_N: f64 = 120_000.0;
const SEA_LEVEL_ISP_S: f64 = 310.0;
const LENGTH_ISP_GAIN_S: f64 = 240.0;
const ATMOSPHERIC_OVEREXPANSION_SLOPE: f64 = 0.22;
const MIN_ATMOSPHERIC_EFFICIENCY: f64 = 0.35;
const EARTH_ESCAPE_TWR_FLOOR: f64 = 1.05;

/// Evaluated thrust magnitude (`N`) and specific impulse (`s`) of a single nozzle (`2` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NozzleBurn {
    thrust_n: f64,
    isp_s: f64,
}

impl NozzleBurn {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(thrust_n: f64, isp_s: f64) -> Self {
        Self { thrust_n, isp_s }
    }

    pub const fn thrust_n(self) -> f64 {
        self.thrust_n
    }

    pub const fn isp_s(self) -> f64 {
        self.isp_s
    }

    /// Scales both thrust and specific impulse by an atmospheric efficiency factor.
    pub fn attenuated(self, factor: f64) -> Self {
        let f = factor.clamp(0.0, 1.0);
        Self::new(self.thrust_n * f, self.isp_s * f)
    }

    /// Folds this nozzle's upward local thrust and lever torque into `wrench` at `throttle`.
    pub fn apply_to(self, wrench: PropulsionWrench, throttle: f64, lever_arm: DVec3) -> PropulsionWrench {
        let force = DVec3::new(0.0, self.thrust_n * throttle, 0.0);
        wrench.with_nozzle_burn(force, lever_arm, self.isp_s)
    }
}

/// Geometric and thermodynamic profile of one `B × T × H` scalable `PropulsionBell` (`3` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BellProfile {
    span: ModuleSpan,
    anchor: CellCoord,
    datum: f64,
}

impl BellProfile {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(span: ModuleSpan, anchor: CellCoord, datum: f64) -> Self {
        Self { span, anchor, datum }
    }

    /// Exit cross-section area (`m²`) determined by horizontal `(B, T)` cell dimensions.
    pub fn cross_section_m2(self) -> f64 {
        let (b, t, _) = self.span.dimensions();
        let step = f64::from(GridCell::SPAN);
        (f64::from(b) * step) * (f64::from(t) * step)
    }

    /// Nozzle expansion length (`m`) determined by vertical `H` cell dimension.
    pub fn length_m(self) -> f64 {
        let (_, _, h) = self.span.dimensions();
        f64::from(h) * f64::from(GridCell::SPAN)
    }

    /// Dimensionless nozzle slenderness `L / sqrt(A)` governing vacuum expansion efficiency.
    pub fn aspect_ratio(self) -> f64 {
        let area = self.cross_section_m2().max(1e-6);
        self.length_m() / area.sqrt()
    }

    /// Vacuum thrust (`N`) from cross-section `A` and vacuum `I_sp` (`s`) from slenderness `L / sqrt(A)`.
    pub fn vacuum_burn(self) -> NozzleBurn {
        let thrust = self.cross_section_m2() * THRUST_PER_SQM_N;
        let excess = (self.aspect_ratio() - 1.0).max(0.0);
        let isp = SEA_LEVEL_ISP_S + LENGTH_ISP_GAIN_S * excess.ln_1p();
        NozzleBurn::new(thrust, isp)
    }

    /// Sea-level/atmospheric over-expansion efficiency factor (`1.0` in vacuum or compact sea-level bells).
    pub fn atmospheric_efficiency(self, ambient_atm: f64) -> f64 {
        let atm = ambient_atm.clamp(0.0, 2.0);
        let over = (self.aspect_ratio() - 1.0).max(0.0);
        (1.0 - ATMOSPHERIC_OVEREXPANSION_SLOPE * over * atm).clamp(MIN_ATMOSPHERIC_EFFICIENCY, 1.0)
    }

    /// Exact local metric centroid `(x, y_up, z)` of the `B × T × H` nozzle volume.
    pub fn metric_center(self) -> DVec3 {
        let (b, t, h) = self.span.dimensions();
        let half_step = 0.5 * f64::from(GridCell::SPAN);
        let base = self.anchor.metric_center(self.datum);
        base + DVec3::new(
            f64::from(b.saturating_sub(1)) * half_step,
            f64::from(h.saturating_sub(1)) * half_step,
            f64::from(t.saturating_sub(1)) * half_step,
        )
    }

    /// Local lever arm `r = r_bell - c` relative to the `O(1)` Steiner center of mass.
    pub fn lever_arm(self, com: DVec3) -> DVec3 {
        self.metric_center() - com
    }
}

/// Immutable local-frame propulsion wrench uniting thrust force, `r × F` torque, and propellant mass flow (`3` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropulsionWrench {
    force_n: DVec3,
    torque_nm: DVec3,
    mass_flow_kg_s: f64,
}

impl PropulsionWrench {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(force_n: DVec3, torque_nm: DVec3, mass_flow_kg_s: f64) -> Self {
        Self { force_n, torque_nm, mass_flow_kg_s }
    }

    pub const fn zero() -> Self {
        Self::new(DVec3::ZERO, DVec3::ZERO, 0.0)
    }

    pub const fn force_n(self) -> DVec3 {
        self.force_n
    }

    pub const fn torque_nm(self) -> DVec3 {
        self.torque_nm
    }

    pub const fn mass_flow_kg_s(self) -> f64 {
        self.mass_flow_kg_s
    }

    /// Thrust-weighted effective specific impulse `I_sp = |F| / (m_dot * g_0)` (`s`).
    pub fn effective_isp_s(self) -> f64 {
        if self.mass_flow_kg_s <= 1e-9 {
            0.0
        } else {
            self.force_n.length() / (self.mass_flow_kg_s * EARTH_SURFACE_G)
        }
    }

    /// Folds one nozzle's local force vector, `O(1)` CoM lever arm, and `I_sp` into this wrench.
    pub fn with_nozzle_burn(self, force_n: DVec3, lever_arm: DVec3, isp_s: f64) -> Self {
        let thrust_mag = force_n.length();
        if thrust_mag <= 1e-9 || isp_s <= 1e-6 {
            return self;
        }
        let m_dot = thrust_mag / (isp_s * EARTH_SURFACE_G);
        Self::new(
            self.force_n + force_n,
            self.torque_nm + lever_arm.cross(force_n),
            self.mass_flow_kg_s + m_dot,
        )
    }

    /// Subtracts up to `authority_nm` of trim torque along the current torque vector.
    pub fn with_trimmed_torque(self, authority_nm: f64) -> Self {
        let mag = self.torque_nm.length();
        let trim = authority_nm.max(0.0);
        if mag <= trim || mag <= 1e-9 {
            Self::new(self.force_n, DVec3::ZERO, self.mass_flow_kg_s)
        } else {
            let residual = self.torque_nm * ((mag - trim) / mag);
            Self::new(self.force_n, residual, self.mass_flow_kg_s)
        }
    }

    /// Ship-local linear acceleration `a = F / M` (`m/s²`) from the `O(1)` Steiner mass.
    pub fn linear_accel(self, steiner: SteinerMass) -> DVec3 {
        let m = steiner.total_mass_kg();
        if m <= 1e-6 {
            DVec3::ZERO
        } else {
            self.force_n / m
        }
    }

    /// Ship-local angular acceleration `alpha = I_com^-1 * tau` (`rad/s²`) from the `O(1)` Steiner $3\times 3$ inertia tensor.
    pub fn angular_accel(self, steiner: SteinerMass) -> DVec3 {
        if steiner.total_mass_kg() <= 1e-6 || self.torque_nm.length_squared() <= 1e-12 {
            return DVec3::ZERO;
        }
        let tensor = steiner.inertia_matrix();
        if tensor.determinant().abs() > 1e-9 {
            tensor.inverse() * self.torque_nm
        } else {
            let ix = tensor.x_axis.x.max(1e-3);
            let iy = tensor.y_axis.y.max(1e-3);
            let iz = tensor.z_axis.z.max(1e-3);
            DVec3::new(self.torque_nm.x / ix, self.torque_nm.y / iy, self.torque_nm.z / iz)
        }
    }

    /// Local thrust-to-weight ratio `|F| / (M * g)` at `gravity_m_s2`.
    pub fn thrust_to_weight(self, steiner: SteinerMass, gravity_m_s2: f64) -> f64 {
        let weight = steiner.total_mass_kg() * gravity_m_s2.max(1e-6);
        if weight <= 1e-6 {
            0.0
        } else {
            self.force_n.length() / weight
        }
    }

    /// Predicate confirming sufficient thrust-to-weight ratio (`> 1.05`) to escape Earth surface gravity.
    pub fn earth_escape_capable(self, steiner: SteinerMass) -> bool {
        self.thrust_to_weight(steiner, EARTH_SURFACE_G) > EARTH_ESCAPE_TWR_FLOOR
    }

    /// Applies this wrench's linear acceleration and Steiner rotational torque into `BodyMotion` over `dt`.
    pub fn apply_to_motion(self, motion: BodyMotion, steiner: SteinerMass, dt: f32) -> BodyMotion {
        let rot = motion.pose().hull_rotation();
        let world_proper_accel = rot * self.linear_accel(steiner).as_vec3();
        let world_alpha = rot * self.angular_accel(steiner).as_vec3();
        let next_omega = motion.angular_vel() + world_alpha * dt.max(0.0);
        motion
            .with_velocity(motion.linear_vel(), next_omega)
            .with_proper_accel(world_proper_accel)
    }
}
