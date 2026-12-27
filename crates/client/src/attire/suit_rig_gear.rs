use glam::Vec3;
use world::{MeshTarget, Quad};
use super::headgear::LampBeam;
use super::limb::{AxialLimb, FacetedSolid, LimbFrame, TaperedPrism};
use super::palette::PigmentSwatch;
use super::pose::BodyPose;

const G_VEST_WIRE_BIT: u8 = 0x10;
const JETPACK_PLUME_WIRE_BIT: u8 = 0x20;
const PLUME_CORE_GLOW: f32 = 0.94;
const PLUME_HALO_GLOW: f32 = 0.68;

/// Immutable EVA rig overlay flags uniting helmet lamp, worn G-Compression Vest, and live jetpack plumes (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RigOverlays {
    lamp: LampBeam,
    g_vest: bool,
    jetpack_firing: bool,
}

impl RigOverlays {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(lamp: LampBeam, g_vest: bool, jetpack_firing: bool) -> Self {
        Self { lamp, g_vest, jetpack_firing }
    }

    /// Secondary constructor initializing illuminated helmet lamp with no extra torso/plume overlays.
    pub const fn from_lamp(lamp: LampBeam) -> Self {
        Self::new(lamp, false, false)
    }

    pub const fn lamp(self) -> LampBeam { self.lamp }
    pub const fn lamp_illuminated(self) -> bool { self.lamp.illuminated() }

    pub const fn with_toggled_lamp(self) -> Self {
        Self::new(self.lamp.toggled(), self.g_vest, self.jetpack_firing)
    }

    pub const fn with_g_vest(self, worn: bool) -> Self {
        Self::new(self.lamp, worn, self.jetpack_firing)
    }

    pub const fn with_jetpack_firing(self, firing: bool) -> Self {
        Self::new(self.lamp, self.g_vest, firing)
    }

    pub const fn lamp_wire_bit(self) -> u8 {
        self.lamp.wire_bit()
    }

    pub const fn rig_wire_bits(self) -> u8 {
        (if self.g_vest { G_VEST_WIRE_BIT } else { 0 })
            | (if self.jetpack_firing { JETPACK_PLUME_WIRE_BIT } else { 0 })
    }

    pub const fn from_wire_bytes(shell_byte: u8, gauntlet_byte: u8) -> Self {
        Self::new(
            LampBeam::from_wire_byte(shell_byte),
            (gauntlet_byte & G_VEST_WIRE_BIT) != 0,
            (gauntlet_byte & JETPACK_PLUME_WIRE_BIT) != 0,
        )
    }

    /// Emits concrete 3D EVA equipment overlays (`GCompressionVest` and active cold-gas thruster plumes).
    pub fn emit_active(self, pose: &BodyPose, pigment: PigmentSwatch, jetpack_worn: bool, target: &mut dyn MeshTarget) {
        if self.g_vest {
            CompressionVestSculpture::new(pigment).emit(pose, target);
        }
        if jetpack_worn && self.jetpack_firing {
            JetpackPlumeSculpture::new().emit(pose, target);
        }
    }
}

impl super::EvaAttire {
    pub fn from_multiplayer_bytes(bytes: [u8; 9]) -> Self {
        let (r_code, l_code) = world::PresenceAttire::unpack_hands_full(bytes[2], bytes[4], bytes[5]);
        Self::with_overlays(
            super::SuitEnsemble::new(
                super::SuitShell::from_code(bytes[0]),
                super::SuitGauntlet::from_code(bytes[1]),
                super::PlssHarness::from_code(bytes[2]),
                super::MagBootStyle::from_code(bytes[3]),
            ),
            super::CrewIdentity::new(
                super::HelmStyle::from_code(bytes[4] & 0x0F),
                super::PigmentSwatch::from_code(bytes[6]),
                super::ComplexionSwatch::from_code(bytes[7]),
                super::CrewPhysique::from_code(bytes[8]),
            ),
            super::HeldHands::new(super::HeldRelic::from_code(r_code), super::HeldRelic::from_code(l_code)),
            RigOverlays::from_wire_bytes(bytes[0], bytes[1]),
        )
    }
}

/// Sculpted High-G pneumatic compression vest rendered over the EVA pressure-suit torso (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct CompressionVestSculpture {
    pigment: PigmentSwatch,
}

