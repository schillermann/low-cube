use glam::Vec3;
use crate::MeshTarget;
use super::rig_frame::{
    AMBER_GLOW, CYAN_GLOW, EMERALD_GLOW, PLINTH_STEEL, RigFrame, RigPart, TRUSS_ALLOY,
    TRUSS_BRIGHT, TRUSS_DARK,
};

const FLOOD_COOL_LENS: Vec3 = Vec3::new(0.90, 0.96, 1.00);
const FLOOD_WARM_LENS: Vec3 = Vec3::new(1.00, 0.84, 0.58);

fn knee_collar_elev(ground_top: f32, hoist_elev: f32) -> f32 {
    (hoist_elev - 0.65).max(ground_top + 0.30)
}

/// Rotatable 360° slewing-ring bearing joint (`Drehgelenk`) coupling the horizontal boom to the fixed mast (`1` field).
pub(super) struct SlewJoint {
    hoist_elev: f32,
}

impl SlewJoint {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(hoist_elev: f32) -> Self {
        Self { hoist_elev }
    }
}

impl RigPart for SlewJoint {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let hz = self.hoist_elev;
        rig.emit_prism((-0.335, 0.335), (-0.335, 0.335), (hz + 0.115, hz + 0.385), PLINTH_STEEL, TRUSS_DARK, target);
        rig.emit_prism((-0.352, 0.352), (-0.352, 0.352), (hz + 0.085, hz + 0.122), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism((-0.352, 0.352), (-0.352, 0.352), (hz + 0.378, hz + 0.415), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism((0.260, 0.395), (-0.228, 0.228), (hz + 0.095, hz + 0.405), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_glow_cube((0.295, 0.365), (0.224, 0.238), (hz + 0.225, hz + 0.275), EMERALD_GLOW, 0.85, target);
        rig.emit_glow_cube((0.295, 0.365), (-0.238, -0.224), (hz + 0.225, hz + 0.275), EMERALD_GLOW, 0.85, target);
    }
}

/// Wide open-frame horizontal lattice cantilever boom extending from slew joint to docking flange (`2` fields).
pub(super) struct LatticeBoom {
    hoist_elev: f32,
    arm_len: f32,
}

impl LatticeBoom {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(hoist_elev: f32, arm_len: f32) -> Self {
        Self { hoist_elev, arm_len }
    }

    fn emit_batten(&self, rig: &RigFrame<'_>, f: f32, lat_w: f32, z_lo: f32, z_hi: f32, target: &mut dyn MeshTarget) {
        let bar = 0.020_f32;
        for sl in [-lat_w, lat_w] {
            rig.emit_prism((f - bar, f + bar), (sl - bar, sl + bar), (z_lo, z_hi), TRUSS_ALLOY, TRUSS_DARK, target);
        }
        for sz in [z_lo, z_hi] {
            rig.emit_prism((f - bar, f + bar), (-lat_w, lat_w), (sz - bar, sz + bar), TRUSS_ALLOY, TRUSS_DARK, target);
        }
    }
}

impl RigPart for LatticeBoom {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let start_f = 0.365_f32;
        let end_f = (self.arm_len - 0.115).max(start_f + 0.04);
        let (z_lo, z_hi) = (self.hoist_elev + 0.115, self.hoist_elev + 0.385);
        let (lat_w, chord_r) = (0.185_f32, 0.028_f32);
        for sl in [-lat_w, lat_w] {
            for sz in [z_lo, z_hi] {
                rig.emit_prism((start_f, end_f), (sl - chord_r, sl + chord_r), (sz - chord_r, sz + chord_r), TRUSS_ALLOY, TRUSS_DARK, target);
            }
        }
        let span = end_f - start_f;
        let bays = ((span / 0.36).round() as i32).max(1);
        let step = span / (bays as f32);
        let tones = (TRUSS_ALLOY, TRUSS_DARK);
        for idx in 0..bays {
            let f0 = start_f + (idx as f32) * step;
            let f1 = f0 + step;
            let up_diag = idx % 2 == 0;
            let (za, zb) = if up_diag { (z_lo, z_hi) } else { (z_hi, z_lo) };
            let (la, lb) = if up_diag { (-lat_w, lat_w) } else { (lat_w, -lat_w) };
            rig.emit_strut((f0, lat_w, za), (f1, lat_w, zb), 0.020, tones, target);
            rig.emit_strut((f0, -lat_w, za), (f1, -lat_w, zb), 0.020, tones, target);
            rig.emit_strut((f0, la, z_hi), (f1, lb, z_hi), 0.020, tones, target);
            if idx + 1 < bays {
                self.emit_batten(rig, f1, lat_w, z_lo, z_hi, target);
            }
        }
    }
}

/// Wide twin-bar diagonal steel knee brace anchoring the lattice boom to the lower mast collar (`3` fields).
pub(super) struct TwinKneeBrace {
    ground_top: f32,
    hoist_elev: f32,
    arm_len: f32,
}

impl TwinKneeBrace {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(ground_top: f32, hoist_elev: f32, arm_len: f32) -> Self {
        Self { ground_top, hoist_elev, arm_len }
    }
}

impl RigPart for TwinKneeBrace {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let brace_z = knee_collar_elev(self.ground_top, self.hoist_elev);
        let join_f = (self.arm_len * 0.56).clamp(0.36, 1.15).min((self.arm_len - 0.14).max(0.34));
        let boom_z = self.hoist_elev + 0.095;
        rig.emit_prism((-0.315, 0.315), (-0.315, 0.315), (brace_z - 0.068, brace_z + 0.072), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_prism((-0.332, 0.332), (-0.332, 0.332), (brace_z - 0.022, brace_z + 0.026), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism((join_f - 0.075, join_f + 0.075), (-0.215, 0.215), (boom_z - 0.060, boom_z + 0.036), TRUSS_ALLOY, TRUSS_DARK, target);
        for sl in [-0.155_f32, 0.155] {
            rig.emit_strut((0.285, sl, brace_z + 0.008), (join_f, sl, boom_z - 0.018), 0.026, (TRUSS_ALLOY, TRUSS_DARK), target);
        }
        rig.emit_prism((0.255, 0.325), (-0.245, 0.245), (brace_z - 0.024, brace_z + 0.036), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism((join_f - 0.032, join_f + 0.032), (-0.240, 0.240), (boom_z - 0.044, boom_z + 0.012), TRUSS_BRIGHT, TRUSS_ALLOY, target);
    }
}

/// Claw-free wide flush aerospace docking flange mating directly against a spacecraft hull (`2` fields).
pub(super) struct DockingFlange {
    hoist_elev: f32,
    arm_len: f32,
}

impl DockingFlange {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(hoist_elev: f32, arm_len: f32) -> Self {
        Self { hoist_elev, arm_len }
    }
}

impl RigPart for DockingFlange {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let hz = self.hoist_elev;
        let tip = self.arm_len;
        rig.emit_prism((tip - 0.120, tip - 0.038), (-0.215, 0.215), (hz + 0.075, hz + 0.425), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_prism((tip - 0.038, tip), (-0.240, 0.240), (hz + 0.050, hz + 0.450), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        let seal = (tip - 0.026, tip - 0.002);
        rig.emit_glow_cube(seal, (-0.228, 0.228), (hz + 0.440, hz + 0.460), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube(seal, (-0.228, 0.228), (hz + 0.040, hz + 0.060), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube(seal, (0.232, 0.248), (hz + 0.060, hz + 0.440), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube(seal, (-0.248, -0.232), (hz + 0.060, hz + 0.440), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube((tip - 0.105, tip - 0.042), (-0.052, 0.052), (hz + 0.425, hz + 0.495), AMBER_GLOW, 0.92, target);
    }
}

/// Rotating upper gantry floodlight bar and lower engine-bay uplight illuminating the docked rocket (`3` fields).
pub(super) struct BoomFloodlights {
    ground_top: f32,
    hoist_elev: f32,
    arm_len: f32,
}

impl BoomFloodlights {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(ground_top: f32, hoist_elev: f32, arm_len: f32) -> Self {
        Self { ground_top, hoist_elev, arm_len }
    }

    /// Computes the two directional spotlight beams aimed across the rocket flank and lower engine bay.
    pub(super) fn beams(&self, rig: &RigFrame<'_>) -> [crate::CraneBeam; 2] {
        let upper_origin = rig.point(0.46, 0.0, self.hoist_elev + 0.51);
        let upper_target = rig.point(self.arm_len + 0.45, 0.0, self.hoist_elev + 0.12);
        let upper_dir = (upper_target - upper_origin)
            .try_normalize()
            .expect("upper crane floodlight direction must be non-zero");

        let lower_z = knee_collar_elev(self.ground_top, self.hoist_elev);
        let lower_origin = rig.point(0.45, 0.0, lower_z);
        let lower_target = rig.point(self.arm_len + 0.35, 0.0, self.hoist_elev + 0.28);
        let lower_dir = (lower_target - lower_origin)
            .try_normalize()
            .expect("lower crane floodlight direction must be non-zero");

        [
            crate::CraneBeam::new(upper_origin, upper_dir, FLOOD_COOL_LENS, crate::BeamOptics::new(0.58, 15.0, 1.45)),
            crate::CraneBeam::new(lower_origin, lower_dir, FLOOD_WARM_LENS, crate::BeamOptics::new(0.66, 13.5, 1.20)),
        ]
    }
}

impl RigPart for BoomFloodlights {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let hz = self.hoist_elev;
        // Upper crossbar & twin angled cool-white floodlight housings mounted atop the slew joint.
        rig.emit_prism((0.26, 0.36), (-0.43, 0.43), (hz + 0.415, hz + 0.455), TRUSS_ALLOY, TRUSS_DARK, target);
        for side in [-0.38_f32, 0.38] {
            rig.emit_prism((0.27, 0.40), (side - 0.065, side + 0.065), (hz + 0.455, hz + 0.565), PLINTH_STEEL, TRUSS_DARK, target);
            rig.emit_glow_cube((0.395, 0.415), (side - 0.048, side + 0.048), (hz + 0.472, hz + 0.548), FLOOD_COOL_LENS, 0.96, target);
        }
        // Lower warm-amber engine-bay uplight anchored on the knee-brace collar.
        let lz = knee_collar_elev(self.ground_top, self.hoist_elev);
        rig.emit_prism((0.29, 0.39), (-0.135, 0.135), (lz - 0.052, lz + 0.042), PLINTH_STEEL, TRUSS_DARK, target);
        rig.emit_glow_cube((0.385, 0.405), (-0.105, 0.105), (lz - 0.036, lz + 0.026), FLOOD_WARM_LENS, 0.94, target);
    }
}
