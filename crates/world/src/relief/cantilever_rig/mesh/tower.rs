use crate::MeshTarget;
use crate::block::GridCell;
use super::rig_frame::{
    CYAN_GLOW, HAZARD_AMBER, HAZARD_SHADE, PLINTH_STEEL, RigFrame, RigPart, TRUSS_ALLOY,
    TRUSS_BRIGHT, TRUSS_DARK,
};

/// Exact `0.5m × 0.5m` ground anchor pad preserving grid-cell footprint alignment (`2` fields).
pub(super) struct CellAnchorPad {
    cell: GridCell,
    ground_top: f32,
}

impl CellAnchorPad {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(cell: GridCell, ground_top: f32) -> Self {
        Self { cell, ground_top }
    }
}

impl RigPart for CellAnchorPad {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        rig.emit_cell_pad(self.cell, (self.ground_top, self.ground_top + 0.08), PLINTH_STEEL, target);
    }
}

/// Grounded `4 × 4`-block (`2.0m × 2.0m`) bolted steel launchpad plinth with corner bumpers (`1` field).
pub(super) struct LaunchPlinth {
    ground_top: f32,
}

impl LaunchPlinth {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(ground_top: f32) -> Self {
        Self { ground_top }
    }
}

impl RigPart for LaunchPlinth {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let z0 = self.ground_top;
        // Heavy 4x4-block (2.00m x 2.00m) bolted steel launchpad foundation & stepped turntable deck.
        rig.emit_prism((-1.00, 1.00), (-1.00, 1.00), (z0, z0 + 0.14), PLINTH_STEEL, PLINTH_STEEL, target);
        rig.emit_prism((-0.80, 0.80), (-0.80, 0.80), (z0 + 0.14, z0 + 0.21), TRUSS_ALLOY, TRUSS_DARK, target);
        // Four bold yellow-orange safety corner bumpers framing the 4x4 launchpad perimeter.
        for (bf0, bf1) in [(-1.01_f32, -0.66_f32), (0.66_f32, 1.01_f32)] {
            for (bl0, bl1) in [(-1.01_f32, -0.66_f32), (0.66_f32, 1.01_f32)] {
                rig.emit_prism((bf0, bf1), (bl0, bl1), (z0 + 0.02, z0 + 0.18), HAZARD_AMBER, HAZARD_SHADE, target);
            }
        }
        // Bright steel tie-down anchor plates along the four outer plinth edges.
        for side in [-0.90_f32, 0.90] {
            rig.emit_prism((side - 0.06, side + 0.06), (-0.18, 0.18), (z0 + 0.14, z0 + 0.18), TRUSS_BRIGHT, TRUSS_ALLOY, target);
            rig.emit_prism((-0.18, 0.18), (side - 0.06, side + 0.06), (z0 + 0.14, z0 + 0.18), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        }
        // Heavy bolted turntable slew-ring mast collar & 4 bright titanium anchor bolts.
        rig.emit_prism((-0.42, 0.42), (-0.42, 0.42), (z0 + 0.21, z0 + 0.29), TRUSS_ALLOY, TRUSS_DARK, target);
        for sf in [-0.34_f32, 0.34] {
            for sl in [-0.34_f32, 0.34] {
                rig.emit_prism(
                    (sf - 0.036, sf + 0.036),
                    (sl - 0.036, sl + 0.036),
                    (z0 + 0.29, z0 + 0.33),
                    TRUSS_BRIGHT, TRUSS_ALLOY, target,
                );
            }
        }
    }
}

/// Wide open-frame aerospace lattice mast with internal rack rail & cyan beacon cap (`2` fields).
pub(super) struct LatticeMast {
    foot_z: f32,
    top_z: f32,
}

impl LatticeMast {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(foot_z: f32, top_z: f32) -> Self {
        Self { foot_z, top_z }
    }

