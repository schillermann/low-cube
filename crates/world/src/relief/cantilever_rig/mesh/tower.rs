use crate::MeshTarget;
use crate::block::GridCell;
use super::super::walkway::{
    ARM_CLEAR_HEIGHT, ARM_FLOOR_THICK, ARM_INNER_HALF, ARM_ROOF_THICK, DESK_HEIGHT, DOOR_HALF_W,
    DOOR_HEIGHT, PLINTH_HEIGHT, TOWER_HALF, TOWER_INNER, WELL_FWD, WELL_LAT_MIN,
};
use super::rig_frame::{
    AMBER_GLOW, CYAN_GLOW, HAZARD_AMBER, HAZARD_SHADE, PLINTH_STEEL, RigFrame, RigPart,
    TRUSS_ALLOY, TRUSS_BRIGHT, TRUSS_DARK,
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
        rig.emit_prism((-1.00, 1.00), (-1.00, 1.00), (z0, z0 + PLINTH_HEIGHT), PLINTH_STEEL, PLINTH_STEEL, target);
        for (bf0, bf1) in [(-1.01_f32, -0.66_f32), (0.66_f32, 1.01_f32)] {
            for (bl0, bl1) in [(-1.01_f32, -0.66_f32), (0.66_f32, 1.01_f32)] {
                rig.emit_prism((bf0, bf1), (bl0, bl1), (z0 + 0.02, z0 + 0.18), HAZARD_AMBER, HAZARD_SHADE, target);
            }
        }
        for side in [-0.90_f32, 0.90] {
            rig.emit_prism((side - 0.06, side + 0.06), (-0.18, 0.18), (z0 + 0.14, z0 + 0.17), TRUSS_BRIGHT, TRUSS_ALLOY, target);
            rig.emit_prism((-0.18, 0.18), (side - 0.06, side + 0.06), (z0 + 0.14, z0 + 0.17), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        }
    }
}

/// Walkable hollow aerospace gantry tower housing the interior control desk, ladder shaft, and upper landing (`2` fields).
pub(super) struct HollowTower {
    ground_top: f32,
    hoist_elev: f32,
}

impl HollowTower {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(ground_top: f32, hoist_elev: f32) -> Self {
        Self { ground_top, hoist_elev }
    }

    fn tower_top(&self) -> f32 {
        (self.hoist_elev + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK)
            .max(self.ground_top + PLINTH_HEIGHT + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK)
    }

    fn emit_side_walls(&self, rig: &RigFrame<'_>, z_floor: f32, top_z: f32, target: &mut dyn MeshTarget) {
        let tones = (TRUSS_ALLOY, TRUSS_DARK);
        for sign in [-1.0_f32, 1.0] {
            let (l0, l1) = if sign > 0.0 { (TOWER_INNER, TOWER_HALF) } else { (-TOWER_HALF, -TOWER_INNER) };
            let lc = sign * (TOWER_INNER + 0.06);
            rig.emit_prism((-TOWER_INNER, TOWER_INNER), (l0, l1), (z_floor, z_floor + 0.85), TRUSS_DARK, PLINTH_STEEL, target);
            let mut z = z_floor + 0.85;
            let mut flip = false;
            while z + 0.15 < top_z - ARM_ROOF_THICK {
                let zn = (z + 0.90).min(top_z - ARM_ROOF_THICK);
                rig.emit_prism((-TOWER_INNER, TOWER_INNER), (l0, l1), (zn - 0.06, zn), TRUSS_ALLOY, TRUSS_DARK, target);
                let (a, b) = if flip { (-TOWER_INNER, TOWER_INNER) } else { (TOWER_INNER, -TOWER_INNER) };
                rig.emit_strut((a, lc, z), (b, lc, zn), 0.032, tones, target);
                z = zn;
                flip = !flip;
            }
        }
    }

    fn emit_rear_wall(&self, rig: &RigFrame<'_>, z_floor: f32, top_z: f32, target: &mut dyn MeshTarget) {
        let (f0, f1) = (-TOWER_HALF, -TOWER_INNER);
        let door_top = z_floor + DOOR_HEIGHT;
        rig.emit_prism((f0, f1), (-TOWER_INNER, -DOOR_HALF_W), (z_floor, door_top), TRUSS_DARK, PLINTH_STEEL, target);
        rig.emit_prism((f0, f1), (DOOR_HALF_W, TOWER_INNER), (z_floor, door_top), TRUSS_DARK, PLINTH_STEEL, target);
        rig.emit_prism((f0 - 0.01, f1 + 0.01), (-DOOR_HALF_W - 0.06, DOOR_HALF_W + 0.06), (door_top, door_top + 0.10), HAZARD_AMBER, HAZARD_SHADE, target);
        if top_z - ARM_ROOF_THICK > door_top + 0.10 {
            rig.emit_prism((f0, f1), (-TOWER_INNER, TOWER_INNER), (door_top + 0.10, top_z - ARM_ROOF_THICK), TRUSS_ALLOY, TRUSS_DARK, target);
        }
    }

