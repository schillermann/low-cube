use crate::MeshTarget;
use crate::block::GridCell;
use super::super::walkway::{
    ARM_CLEAR_HEIGHT, ARM_FLOOR_THICK, ARM_ROOF_THICK, BASE_PLATE_HEIGHT, DOOR_HEIGHT,
    PLINTH_HALF, PLINTH_HEIGHT, SLEW_AXIS_TOP, TOWER_HALF, TOWER_INNER, WELL_FWD, WELL_LAT_MIN,
};
use super::lattice::{LatticeStack, PortalKnees, WallPlane};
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

/// Grounded `5 × 5`-block (`2.5m × 2.5m`) grid-aligned steel base plate and stationary lower slewing-axis bearing (`1` field).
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
        let z_base = z0 + BASE_PLATE_HEIGHT;
        let z_axis = z0 + SLEW_AXIS_TOP;
        let h = PLINTH_HALF;
        // Stationary bolted 5×5 grid-flush base plate (Bodenplatte).
        rig.emit_prism((-h, h), (-h, h), (z0, z_base), PLINTH_STEEL, PLINTH_STEEL, target);
        for (bf0, bf1) in [(-h, -h + 0.36), (h - 0.36, h)] {
            for (bl0, bl1) in [(-h, -h + 0.36), (h - 0.36, h)] {
                rig.emit_prism((bf0, bf1), (bl0, bl1), (z0 + 0.01, z_base + 0.02), HAZARD_AMBER, HAZARD_SHADE, target);
            }
        }
        for side in [-1.14_f32, 1.14] {
            rig.emit_prism((side - 0.06, side + 0.06), (-0.22, 0.22), (z_base - 0.01, z_base + 0.015), TRUSS_BRIGHT, TRUSS_ALLOY, target);
            rig.emit_prism((-0.22, 0.22), (side - 0.06, side + 0.06), (z_base - 0.01, z_base + 0.015), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        }
        // Stationary central rotation axis & machined lower bearing race (Drehachse).
        rig.emit_octagonal_drum(0.56, (z_base, z_axis), TRUSS_DARK, TRUSS_DARK, target);
        rig.emit_octagonal_drum(0.62, (z_base + 0.025, z_base + 0.060), TRUSS_BRIGHT, TRUSS_ALLOY, target);
    }
}

/// Rotating upper slewing-ring flange and walkable turntable floor deck that turns with the crane tower (`1` field).
pub(super) struct TurntableDeck {
    ground_top: f32,
}

impl TurntableDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(ground_top: f32) -> Self {
        Self { ground_top }
    }
}

impl RigPart for TurntableDeck {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let z0 = self.ground_top;
        let z_ring = z0 + BASE_PLATE_HEIGHT + 0.062;
        let z_deck = z0 + SLEW_AXIS_TOP;
        let z_floor = z0 + PLINTH_HEIGHT;
        // Rotating upper slewing gear flange & radial drive lugs.
        rig.emit_octagonal_drum(0.65, (z_ring, z_deck), TRUSS_ALLOY, TRUSS_DARK, target);
        for side in [-1.0_f32, 1.0] {
            let (a, b) = if side > 0.0 { (0.63, 0.72) } else { (-0.72, -0.63) };
            rig.emit_prism((a, b), (-0.08, 0.08), (z_ring, z_deck), HAZARD_AMBER, HAZARD_SHADE, target);
            rig.emit_prism((-0.08, 0.08), (a, b), (z_ring, z_deck), HAZARD_AMBER, HAZARD_SHADE, target);
        }
        // Rotating turntable floor deck (Drehboden) carrying the operator, desk, ladder, and tower.
        let half = TOWER_HALF + 0.03;
        rig.emit_prism((-half, half), (-half, half), (z_deck, z_floor - 0.006), TRUSS_DARK, TRUSS_ALLOY, target);
        rig.emit_prism((-0.84, 0.84), (-0.84, 0.84), (z_floor - 0.006, z_floor), PLINTH_STEEL, TRUSS_DARK, target);
        for lat in [-0.48_f32, 0.0, 0.48] {
            rig.emit_prism((-0.80, 0.80), (lat - 0.04, lat + 0.04), (z_floor - 0.004, z_floor + 0.003), TRUSS_ALLOY, TRUSS_DARK, target);
        }
        rig.emit_prism((-half, -half + 0.12), (-0.78, 0.78), (z_floor - 0.012, z_floor + 0.004), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((half - 0.12, half), (-0.78, 0.78), (z_floor - 0.012, z_floor + 0.004), TRUSS_BRIGHT, TRUSS_ALLOY, target);
        for side in [-1.0_f32, 1.0] {
            let (l0, l1) = if side > 0.0 { (TOWER_HALF, half + 0.01) } else { (-half - 0.01, -TOWER_HALF) };
            rig.emit_prism((-0.95, 0.95), (l0, l1), (z_deck + 0.01, z_floor - 0.005), TRUSS_BRIGHT, TRUSS_DARK, target);
        }
    }
}

