use glam::Vec3;
use world::MeshTarget;
use super::super::super::limb::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};
use super::super::plinth::SquarePlinth;
use super::super::temper::ToolCondition;
use super::ToolSculpt;

/// Standalone *The Expanse* electrostatic hull-coating spray gun (`CoatGun`) sculpted in 3D (`1` field).
#[derive(Clone, Copy)]
pub(super) struct CoatGunChassis {
    condition: ToolCondition,
}

impl CoatGunChassis {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(condition: ToolCondition) -> Self {
        Self { condition }
    }

    /// Forward Z reach from palm grip `gz` to the electrostatic fan-spray emitter tip.
    pub(super) const TIP_Z_OFFSET: f32 = 0.224;
    pub(super) const TIP_Y_OFFSET: f32 = 0.064;
}

impl ToolSculpt for CoatGunChassis {
    fn sculpt(&self, gx: f32, gz: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let charcoal = Vec3::new(0.14, 0.16, 0.20);
        let slate = self.condition.weather_metal(Vec3::new(0.24, 0.29, 0.36));
        let alloy = self.condition.weather_metal(Vec3::new(0.68, 0.74, 0.82));
        let brass = self.condition.weather_metal(Vec3::new(0.84, 0.66, 0.24));
        let nozzle_tint = Vec3::new(0.86, 0.92, 0.98);

        // Angled EVA pistol grip + rear pressure manifold cap
        AxialLimb::new(
            Vec3::new(gx, -0.056, gz - 0.020),
            Vec3::new(gx, 0.042, gz + 0.010),
            0.018,
            0.020,
            charcoal,
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (Vec3::new(gx - 0.019, -0.066, gz - 0.036), Vec3::new(gx + 0.019, -0.048, gz + 0.002)),
            (slate, alloy),
        )
        .emit(frame, true, target);
        // Trigger guard + manual spray trigger
        SquarePlinth::new(
            (Vec3::new(gx - 0.005, 0.006, gz + 0.010), Vec3::new(gx + 0.005, 0.038, gz + 0.046)),
            (brass, brass),
        )
        .emit(frame, true, target);

        // Compact pressure-mixing body + brass regulator valve
        SquarePlinth::new(
            (Vec3::new(gx - 0.024, 0.036, gz - 0.052), Vec3::new(gx + 0.024, 0.092, gz + 0.096)),
            (slate, alloy),
        )
        .emit(frame, true, target);
        AxialLimb::new(
            Vec3::new(gx, 0.064, gz - 0.066),
            Vec3::new(gx, 0.064, gz - 0.048),
            0.020,
            0.022,
            brass,
        )
        .emit(frame, true, target);

        // Top-mounted gravity-feed / pressurized pigment hopper canister
        TaperedPrism::hexagonal(
            Vec3::new(gx, 0.092, gz + 0.018),
            Vec3::new(gx, 0.148, gz + 0.018),
            0.022,
            0.022,
            charcoal,
        )
        .emit(frame, true, target);
        TaperedPrism::hexagonal(
            Vec3::new(gx, 0.148, gz + 0.018),
            Vec3::new(gx, 0.160, gz + 0.018),
            0.020,
            0.014,
            alloy,
        )
        .emit(frame, true, target);

        // Twin flanking micro-mixer vials along the spray barrel
        for flank in [-1.0_f32, 1.0_f32] {
            AxialLimb::new(
                Vec3::new(gx + flank * 0.026, 0.054, gz + 0.024),
                Vec3::new(gx + flank * 0.026, 0.054, gz + 0.092),
                0.009,
                0.009,
                charcoal,
            )
            .emit(frame, true, target);
        }

        // Tapered spray lance + electrostatic fan-spray nozzle tip
        AxialLimb::new(
            Vec3::new(gx, Self::TIP_Y_OFFSET, gz + 0.096),
            Vec3::new(gx, Self::TIP_Y_OFFSET, gz + 0.186),
            0.017,
            0.012,
            alloy,
        )
        .emit(frame, true, target);
        AxialLimb::new(
            Vec3::new(gx, Self::TIP_Y_OFFSET, gz + 0.184),
            Vec3::new(gx, Self::TIP_Y_OFFSET, gz + 0.200),
            0.014,
            0.012,
            nozzle_tint,
        )
        .emit(frame, true, target);
        SquarePlinth::new(
            (
                Vec3::new(gx - 0.024, Self::TIP_Y_OFFSET - 0.006, gz + 0.198),
                Vec3::new(gx + 0.024, Self::TIP_Y_OFFSET + 0.006, gz + Self::TIP_Z_OFFSET),
            ),
            (alloy, slate),
        )
        .emit(frame, true, target);
    }
}