    fn emit_bay_ring(&self, rig: &RigFrame<'_>, z: f32, chord: f32, target: &mut dyn MeshTarget) {
        let (bar, edge) = (0.024_f32, chord - 0.028);
        for sl in [-chord, chord] {
            rig.emit_prism((-edge, edge), (sl - bar, sl + bar), (z - bar, z + bar), TRUSS_ALLOY, TRUSS_DARK, target);
        }
        for sf in [-chord, chord] {
            rig.emit_prism((sf - bar, sf + bar), (-edge, edge), (z - bar, z + bar), TRUSS_ALLOY, TRUSS_DARK, target);
        }
    }

    fn emit_bay_diagonals(&self, rig: &RigFrame<'_>, z0: f32, z1: f32, chord: f32, flip: bool, target: &mut dyn MeshTarget) {
        let (a, b) = if flip { (-chord, chord) } else { (chord, -chord) };
        let tones = (TRUSS_ALLOY, TRUSS_DARK);
        rig.emit_strut((a, chord, z0), (b, chord, z1), 0.022, tones, target);
        rig.emit_strut((b, -chord, z0), (a, -chord, z1), 0.022, tones, target);
        rig.emit_strut((chord, a, z0), (chord, b, z1), 0.022, tones, target);
        rig.emit_strut((-chord, b, z0), (-chord, a, z1), 0.022, tones, target);
    }
}

impl RigPart for LatticeMast {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let (chord, half_p) = (0.235_f32, 0.036_f32);
        for sf in [-chord, chord] {
            for sl in [-chord, chord] {
                rig.emit_prism(
                    (sf - half_p, sf + half_p),
                    (sl - half_p, sl + half_p),
                    (self.foot_z, self.top_z),
                    TRUSS_ALLOY, TRUSS_DARK, target,
                );
            }
        }
        let bay_h = 0.42_f32;
        let mut z = self.foot_z;
        let mut flip = false;
        while z + 0.12 < self.top_z {
            let z_next = (z + bay_h).min(self.top_z);
            self.emit_bay_ring(rig, z_next, chord, target);
            self.emit_bay_diagonals(rig, z, z_next, chord, flip, target);
            z = z_next;
            flip = !flip;
        }
        rig.emit_prism((0.060, 0.150), (-0.055, 0.055), (self.foot_z, self.top_z), TRUSS_DARK, TRUSS_DARK, target);
        let mut tooth_z = self.foot_z + 0.12;
        while tooth_z < self.top_z - 0.10 {
            rig.emit_prism((0.145, 0.215), (-0.048, 0.048), (tooth_z, tooth_z + 0.048), TRUSS_BRIGHT, TRUSS_ALLOY, target);
            tooth_z += 0.18;
        }
        rig.emit_prism((-0.285, 0.285), (-0.285, 0.285), (self.top_z, self.top_z + 0.075), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_glow_cube((-0.092, 0.092), (-0.092, 0.092), (self.top_z + 0.075, self.top_z + 0.185), CYAN_GLOW, 0.92, target);
    }
}

/// Stationary vertical hoist carriage with lower/upper yellow-orange lift collars framing the slew joint (`1` field).
pub(super) struct HoistCarriage {
    hoist_elev: f32,
}

impl HoistCarriage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(hoist_elev: f32) -> Self {
        Self { hoist_elev }
    }
}

impl RigPart for HoistCarriage {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let hz = self.hoist_elev;
        rig.emit_prism((-0.290, 0.290), (-0.290, 0.290), (hz + 0.015, hz + 0.485), TRUSS_DARK, TRUSS_DARK, target);
        rig.emit_prism((-0.325, 0.325), (-0.325, 0.325), (hz + 0.010, hz + 0.080), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((-0.325, 0.325), (-0.325, 0.325), (hz + 0.420, hz + 0.490), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((-0.240, 0.240), (-0.240, 0.240), (hz + 0.490, hz + 0.565), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((-0.265, 0.265), (-0.110, 0.110), (hz + 0.510, hz + 0.555), TRUSS_BRIGHT, TRUSS_ALLOY, target);
    }
}
