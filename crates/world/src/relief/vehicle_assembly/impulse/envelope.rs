use glam::Vec3;
use crate::frame::SurfaceFrame;
use super::super::part::VehiclePart;
use super::{
    CargoBallastPass, CockpitAxes, ConsoleGyroPass, FusionTorchPass, HullBallastPass,
    HullDriveContext, ImpulsePass, MainBellPass, PilotOrder, RigidImpulse, ScalableBellPass,
    VernierAttitudePass,
};

/// Sequential spacecraft propulsion pass pipeline evaluating ballast, gyro, bells, fusion torch, and RCS (`2` fields).
pub struct CraftPropulsion<'a> {
    context: HullDriveContext<'a>,
    cargo_mass: f32,
}

impl<'a> CraftPropulsion<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(context: HullDriveContext<'a>, cargo_mass: f32) -> Self {
        Self { context, cargo_mass }
    }

    /// Secondary constructor assembling the propulsion pass context for a spacecraft hull.
    pub const fn for_hull(
        hull: (&'a [VehiclePart], &'a SurfaceFrame),
        trim: (f32, Vec3),
        command: (PilotOrder, CockpitAxes),
        cargo_mass: f32,
    ) -> Self {
        Self::new(HullDriveContext::new(hull, trim, command), cargo_mass)
    }

    /// Evaluates all 7 explicit propulsion passes sequentially against the single shared `HullDriveContext`.
    pub fn resolve(&self) -> RigidImpulse {
        let hull_ballast = HullBallastPass::new();
        let cargo_ballast = CargoBallastPass::new(self.cargo_mass);
        let gyro = ConsoleGyroPass::new();
        let main_bell = MainBellPass::new();
        let scaled_bell = ScalableBellPass::new();
        let fusion = FusionTorchPass::new();
        let vernier = VernierAttitudePass::new();
        let passes: [&dyn ImpulsePass; 7] = [
            &hull_ballast,
            &cargo_ballast,
            &gyro,
            &main_bell,
            &scaled_bell,
            &fusion,
            &vernier,
        ];
        passes.into_iter().fold(RigidImpulse::zero(), |acc, pass| pass.fold(&self.context, acc))
    }
}
