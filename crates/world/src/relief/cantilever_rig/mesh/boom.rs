use glam::Vec3;
use crate::MeshTarget;
use super::super::walkway::{
    ARM_CLEAR_HEIGHT, ARM_FLOOR_THICK, ARM_OUTER_HALF, ARM_ROOF_THICK, PLINTH_HEIGHT, TOWER_HALF,
};
use super::lattice::WallPlane;
use super::rig_frame::{
    AMBER_GLOW, CYAN_GLOW, HAZARD_AMBER, HAZARD_SHADE, PLINTH_STEEL, RigFrame, RigPart,
    TRUSS_ALLOY, TRUSS_BRIGHT, TRUSS_DARK,
};

const FLOOD_COOL_LENS: Vec3 = Vec3::new(0.90, 0.96, 1.00);
const FLOOD_WARM_LENS: Vec3 = Vec3::new(1.00, 0.84, 0.58);

/// Vertical anchor height of the under-boom knee-brace collar (`2` fields).
#[derive(Clone, Copy)]
struct KneeAnchor {
    ground_top: f32,
    hoist_elev: f32,
}

impl KneeAnchor {
    const fn new(ground_top: f32, hoist_elev: f32) -> Self {
        Self { ground_top, hoist_elev }
    }

    fn elev(self) -> f32 {
        (self.hoist_elev - 1.15).max(self.ground_top + PLINTH_HEIGHT + 0.45)
    }
}

/// Walkable hollow aerospace boarding corridor extending from the tower portal to the rocket door (`2` fields).
pub(super) struct WalkableBoom {
    hoist_elev: f32,
    arm_len: f32,
}

impl WalkableBoom {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(hoist_elev: f32, arm_len: f32) -> Self {
        Self { hoist_elev, arm_len }
    }

    fn emit_side_bay(&self, rig: &RigFrame<'_>, f0: f32, f1: f32, target: &mut dyn MeshTarget) {
        let z_lo = self.hoist_elev;
        let z_rail_lo = z_lo + 0.86;
        let z_rail_hi = z_lo + 0.92;
        let z_hi = z_lo + ARM_CLEAR_HEIGHT;
        for side in [-1.0_f32, 1.0] {
            let plane = WallPlane::boom(side);
            plane.emit_cross(rig, (f0, f1), (z_lo + 0.04, z_rail_lo), 0.024, target);
            plane.emit_cross(rig, (f0, f1), (z_rail_hi, z_hi - 0.04), 0.026, target);
            plane.emit_chord(rig, (f1 - 0.03, f1 + 0.03), (z_lo, z_hi), (TRUSS_ALLOY, TRUSS_DARK), target);
        }
    }
}

impl RigPart for WalkableBoom {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let start_f = TOWER_HALF;
        let end_f = (self.arm_len - 0.10).max(start_f + 0.04);
        let hz = self.hoist_elev;
        let roof_lo = hz + ARM_CLEAR_HEIGHT;
        let roof_hi = roof_lo + ARM_ROOF_THICK;

        // Solid walkable steel corridor floor and roof deck.
        rig.emit_prism((start_f, end_f), (-ARM_OUTER_HALF, ARM_OUTER_HALF), (hz - ARM_FLOOR_THICK, hz), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_prism((start_f, end_f), (-ARM_OUTER_HALF, ARM_OUTER_HALF), (roof_lo, roof_hi), TRUSS_ALLOY, TRUSS_DARK, target);

        // Open-side longitudinal toe-chords, waist safety handrails, top chords, and start stanchions.
        for side in [-1.0_f32, 1.0] {
            let plane = WallPlane::boom(side);
            plane.emit_chord(rig, (start_f, end_f), (hz, hz + 0.06), (TRUSS_ALLOY, TRUSS_DARK), target);
            plane.emit_chord(rig, (start_f, end_f), (hz + 0.86, hz + 0.92), (HAZARD_AMBER, HAZARD_SHADE), target);
            plane.emit_chord(rig, (start_f, end_f), (roof_lo - 0.06, roof_lo), (TRUSS_BRIGHT, TRUSS_ALLOY), target);
            plane.emit_chord(rig, (start_f, start_f + 0.06), (hz, roof_lo), (TRUSS_ALLOY, TRUSS_DARK), target);
        }

        // Open-frame aerospace side truss bays & interior ceiling strip lights.
        let span = end_f - start_f;
        let bays = ((span / 0.72).round() as i32).max(1);
        let step = span / (bays as f32);
        for idx in 0..bays {
            let f0 = start_f + (idx as f32) * step;
            let f1 = f0 + step;
            self.emit_side_bay(rig, f0, f1, target);
            let mid = (f0 + f1) * 0.5;
            rig.emit_glow_cube((mid - 0.14, mid + 0.14), (-0.08, 0.08), (roof_lo - 0.03, roof_lo), CYAN_GLOW, 0.78, target);
        }

        // Subtle glowing deck walkway guide strips along the corridor floor edges.
        for side in [-0.62_f32, 0.62] {
            rig.emit_glow_cube((start_f + 0.06, end_f - 0.06), (side - 0.02, side + 0.02), (hz - 0.005, hz + 0.008), AMBER_GLOW, 0.65, target);
        }
    }
}

