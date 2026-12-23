use glam::Vec3;
use crate::frame::SurfaceFrame;
use super::super::part::VehiclePart;
use super::{CockpitAxes, PilotOrder, RigidImpulse};

/// Shared spacecraft hull, trim, and pilot command context passed through explicit propulsion passes (`3` fields).
#[derive(Clone, Copy)]
pub struct HullDriveContext<'a> {
    hull: (&'a [VehiclePart], &'a SurfaceFrame),
    trim: (f32, Vec3),
    command: (PilotOrder, CockpitAxes),
}

impl<'a> HullDriveContext<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        hull: (&'a [VehiclePart], &'a SurfaceFrame),
        trim: (f32, Vec3),
        command: (PilotOrder, CockpitAxes),
    ) -> Self {
        Self { hull, trim, command }
    }

    pub(super) const fn parts(&self) -> &'a [VehiclePart] { self.hull.0 }
    pub(super) const fn frame(&self) -> &'a SurfaceFrame { self.hull.1 }
    pub(super) const fn trim(&self) -> (f32, Vec3) { self.trim }
    pub(super) const fn command(&self) -> (PilotOrder, CockpitAxes) { self.command }
}

/// Focused 1-method contract for explicit sequential spacecraft propulsion passes.
pub trait ImpulsePass {
    fn fold(&self, context: &HullDriveContext<'_>, impulse: RigidImpulse) -> RigidImpulse;
}

/// Explicit pass computing linear dry mass and rotational moment of inertia around `center_of_mass` (`0` fields).
pub struct HullBallastPass;

impl HullBallastPass {
    pub const fn new() -> Self { Self }
}

impl ImpulsePass for HullBallastPass {
    fn fold(&self, context: &HullDriveContext<'_>, _impulse: RigidImpulse) -> RigidImpulse {
        let (lift, com) = context.trim();
        let frame = context.frame();
        let (mass, inertia) = context.parts().iter().fold((0.0f32, Vec3::ZERO), |(m_acc, i_acc), part| {
            let m = part.part_mass();
            let rel = part.world_mass_center(lift, frame) - com;
            let rx = rel.dot(frame.tangent());
            let ry = rel.dot(frame.normal());
            let rz = rel.dot(frame.bitangent());
            let diag = Vec3::new(ry * ry + rz * rz + 0.08, rx * rx + rz * rz + 0.08, rx * rx + ry * ry + 0.08);
            (m_acc + m, i_acc + diag * m)
        });
        RigidImpulse::with_ballast(mass, inertia, *frame)
    }
}

/// Explicit pass folding carried cargo/satchel payload mass into `a = F / m` and rotational inertia (`1` field).
pub struct CargoBallastPass {
    cargo_mass: f32,
}

impl CargoBallastPass {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(cargo_mass: f32) -> Self {
        Self { cargo_mass }
    }
}

impl ImpulsePass for CargoBallastPass {
    fn fold(&self, _context: &HullDriveContext<'_>, impulse: RigidImpulse) -> RigidImpulse {
        impulse.with_cargo_ballast(self.cargo_mass)
    }
}

/// Explicit pass folding reaction-wheel gyro authority when `FlightConsole` guidance is engaged (`0` fields).
pub struct ConsoleGyroPass;

impl ConsoleGyroPass {
    pub const fn new() -> Self { Self }
}

impl ImpulsePass for ConsoleGyroPass {
    fn fold(&self, context: &HullDriveContext<'_>, impulse: RigidImpulse) -> RigidImpulse {
        let (order, axes) = context.command();
        if !order.guidance_engaged() {
            return impulse;
        }
        let parts = context.parts();
        let steer = if parts.iter().any(VehiclePart::attitude_pod) {
            order.world_torque(axes)
        } else {
            Vec3::ZERO
        };
        parts.iter().fold(impulse, |imp, part| {
            if part.flight_console() { imp.with_gyro(steer) } else { imp }
        })
    }
}

/// Explicit pass firing downward De Laval `RocketNozzle` bells with `r × F` lever-arm torque (`0` fields).
pub struct MainBellPass;

impl MainBellPass {
    pub const fn new() -> Self { Self }
}

impl ImpulsePass for MainBellPass {
    fn fold(&self, context: &HullDriveContext<'_>, impulse: RigidImpulse) -> RigidImpulse {
        let (lift, com) = context.trim();
        let (order, axes) = context.command();
        let frame = context.frame();
        context.parts().iter().fold(impulse, |imp, part| {
            part.bell_burn(lift, frame, com, &order, axes, imp)
        })
    }
}

/// Explicit pass igniting Epstein-class `FusionTorch` magnetic nozzles for sustained high-G spaceflight (`0` fields).
pub struct FusionTorchPass;

impl FusionTorchPass {
    pub const fn new() -> Self { Self }
}

impl ImpulsePass for FusionTorchPass {
    fn fold(&self, context: &HullDriveContext<'_>, impulse: RigidImpulse) -> RigidImpulse {
        let (lift, com) = context.trim();
        let (order, axes) = context.command();
        let frame = context.frame();
        context.parts().iter().fold(impulse, |imp, part| {
            part.fusion_burn(lift, frame, com, &order, axes, imp)
        })
    }
}

/// Explicit pass firing 5-horn `RcsManifold` pods with physical `r × F` lever moments (`0` fields).
pub struct VernierAttitudePass;

impl VernierAttitudePass {
    pub const fn new() -> Self { Self }
}

impl ImpulsePass for VernierAttitudePass {
    fn fold(&self, context: &HullDriveContext<'_>, impulse: RigidImpulse) -> RigidImpulse {
        let (lift, com) = context.trim();
        let (order, axes) = context.command();
        let frame = context.frame();
        let lift_dir = frame.normal().normalize_or_zero();
        let main_lifting = impulse.lifting_along(lift_dir);
        let raw_lin = order.world_linear(axes);
        let rcs_lin = if main_lifting {
            raw_lin - lift_dir * raw_lin.dot(lift_dir).max(0.0)
        } else {
            raw_lin
        };
        let rcs_torque = order.world_torque(axes);
        context.parts().iter().fold(impulse, |imp, part| {
            part.attitude_burn(lift, frame, com, rcs_lin, rcs_torque, imp)
        })
    }
}
