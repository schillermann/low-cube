use crate::block::GridCell;

pub(super) const PLINTH_HEIGHT: f32 = 0.14;
pub(super) const TOWER_HALF: f32 = 0.95;
const TOWER_WALL: f32 = 0.12;
pub(super) const TOWER_INNER: f32 = TOWER_HALF - TOWER_WALL;
pub(super) const DOOR_HALF_W: f32 = 0.55;
pub(super) const DOOR_HEIGHT: f32 = 2.35;
pub(super) const ARM_INNER_HALF: f32 = 0.78;
pub(super) const ARM_OUTER_HALF: f32 = 0.90;
pub(super) const ARM_CLEAR_HEIGHT: f32 = 2.48;
pub(super) const ARM_ROOF_THICK: f32 = 0.12;
pub(super) const ARM_FLOOR_THICK: f32 = 0.10;
pub(super) const DESK_FWD: (f32, f32) = (0.25, 0.68);
pub(super) const DESK_LAT: (f32, f32) = (-0.42, 0.42);
pub(super) const DESK_HEIGHT: f32 = 0.96;
const LADDER_FWD: (f32, f32) = (-0.26, 0.26);
const LADDER_LAT: (f32, f32) = (0.66, TOWER_INNER);
pub(super) const WELL_FWD: (f32, f32) = (-0.36, 0.36);
pub(super) const WELL_LAT_MIN: f32 = 0.24;

/// Continuous 3D collision & walkability envelope of the hollow crane tower, interior ladder, console, and walkable boom (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct RigWalkway {
    ground_top: f32,
    hoist_elev: f32,
    arm_len: f32,
    reach_steps: i32,
}

impl RigWalkway {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(ground_top: f32, hoist_elev: f32, arm_len: f32, reach_steps: i32) -> Self {
        Self { ground_top, hoist_elev, arm_len, reach_steps }
    }

    const fn floor_elev(&self) -> f32 {
        self.ground_top + PLINTH_HEIGHT
    }

    pub(super) fn tower_top(&self) -> f32 {
        (self.hoist_elev + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK)
            .max(self.floor_elev() + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK)
    }

    const fn arm_roof_top(&self) -> f32 {
        self.hoist_elev + ARM_CLEAR_HEIGHT + ARM_ROOF_THICK
    }

    const fn desk_top(&self) -> f32 {
        self.floor_elev() + DESK_HEIGHT
    }

    const fn in_rear_door(&self, lat: f32, z: f32) -> bool {
        lat.abs() <= DOOR_HALF_W && z >= self.floor_elev() - 0.05 && z <= self.floor_elev() + DOOR_HEIGHT
    }

    const fn in_front_arm_portal(&self, lat: f32, z: f32) -> bool {
        lat.abs() <= ARM_INNER_HALF && z >= self.hoist_elev - 0.05 && z <= self.hoist_elev + ARM_CLEAR_HEIGHT
    }

    const fn in_front_window(&self, lat: f32, z: f32) -> bool {
        lat.abs() <= 0.65 && z >= self.desk_top() + 0.02 && z <= self.floor_elev() + DOOR_HEIGHT
    }

    const fn in_ladder_well(&self, fwd: f32, lat: f32) -> bool {
        fwd >= WELL_FWD.0 && fwd <= WELL_FWD.1 && lat >= WELL_LAT_MIN && lat <= TOWER_INNER
    }

    pub(super) fn occupies_ladder(&self, fwd: f32, lat: f32, z: f32) -> bool {
        self.reach_steps > 0
            && fwd >= LADDER_FWD.0
            && fwd <= LADDER_FWD.1
            && lat >= LADDER_LAT.0
            && lat <= TOWER_HALF
            && z >= self.floor_elev() - 0.05
            && z <= self.hoist_elev + 0.18
    }

    pub(super) fn occupies_desk(&self, fwd: f32, lat: f32, z: f32) -> bool {
        self.reach_steps > 0
            && fwd >= DESK_FWD.0
            && fwd <= DESK_FWD.1
            && lat >= DESK_LAT.0
            && lat <= DESK_LAT.1
            && z >= self.ground_top - 0.05
            && z <= self.desk_top() + 0.45
    }

    fn in_tower_wall(&self, fwd: f32, lat: f32, z: f32) -> bool {
        if fwd.abs() > TOWER_HALF || lat.abs() > TOWER_HALF || z < self.floor_elev() || z > self.tower_top() {
            return false;
        }
        if fwd.abs() < TOWER_INNER && lat.abs() < TOWER_INNER {
            return false;
        }
        if fwd <= -TOWER_INNER && self.in_rear_door(lat, z) {
            return false;
        }
        if fwd >= TOWER_INNER && (self.in_front_arm_portal(lat, z) || self.in_front_window(lat, z)) {
            return false;
        }
        true
    }

