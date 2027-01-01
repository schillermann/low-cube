use glam::Vec3;
use world::{BlockMold, MeshTarget, Quad};
use super::super::compartment::{CompartmentBackplate, ShowcasedCompartment, SlotPlaque};
use super::super::limb::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};
use super::hand_terminal::HandTerminal;
use super::nozzle::DrillBit;
use super::plinth::{SlopedBeam, SquarePlinth, TitaniumIngot};
use super::temper::ToolCondition;
use super::tools::ToolSculpture;
use super::HeldRelic;

struct LitSlotTarget<'a> {
    light_dir: Vec3,
    zenith: Vec3,
    inner: &'a mut dyn MeshTarget,
}

impl<'a> MeshTarget for LitSlotTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        if quad.radiate(|g| g > 1.5) {
            return;
        }
        let lit = quad.transfer(|v0, v1, v2, v3, n, col| {
            let shade = 1.30 + 0.45 * n.dot(self.light_dir).max(0.0);
            Quad::new(v0, v1, v2, v3, self.zenith, col * shade + Vec3::splat(0.07))
        });
        self.inner.push_quad(lit);
    }
}

/// Decorator over `HeldRelic`, `BlockMold`, and `ToolCondition` emitting 3D palm-held and satchel-slot geometry.
#[derive(Clone, Copy)]
pub struct RelicFigure {
    relic: HeldRelic,
    mold: BlockMold,
    condition: ToolCondition,
}

impl RelicFigure {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(relic: HeldRelic, mold: BlockMold, condition: ToolCondition) -> Self {
        Self { relic, mold, condition }
    }

    fn emit_cantilever(cradle: &LimbFrame, target: &mut dyn MeshTarget) {
        let (plinth, truss_dark, truss_alloy, hazard, cyan, amber) = (
            Vec3::new(0.20, 0.23, 0.28),
            Vec3::new(0.26, 0.30, 0.36),
            Vec3::new(0.54, 0.60, 0.68),
            Vec3::new(0.94, 0.58, 0.12),
            Vec3::new(0.22, 0.90, 1.00),
            Vec3::new(0.98, 0.70, 0.16),
        );
        SquarePlinth::new((Vec3::new(-0.044, 0.0, -0.028), Vec3::new(0.014, 0.009, 0.028)), (plinth, truss_dark)).emit(cradle, true, target);
        SquarePlinth::new((Vec3::new(-0.044, 0.009, -0.028), Vec3::new(-0.032, 0.013, -0.016)), (hazard, hazard)).emit(cradle, false, target);
        SquarePlinth::new((Vec3::new(0.002, 0.009, 0.016), Vec3::new(0.014, 0.013, 0.028)), (hazard, hazard)).emit(cradle, false, target);
        // Open-frame vertical lattice mast posts & cyan top beacon.
        for dx in [-0.009_f32, 0.009] {
            for dz in [-0.009_f32, 0.009] {
                let (x, z) = (-0.022 + dx, dz);
                SquarePlinth::new((Vec3::new(x - 0.0025, 0.010, z - 0.0025), Vec3::new(x + 0.0025, 0.162, z + 0.0025)), (truss_alloy, truss_dark)).emit(cradle, true, target);
            }
        }
        SquarePlinth::new((Vec3::new(-0.027, 0.162, -0.005), Vec3::new(-0.017, 0.172, 0.005)), (cyan, cyan)).emit(cradle, false, target);
        // Yellow-orange sliding hoist carriage collar & rear motorized winch.
        SquarePlinth::new((Vec3::new(-0.036, 0.104, -0.014), Vec3::new(-0.008, 0.136, 0.014)), (hazard, truss_dark)).emit(cradle, true, target);
        SquarePlinth::new((Vec3::new(-0.048, 0.112, -0.010), Vec3::new(-0.035, 0.129, 0.010)), (hazard, truss_alloy)).emit(cradle, true, target);
        // Horizontal lattice boom rails, twin diagonal knee brace & flush docking flange (no claw).
        for dy in [-0.008_f32, 0.008] {
            SquarePlinth::new((Vec3::new(-0.010, 0.120 + dy - 0.0025, -0.008), Vec3::new(0.052, 0.120 + dy + 0.0025, 0.008)), (truss_alloy, truss_dark)).emit(cradle, true, target);
        }
        let brace_ends = (Vec3::new(-0.014, 0.068, 0.0), Vec3::new(0.024, 0.114, 0.0));
        SlopedBeam::new(brace_ends, (0.0045, 0.0045), (truss_alloy, truss_dark)).emit(cradle, false, target);
        SquarePlinth::new((Vec3::new(0.050, 0.108, -0.012), Vec3::new(0.058, 0.132, 0.012)), (truss_dark, truss_alloy)).emit(cradle, true, target);
        SquarePlinth::new((Vec3::new(0.058, 0.104, -0.015), Vec3::new(0.064, 0.136, 0.015)), (truss_alloy, cyan)).emit(cradle, true, target);
        SquarePlinth::new((Vec3::new(0.051, 0.132, -0.004), Vec3::new(0.057, 0.139, 0.004)), (amber, amber)).emit(cradle, false, target);
    }

