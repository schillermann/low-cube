use crate::brick_arena::{BrickCell, BrickStructure, ScalableKind, SpaceModule};
use super::{BellProfile, NozzleBurn, PropulsionWrench};

/// Focused 1-method contract evaluating the `NozzleBurn` of a single `B × T × H` `BellProfile`.
pub trait NozzleOutput {
    fn output(&self, bell: BellProfile) -> NozzleBurn;
}

/// Origin `NozzleOutput` computing vacuum thrust from cross-section `B × T` and vacuum `I_sp` from length `H`.
#[derive(Clone, Copy, Debug)]
pub struct VacuumNozzle;

impl VacuumNozzle {
    /// Primary constructor initializing the vacuum nozzle model.
    pub const fn new() -> Self {
        Self
    }
}

impl NozzleOutput for VacuumNozzle {
    fn output(&self, bell: BellProfile) -> NozzleBurn {
        bell.vacuum_burn()
    }
}

/// `NozzleOutput` decorator attenuating over-expanded deep-space bells under ambient planetary pressure (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct AtmosphericNozzle<N> {
    inner: N,
    ambient_atm: f64,
}

impl<N> AtmosphericNozzle<N> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: N, ambient_atm: f64) -> Self {
        Self { inner, ambient_atm }
    }
}

impl<N: NozzleOutput> NozzleOutput for AtmosphericNozzle<N> {
    fn output(&self, bell: BellProfile) -> NozzleBurn {
        self.inner.output(bell).attenuated(bell.atmospheric_efficiency(self.ambient_atm))
    }
}

/// Focused 1-method contract evaluating the net local `PropulsionWrench` of a `GridBody`.
pub trait PropulsionDrive {
    fn wrench(&self, throttle: f64) -> PropulsionWrench;
}

/// Null-Object `PropulsionDrive` representing an unpowered coasting hull (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct CoastingHull;

impl CoastingHull {
    /// Primary constructor initializing the zero-thrust propulsion baseline.
    pub const fn new() -> Self {
        Self
    }
}

impl PropulsionDrive for CoastingHull {
    fn wrench(&self, _throttle: f64) -> PropulsionWrench {
        PropulsionWrench::zero()
    }
}

/// `PropulsionDrive` decorator firing all `B × T × H` `PropulsionBell` anchors about the `O(1)` Steiner CoM (`3` private fields).
pub struct ScalableBellArray<'a, D, N> {
    inner: D,
    grid: &'a BrickStructure,
    nozzle: N,
}

impl<'a, D, N> ScalableBellArray<'a, D, N> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: D, grid: &'a BrickStructure, nozzle: N) -> Self {
        Self { inner, grid, nozzle }
    }
}

impl<D: PropulsionDrive, N: NozzleOutput> PropulsionDrive for ScalableBellArray<'_, D, N> {
    fn wrench(&self, throttle: f64) -> PropulsionWrench {
        let clamped = throttle.clamp(0.0, 1.0);
        let mut wrench = self.inner.wrench(clamped);
        if clamped <= 1e-6 {
            return wrench;
        }
        let com = self.grid.center_of_mass();
        let datum = f64::from(self.grid.datum());
        self.grid.bricks().inner().visit_occupied_cells(|coord, cell| {
            let BrickCell::ModuleAnchor(spec) = cell else {
                return;
            };
            if spec.module() != SpaceModule::Scalable(ScalableKind::PropulsionBell) {
                return;
            }
            let profile = BellProfile::new(spec.span(), coord, datum);
            wrench = self.nozzle.output(profile).apply_to(wrench, clamped, profile.lever_arm(com));
        });
        wrench
    }
}

/// `PropulsionDrive` decorator applying nozzle gimbal or reaction-wheel trim authority against small CoM offsets (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct GimbalTrimDrive<D> {
    inner: D,
    authority_nm: f64,
}

impl<D> GimbalTrimDrive<D> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: D, authority_nm: f64) -> Self {
        Self { inner, authority_nm }
    }
}

impl<D: PropulsionDrive> PropulsionDrive for GimbalTrimDrive<D> {
    fn wrench(&self, throttle: f64) -> PropulsionWrench {
        self.inner.wrench(throttle).with_trimmed_torque(self.authority_nm)
    }
}