    fn emit_front_wall(&self, rig: &RigFrame<'_>, z_floor: f32, top_z: f32, target: &mut dyn MeshTarget) {
        let (f0, f1) = (TOWER_INNER, TOWER_HALF);
        let waist_top = z_floor + DESK_HEIGHT;
        let win_top = z_floor + DOOR_HEIGHT;
        rig.emit_prism((f0, f1), (-TOWER_INNER, TOWER_INNER), (z_floor, waist_top), TRUSS_DARK, PLINTH_STEEL, target);
        rig.emit_prism((f0, f1), (-TOWER_INNER, -0.65), (waist_top, win_top), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_prism((f0, f1), (0.65, TOWER_INNER), (waist_top, win_top), TRUSS_ALLOY, TRUSS_DARK, target);
        if self.hoist_elev > win_top + 0.04 {
            rig.emit_prism((f0, f1), (-TOWER_INNER, TOWER_INNER), (win_top, self.hoist_elev), TRUSS_ALLOY, TRUSS_DARK, target);
        }
        let portal_top = self.hoist_elev + ARM_CLEAR_HEIGHT;
        rig.emit_prism((f0, f1), (-TOWER_INNER, -ARM_INNER_HALF), (self.hoist_elev, portal_top), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_prism((f0, f1), (ARM_INNER_HALF, TOWER_INNER), (self.hoist_elev, portal_top), TRUSS_ALLOY, TRUSS_DARK, target);
        if top_z - ARM_ROOF_THICK > portal_top + 0.02 {
            rig.emit_prism((f0, f1), (-TOWER_INNER, TOWER_INNER), (portal_top, top_z - ARM_ROOF_THICK), TRUSS_ALLOY, TRUSS_DARK, target);
        }
    }

    fn emit_upper_landing(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let (z0, z1) = (self.hoist_elev - ARM_FLOOR_THICK, self.hoist_elev);
        rig.emit_prism((-TOWER_INNER, TOWER_HALF), (-TOWER_INNER, WELL_LAT_MIN), (z0, z1), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_prism((WELL_FWD.1, TOWER_HALF), (WELL_LAT_MIN, TOWER_INNER), (z0, z1), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_prism((-TOWER_INNER, WELL_FWD.0), (WELL_LAT_MIN, TOWER_INNER), (z0, z1), TRUSS_ALLOY, TRUSS_DARK, target);
        // Hazard amber safety coaming around the interior ladder hatch opening.
        rig.emit_prism((WELL_FWD.0 - 0.04, WELL_FWD.1 + 0.04), (WELL_LAT_MIN - 0.04, WELL_LAT_MIN), (z1 - 0.02, z1 + 0.03), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((WELL_FWD.0 - 0.04, WELL_FWD.0), (WELL_LAT_MIN, TOWER_INNER), (z1 - 0.02, z1 + 0.03), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((WELL_FWD.1, WELL_FWD.1 + 0.04), (WELL_LAT_MIN, TOWER_INNER), (z1 - 0.02, z1 + 0.03), HAZARD_AMBER, HAZARD_SHADE, target);
    }
}

impl RigPart for HollowTower {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let z_floor = self.ground_top + PLINTH_HEIGHT;
        let top_z = self.tower_top();
        let (c_lo, c_hi) = (TOWER_INNER, TOWER_HALF);
        for (f0, f1) in [(-c_hi, -c_lo), (c_lo, c_hi)] {
            for (l0, l1) in [(-c_hi, -c_lo), (c_lo, c_hi)] {
                rig.emit_prism((f0, f1), (l0, l1), (z_floor, top_z), TRUSS_ALLOY, TRUSS_DARK, target);
            }
        }
        self.emit_side_walls(rig, z_floor, top_z, target);
        self.emit_rear_wall(rig, z_floor, top_z, target);
        self.emit_front_wall(rig, z_floor, top_z, target);
        self.emit_upper_landing(rig, target);
        rig.emit_prism((-TOWER_HALF, TOWER_HALF), (-TOWER_HALF, TOWER_HALF), (top_z - ARM_ROOF_THICK, top_z), TRUSS_ALLOY, TRUSS_DARK, target);
        rig.emit_glow_cube((-0.14, 0.14), (-0.14, 0.14), (top_z, top_z + 0.14), CYAN_GLOW, 0.92, target);
    }
}

/// Interior vertical boarding ladder climbing the inside of the `+lat` tower wall up to the crane arm deck (`2` fields).
pub(super) struct InteriorLadder {
    ground_top: f32,
    hoist_elev: f32,
}

impl InteriorLadder {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(ground_top: f32, hoist_elev: f32) -> Self {
        Self { ground_top, hoist_elev }
    }
}

impl RigPart for InteriorLadder {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let z_floor = self.ground_top + PLINTH_HEIGHT;
        let rail_top = self.hoist_elev + 0.85;
        let rail_lat = (TOWER_INNER - 0.08, TOWER_INNER - 0.02);
        for side in [-0.20_f32, 0.20] {
            rig.emit_prism((side - 0.022, side + 0.022), rail_lat, (z_floor, rail_top), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        }
        let mut rz = z_floor + 0.24;
        while rz <= self.hoist_elev + 0.06 {
            rig.emit_prism((-0.19, 0.19), (TOWER_INNER - 0.10, TOWER_INNER - 0.04), (rz - 0.018, rz + 0.018), HAZARD_AMBER, HAZARD_SHADE, target);
            rig.emit_glow_cube((-0.14, 0.14), (TOWER_INNER - 0.105, TOWER_INNER - 0.095), (rz - 0.010, rz + 0.010), AMBER_GLOW, 0.72, target);
            rz += 0.28;
        }
    }
}