    fn emit_camera(cradle: &LimbFrame, target: &mut dyn MeshTarget) {
        let (chassis, grip, alloy, glass, flash) = (
            Vec3::new(0.18, 0.21, 0.26),
            Vec3::new(0.28, 0.33, 0.40),
            Vec3::new(0.76, 0.82, 0.88),
            Vec3::new(0.32, 0.68, 0.88),
            Vec3::new(0.95, 0.92, 0.82),
        );
        TaperedPrism::new(4, Vec3::new(0.0, 0.004, 0.0), Vec3::new(0.0, 0.068, 0.0), 0.054, 0.036, 0.054, 0.036, chassis).emit(cradle, true, target);
        TaperedPrism::new(4, Vec3::new(0.0, 0.008, 0.0), Vec3::new(0.0, 0.064, 0.0), 0.058, 0.028, 0.058, 0.028, grip).emit(cradle, true, target);
        AxialLimb::new(Vec3::new(0.0, 0.038, 0.020), Vec3::new(0.0, 0.038, 0.068), 0.026, 0.022, alloy).emit(cradle, true, target);
        AxialLimb::new(Vec3::new(0.0, 0.038, 0.064), Vec3::new(0.0, 0.038, 0.074), 0.017, 0.017, glass).emit(cradle, true, target);
        TaperedPrism::new(6, Vec3::new(-0.024, 0.066, 0.0), Vec3::new(-0.024, 0.082, 0.0), 0.010, 0.010, 0.008, 0.008, alloy).emit(cradle, true, target);
        TaperedPrism::new(4, Vec3::new(0.016, 0.066, 0.004), Vec3::new(0.016, 0.086, 0.004), 0.014, 0.012, 0.018, 0.014, flash).emit(cradle, true, target);
    }

    pub fn emit_in_palm(self, side: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.emit_in_palm_with_spin(side, 0.0, frame, target);
    }

    pub fn emit_in_palm_with_spin(self, side: f32, spin: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (gx, gz) = (-side * 0.025, 0.054);
        if self.relic.free_palm() {
            return;
        }
        if self.relic.placeable_block() {
            if self.relic.block_medium().hand_placed() {
                frame.emit_upright_block(
                    Vec3::new(gx, 0.048, gz + 0.028),
                    self.mold.in_medium(self.relic.block_medium()),
                    0.155,
                    Vec3::new(0.44, 0.31, 0.19),
                    Vec3::new(0.28, 0.65, 0.25),
                    target,
                );
            } else if self.relic != HeldRelic::FieldCamera {
                HandTerminal::new(self.relic, self.mold, self.condition).emit_in_palm(side, frame, target);
            }
            return;
        }
        if !self.relic.placeable_block() && self.relic != HeldRelic::TitaniumBillet {
            ToolSculpture::with_spin(self.relic, self.condition, DrillBit::from_mold(self.mold), spin)
                .emit_in_palm(gx, gz, frame, target);
        }
    }

    fn emit_mag_boots(cradle: &LimbFrame, target: &mut dyn MeshTarget) {
        let (charcoal, titanium, orange, emerald) = (
            Vec3::new(0.14, 0.16, 0.20),
            Vec3::new(0.66, 0.72, 0.80),
            Vec3::new(0.92, 0.36, 0.12),
            Vec3::new(0.24, 0.96, 0.60),
        );
        for side in [-1.0_f32, 1.0] {
            let x = side * 0.028;
            SquarePlinth::new((Vec3::new(x - 0.017, 0.000, -0.022), Vec3::new(x + 0.017, 0.010, 0.028)), (emerald, charcoal)).emit(cradle, true, target);
            SquarePlinth::new((Vec3::new(x - 0.016, 0.010, -0.018), Vec3::new(x + 0.016, 0.032, 0.025)), (charcoal, titanium)).emit(cradle, true, target);
            TaperedPrism::new(6, Vec3::new(x, 0.030, -0.004), Vec3::new(x, 0.072, -0.004), 0.015, 0.015, 0.017, 0.017, titanium).emit(cradle, true, target);
            TaperedPrism::new(6, Vec3::new(x, 0.044, -0.004), Vec3::new(x, 0.058, -0.004), 0.018, 0.018, 0.018, 0.018, orange).emit(cradle, true, target);
        }
    }