    pub(super) fn constrain_support(&self, fwd: f32, lat: f32, mut support_h: f32, foot_elev: f32) -> f32 {
        let z_floor = self.floor_elev();
        if self.reach_steps <= 0 {
            if fwd.abs() <= GridCell::SPAN * 0.5 && lat.abs() <= GridCell::SPAN * 0.5 && foot_elev + 0.08 > self.ground_top {
                return support_h.max(self.hoist_elev + GridCell::SPAN);
            }
            return support_h;
        }
        let in_plinth = fwd.abs() <= 1.0 && lat.abs() <= 1.0;
        if in_plinth && foot_elev <= z_floor + 0.25 {
            support_h = support_h.max(z_floor);
        }
        let in_tower = fwd.abs() <= TOWER_HALF && lat.abs() <= TOWER_HALF;
        if in_tower {
            if self.in_tower_wall(fwd, lat, foot_elev + 0.40) {
                return support_h.max(self.tower_top());
            }
            if fwd >= DESK_FWD.0 && fwd <= DESK_FWD.1 && lat >= DESK_LAT.0 && lat <= DESK_LAT.1
                && foot_elev >= self.ground_top - 0.1 && foot_elev < self.desk_top() + 0.05
            {
                support_h = support_h.max(self.desk_top());
            }
            let on_landing = !self.in_ladder_well(fwd, lat)
                && foot_elev >= self.hoist_elev - 0.35
                && foot_elev < self.arm_roof_top() - 0.20;
            if on_landing {
                support_h = support_h.max(self.hoist_elev);
            }
            if foot_elev >= self.tower_top() - 0.35 {
                support_h = support_h.max(self.tower_top());
            }
        }
        let in_arm = fwd >= TOWER_INNER && fwd <= self.arm_len + 0.08 && lat.abs() <= ARM_OUTER_HALF;
        if in_arm && foot_elev >= self.hoist_elev - 0.35 {
            if lat.abs() >= ARM_INNER_HALF && foot_elev < self.arm_roof_top() - 0.20 {
                return support_h.max(self.arm_roof_top());
            }
            if foot_elev >= self.arm_roof_top() - 0.35 {
                support_h = support_h.max(self.arm_roof_top());
            } else {
                support_h = support_h.max(self.hoist_elev);
            }
        }
        support_h
    }

    pub(super) fn hit_top(&self, fwd: f32, lat: f32, z: f32) -> Option<f32> {
        let z_floor = self.floor_elev();
        if self.reach_steps <= 0 {
            let half = GridCell::SPAN * 0.5;
            if fwd.abs() <= half && lat.abs() <= half && z >= self.ground_top - 0.05 && z <= self.hoist_elev + 0.65 {
                return Some(self.hoist_elev + 0.65);
            }
            return None;
        }
        if fwd.abs() <= 1.0 && lat.abs() <= 1.0 && z >= self.ground_top - 0.02 && z <= z_floor + 0.02 {
            return Some(z_floor);
        }
        if self.occupies_ladder(fwd, lat, z) {
            return Some(self.hoist_elev + 0.15);
        }
        if self.occupies_desk(fwd, lat, z) && z <= self.desk_top() + 0.04 {
            return Some(self.desk_top());
        }
        if fwd.abs() <= TOWER_HALF && lat.abs() <= TOWER_HALF {
            if self.in_tower_wall(fwd, lat, z) {
                return Some(self.tower_top());
            }
            if !self.in_ladder_well(fwd, lat)
                && z >= self.hoist_elev - ARM_FLOOR_THICK
                && z <= self.hoist_elev + 0.02
            {
                return Some(self.hoist_elev);
            }
            if z >= self.tower_top() - ARM_ROOF_THICK && z <= self.tower_top() + 0.02 {
                return Some(self.tower_top());
            }
        }
        if fwd >= TOWER_INNER && fwd <= self.arm_len + 0.08 && lat.abs() <= ARM_OUTER_HALF {
            if z >= self.hoist_elev - ARM_FLOOR_THICK && z <= self.hoist_elev + 0.02 {
                return Some(self.hoist_elev);
            }
            if z >= self.arm_roof_top() - ARM_ROOF_THICK && z <= self.arm_roof_top() + 0.02 {
                return Some(self.arm_roof_top());
            }
            if lat.abs() >= ARM_INNER_HALF && z >= self.hoist_elev && z <= self.arm_roof_top() {
                return Some(self.arm_roof_top());
            }
        }
        None
    }
}