impl CompressionVestSculpture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pigment: PigmentSwatch) -> Self {
        Self { pigment }
    }

    pub fn emit(&self, pose: &BodyPose, target: &mut dyn MeshTarget) {
        let frame = pose.torso_frame();
        let waist_y = pose.torso_span(0.24);
        let chest_y = pose.torso_span(0.56);
        let collar_y = pose.torso_span(0.80);
        let fem = pose.feminine();
        let chest_z = if fem { 0.118 } else { 0.088 };
        let armor = Vec3::new(0.26, 0.30, 0.36);
        let titanium = Vec3::new(0.68, 0.74, 0.82);
        let amber = Vec3::new(0.96, 0.66, 0.18);
        let cyan = Vec3::new(0.24, 0.90, 1.00);
        let trim = self.pigment.trim();

        // Bilateral pressurized chest & rib compression plates with shoulder anchor straps
        for side in [-1.0_f32, 1.0_f32] {
            let px = side * pose.scale(if fem { 0.096 } else { 0.106 });
            TaperedPrism::new(
                4,
                Vec3::new(px, waist_y + 0.04, chest_z),
                Vec3::new(px * 0.96, chest_y + 0.12, chest_z - 0.008),
                pose.scale(0.068),
                0.024,
                pose.scale(0.074),
                0.026,
                armor,
            )
            .emit(&frame, true, target);
            // Pneumatic waist compression bladder rib
            TaperedPrism::new(
                4,
                Vec3::new(px * 1.18, waist_y + 0.01, 0.020),
                Vec3::new(px * 1.16, waist_y + 0.11, 0.020),
                pose.scale(0.036),
                pose.torso_depth(0.092),
                pose.scale(0.034),
                pose.torso_depth(0.088),
                titanium,
            )
            .emit(&frame, true, target);
            // Shoulder high-G load-transfer strap
            AxialLimb::new(
                Vec3::new(px * 0.92, chest_y + 0.10, chest_z - 0.004),
                Vec3::new(px * 1.12, collar_y + 0.01, -0.028),
                0.020,
                0.022,
                amber,
            )
            .emit(&frame, true, target);
        }

        // Center sternum pneumatic manifold + glowing cyan pressure status indicator
        TaperedPrism::new(
            4,
            Vec3::new(0.0, waist_y + 0.08, chest_z + 0.018),
            Vec3::new(0.0, chest_y + 0.04, chest_z + 0.018),
            pose.scale(0.044),
            0.018,
            pose.scale(0.046),
            0.018,
            titanium,
        )
        .emit(&frame, true, target);
        TaperedPrism::new(
            4,
            Vec3::new(0.0, waist_y + 0.13, chest_z + 0.032),
            Vec3::new(0.0, waist_y + 0.17, chest_z + 0.032),
            pose.scale(0.030),
            0.006,
            pose.scale(0.030),
            0.006,
            cyan,
        )
        .emit(&frame, true, target);
        // Waist abdominal pressure belt buckle
        TaperedPrism::new(
            4,
            Vec3::new(0.0, waist_y - 0.01, chest_z + 0.004),
            Vec3::new(0.0, waist_y + 0.05, chest_z + 0.004),
            pose.scale(0.118),
            0.016,
            pose.scale(0.118),
            0.016,
            trim,
        )
        .emit(&frame, true, target);
    }
}

/// Luminous twin cold-gas exhaust cones projected below the `JetpackHarness` thruster bells (`0` fields).
#[derive(Clone, Copy, Debug)]
pub struct JetpackPlumeSculpture;

impl JetpackPlumeSculpture {
    /// Primary constructor doing nothing except returning the concrete plume emitter.
    pub const fn new() -> Self {
        Self
    }

    fn emit_cone(
        frame: &LimbFrame,
        center_x: f32,
        top_y: f32,
        bot_y: f32,
        center_z: f32,
        r_top: f32,
        r_bot: f32,
        color: Vec3,
        glow: f32,
        target: &mut dyn MeshTarget,
    ) {
        let sides = 6usize;
        for idx in 0..sides {
            let a0 = (idx as f32 / sides as f32) * core::f32::consts::TAU;
            let a1 = ((idx + 1) as f32 / sides as f32) * core::f32::consts::TAU;
            let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
            let p0 = frame.point(center_x + c0 * r_top, top_y, center_z + s0 * r_top);
            let p1 = frame.point(center_x + c1 * r_top, top_y, center_z + s1 * r_top);
            let p2 = frame.point(center_x + c1 * r_bot, bot_y, center_z + s1 * r_bot);
            let p3 = frame.point(center_x + c0 * r_bot, bot_y, center_z + s0 * r_bot);
            let normal = (p1 - p0).cross(p3 - p0).normalize_or_zero();
            target.push_quad(Quad::glowing(p0, p1, p2, p3, normal, color, glow));
        }
    }

    pub fn emit(&self, pose: &BodyPose, target: &mut dyn MeshTarget) {
        let frame = pose.torso_frame();
        let waist_y = pose.torso_span(0.26);
        let core_col = Vec3::new(0.86, 0.97, 1.00);
        let halo_col = Vec3::new(0.28, 0.86, 1.00);
        for side in [-1.0_f32, 1.0_f32] {
            let tx = side * pose.scale(0.168);
            Self::emit_cone(&frame, tx, waist_y - 0.055, waist_y - 0.30, -0.206, 0.022, 0.006, core_col, PLUME_CORE_GLOW, target);
            Self::emit_cone(&frame, tx, waist_y - 0.055, waist_y - 0.44, -0.206, 0.036, 0.068, halo_col, PLUME_HALO_GLOW, target);
        }
    }
}