    fn emit_eva_jetpack(cradle: &LimbFrame, target: &mut dyn MeshTarget) {
        let (white, charcoal, titanium, orange, cyan) = (
            Vec3::new(0.88, 0.91, 0.95),
            Vec3::new(0.14, 0.16, 0.20),
            Vec3::new(0.62, 0.68, 0.76),
            Vec3::new(0.92, 0.36, 0.12),
            Vec3::new(0.24, 0.90, 1.00),
        );
        SquarePlinth::new((Vec3::new(-0.024, 0.016, -0.018), Vec3::new(0.024, 0.080, 0.018)), (white, titanium)).emit(cradle, true, target);
        SquarePlinth::new((Vec3::new(-0.014, 0.044, 0.017), Vec3::new(0.014, 0.064, 0.023)), (cyan, cyan)).emit(cradle, true, target);
        for side in [-1.0_f32, 1.0] {
            let x = side * 0.033;
            TaperedPrism::new(6, Vec3::new(x, 0.018, 0.0), Vec3::new(x, 0.078, 0.0), 0.014, 0.014, 0.013, 0.013, white).emit(cradle, true, target);
            TaperedPrism::new(6, Vec3::new(x, 0.046, 0.0), Vec3::new(x, 0.058, 0.0), 0.0155, 0.0155, 0.0155, 0.0155, orange).emit(cradle, true, target);
            TaperedPrism::new(6, Vec3::new(x, 0.000, 0.0), Vec3::new(x, 0.018, 0.0), 0.013, 0.013, 0.008, 0.008, charcoal).emit(cradle, true, target);
        }
    }

    fn emit_g_vest(cradle: &LimbFrame, target: &mut dyn MeshTarget) {
        let (armor, titanium, amber, cyan) = (
            Vec3::new(0.24, 0.28, 0.34),
            Vec3::new(0.68, 0.74, 0.82),
            Vec3::new(0.96, 0.66, 0.18),
            Vec3::new(0.24, 0.90, 1.00),
        );
        SquarePlinth::new((Vec3::new(-0.036, 0.014, -0.022), Vec3::new(0.036, 0.072, 0.022)), (armor, titanium)).emit(cradle, true, target);
        SquarePlinth::new((Vec3::new(-0.012, 0.034, 0.021), Vec3::new(0.012, 0.054, 0.027)), (cyan, titanium)).emit(cradle, true, target);
        for side in [-1.0_f32, 1.0] {
            let x = side * 0.026;
            SquarePlinth::new((Vec3::new(x - 0.008, 0.072, -0.016), Vec3::new(x + 0.008, 0.088, 0.016)), (amber, armor)).emit(cradle, true, target);
        }
    }

    fn emit_miniature(self, showcase: &LimbFrame, tool_base: &LimbFrame, target: &mut dyn MeshTarget) {
        if self.relic == HeldRelic::CantileverCrane {
            Self::emit_cantilever(&showcase.shifted(0.0, -0.032, 0.0).scaled(0.44), target);
        } else if self.relic == HeldRelic::FieldCamera {
            Self::emit_camera(&showcase.shifted(0.0, -0.022, 0.0).scaled(0.58), target);
        } else if self.relic == HeldRelic::MagBoots {
            Self::emit_mag_boots(&showcase.shifted(0.0, -0.026, 0.0).scaled(0.82), target);
        } else if self.relic == HeldRelic::EvaJetpack {
            Self::emit_eva_jetpack(&showcase.shifted(0.0, -0.028, 0.0).scaled(0.82), target);
        } else if self.relic == HeldRelic::GCompressionVest {
            Self::emit_g_vest(&showcase.shifted(0.0, -0.028, 0.0).scaled(0.82), target);
        } else if self.relic.placeable_block() {
            showcase.emit_upright_block(
                Vec3::new(0.0, -0.025, 0.0),
                self.mold.in_medium(self.relic.block_medium()),
                0.082,
                Vec3::new(0.44, 0.31, 0.19),
                Vec3::new(0.28, 0.65, 0.25),
                target,
            );
        } else if self.relic == HeldRelic::TitaniumBillet {
            TitaniumIngot::vacuum_cast().emit(&showcase.shifted(0.0, -0.018, 0.0).scaled(0.68), true, target);
        } else {
            let (scale, yaw, mid_y, mid_z) = if matches!(
                self.relic,
                HeldRelic::CoreDrill | HeldRelic::WeldTorch | HeldRelic::CoatGun
            ) {
                (0.210, 1.15, 0.022, 0.125)
            } else {
                (0.215, 0.55, 0.056, 0.054)
            };
            let tool_frame = tool_base.yawed(yaw).scaled(scale).shifted(0.025, -mid_y, -mid_z);
            self.emit_in_palm(1.0, &tool_frame, target);
        }
    }

    pub fn emit_showcase(self, slot_frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if self.relic.free_palm() {
            return;
        }
        let light_dir = (slot_frame.point(0.4, 0.6, -0.7) - slot_frame.point(0.0, 0.0, 0.0)).normalize_or_zero();
        let zenith = (slot_frame.point(0.0, 1.0, -1.0) - slot_frame.point(0.0, 0.0, 0.0)).normalize_or_zero();
        let mut lit = LitSlotTarget { light_dir, zenith, inner: target };
        let showcase = slot_frame.shifted(0.0, 0.0, -0.048).pitched(-0.46).yawed(0.64);
        let tool_base = slot_frame.shifted(0.0, 0.0, -0.035).pitched(-0.22);
        self.emit_miniature(&showcase, &tool_base, &mut lit);
    }

    pub fn emit_in_slot(self, selected: bool, rim: Vec3, slot_frame: &LimbFrame, target: &mut dyn MeshTarget) {
        ShowcasedCompartment::new(CompartmentBackplate::new(selected, self.relic.gripped(), rim), self)
            .emit_slot(slot_frame, target);
    }
}