/// Walkable open-lattice aerospace gantry tower housing the control desk, ladder shaft, and upper landing (`2` fields).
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

    fn emit_rear_lattice(&self, rig: &RigFrame<'_>, z_floor: f32, z_roof: f32, target: &mut dyn MeshTarget) {
        let rear = WallPlane::tower(-1.0, 0.0);
        let door_top = (z_floor + DOOR_HEIGHT).min(z_roof);
        PortalKnees::new(rear, door_top, -0.52, 0.42).emit(rig, target);
        rear.emit_chord(rig, (-TOWER_INNER, TOWER_INNER), (door_top - 0.08, door_top), (HAZARD_AMBER, HAZARD_SHADE), target);
        LatticeStack::tower(rear, (door_top, z_roof)).emit(rig, target);
    }

    fn emit_front_lattice(&self, rig: &RigFrame<'_>, z_floor: f32, z_roof: f32, target: &mut dyn MeshTarget) {
        let front = WallPlane::tower(1.0, 0.0);
        let under_boom = self.hoist_elev.min(z_roof);
        let waist_z = (z_floor + 0.85).min(under_boom);
        let obs_top = (z_floor + DOOR_HEIGHT).min(under_boom);
        LatticeStack::tower(front, (z_floor, waist_z)).emit(rig, target);
        if obs_top > waist_z + 0.30 {
            let knee_h = ((obs_top - waist_z) * 0.32).min(0.45);
            PortalKnees::new(front, waist_z, knee_h, 0.48).emit(rig, target);
            PortalKnees::new(front, obs_top, -knee_h, 0.48).emit(rig, target);
            front.emit_chord(rig, (-TOWER_INNER, TOWER_INNER), (obs_top - 0.06, obs_top), (TRUSS_ALLOY, TRUSS_DARK), target);
        }
        LatticeStack::tower(front, (obs_top, under_boom)).emit(rig, target);
        LatticeStack::tower(front, (self.hoist_elev + ARM_CLEAR_HEIGHT, z_roof)).emit(rig, target);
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
        let z_roof = top_z - ARM_ROOF_THICK;
        let (c_lo, c_hi) = (TOWER_INNER, TOWER_HALF);
        for (f0, f1) in [(-c_hi, -c_lo), (c_lo, c_hi)] {
            for (l0, l1) in [(-c_hi, -c_lo), (c_lo, c_hi)] {
                rig.emit_prism((f0, f1), (l0, l1), (z_floor, top_z), TRUSS_ALLOY, TRUSS_DARK, target);
            }
        }
        for ny in [-1.0_f32, 1.0] {
            LatticeStack::tower(WallPlane::tower(0.0, ny), (z_floor, z_roof)).emit(rig, target);
        }
        self.emit_rear_lattice(rig, z_floor, z_roof, target);
        self.emit_front_lattice(rig, z_floor, z_roof, target);
        self.emit_upper_landing(rig, target);
        rig.emit_prism((-TOWER_HALF, TOWER_HALF), (-TOWER_HALF, TOWER_HALF), (z_roof, top_z), TRUSS_ALLOY, TRUSS_DARK, target);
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