/// Structural twin-bar diagonal steel knee brace supporting the underside of the walkable boom (`3` fields).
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
        let brace_z = KneeAnchor::new(self.ground_top, self.hoist_elev).elev();
        let boom_under = self.hoist_elev - ARM_FLOOR_THICK;
        if boom_under <= brace_z + 0.12 {
            return;
        }
        let max_f = (self.arm_len - 0.14).max(TOWER_HALF + 0.08);
        let min_f = (TOWER_HALF + 0.20).min(max_f);
        let join_f = (TOWER_HALF + (self.arm_len - TOWER_HALF) * 0.55).clamp(min_f, max_f);
        rig.emit_prism((TOWER_HALF - 0.04, TOWER_HALF + 0.08), (-0.74, 0.74), (brace_z - 0.05, brace_z + 0.05), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism((join_f - 0.06, join_f + 0.06), (-0.74, 0.74), (boom_under - 0.07, boom_under), TRUSS_ALLOY, TRUSS_DARK, target);
        for sl in [-0.66_f32, 0.66] {
            rig.emit_strut((TOWER_HALF + 0.02, sl, brace_z), (join_f, sl, boom_under - 0.02), 0.036, (TRUSS_ALLOY, TRUSS_DARK), target);
        }
    }
}

/// Hollow full-door docking shroud encompassing the entire `1.50 m × 2.45 m` spacecraft airlock door (`2` fields).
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
        let (outer_w, inner_w) = (0.94_f32, 0.76_f32);
        let (z_bot, z_top) = (hz - ARM_FLOOR_THICK, hz + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK);
        let (clear_lo, clear_hi) = (hz, hz + ARM_CLEAR_HEIGHT);
        let collar = (tip - 0.12, tip);

        // Bottom threshold sill, top header lintel, and left/right vertical jambs framing the entire door opening.
        rig.emit_prism(collar, (-outer_w, outer_w), (z_bot, clear_lo), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism(collar, (-outer_w, outer_w), (clear_hi, z_top), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism(collar, (-outer_w, -inner_w), (clear_lo, clear_hi), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        rig.emit_prism(collar, (inner_w, outer_w), (clear_lo, clear_hi), TRUSS_BRIGHT, TRUSS_ALLOY, target);

        // Glowing cyan magnetic perimeter docking seal ringing the entire rocket doorway.
        let seal = (tip - 0.028, tip + 0.002);
        rig.emit_glow_cube(seal, (-outer_w, outer_w), (z_top - 0.02, z_top + 0.01), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube(seal, (-outer_w, outer_w), (z_bot - 0.01, z_bot + 0.02), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube(seal, (outer_w - 0.02, outer_w + 0.01), (z_bot, z_top), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube(seal, (-outer_w - 0.01, -outer_w + 0.02), (z_bot, z_top), CYAN_GLOW, 0.88, target);
        rig.emit_glow_cube((tip - 0.10, tip - 0.03), (-0.12, 0.12), (z_top, z_top + 0.08), AMBER_GLOW, 0.92, target);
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
        let roof_z = self.hoist_elev + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK;
        let upper_origin = rig.point(TOWER_HALF + 0.16, 0.0, roof_z + 0.10);
        let upper_target = rig.point(self.arm_len + 1.85, 0.0, roof_z - 0.35);
        let upper_dir = (upper_target - upper_origin)
            .try_normalize()
            .expect("upper crane floodlight direction must be non-zero");

        let lower_z = KneeAnchor::new(self.ground_top, self.hoist_elev).elev();
        let lower_origin = rig.point(TOWER_HALF + 0.12, 0.0, lower_z);
        let lower_target = rig.point(self.arm_len + 1.45, 0.0, self.hoist_elev + 0.35);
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
        let roof_z = self.hoist_elev + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK;
        let f0 = TOWER_HALF + 0.02;
        rig.emit_prism((f0, f0 + 0.10), (-0.52, 0.52), (roof_z, roof_z + 0.05), TRUSS_ALLOY, TRUSS_DARK, target);
        for side in [-0.44_f32, 0.44] {
            rig.emit_prism((f0 + 0.01, f0 + 0.14), (side - 0.07, side + 0.07), (roof_z + 0.05, roof_z + 0.16), PLINTH_STEEL, TRUSS_DARK, target);
            rig.emit_glow_cube((f0 + 0.135, f0 + 0.155), (side - 0.05, side + 0.05), (roof_z + 0.07, roof_z + 0.14), FLOOD_COOL_LENS, 0.96, target);
        }
        let lz = KneeAnchor::new(self.ground_top, self.hoist_elev).elev();
        rig.emit_prism((TOWER_HALF + 0.02, TOWER_HALF + 0.12), (-0.15, 0.15), (lz - 0.05, lz + 0.04), PLINTH_STEEL, TRUSS_DARK, target);
        rig.emit_glow_cube((TOWER_HALF + 0.115, TOWER_HALF + 0.135), (-0.11, 0.11), (lz - 0.035, lz + 0.025), FLOOD_WARM_LENS, 0.94, target);
    }
}
