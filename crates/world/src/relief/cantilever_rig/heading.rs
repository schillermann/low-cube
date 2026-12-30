use std::f32::consts::FRAC_PI_2;
use super::mesh::RigJoystick;

const SLEW_DURATION_SECS: f32 = 1.2;
const LEVER_RETURN_RATE: f32 = 3.2;

/// Normalized deflection (`-1.0..=1.0`) of the three crane operator joysticks (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct DeskLevers {
    hoist: f32,
    reach: f32,
    slew: f32,
}

impl DeskLevers {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(hoist: f32, reach: f32, slew: f32) -> Self {
        Self { hoist, reach, slew }
    }

    pub(super) const fn centered() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub(super) const fn tilts(self) -> [f32; 3] {
        [self.hoist, self.reach, self.slew]
    }

    pub(super) fn active(self) -> bool {
        self.hoist.abs() > 1e-4 || self.reach.abs() > 1e-4 || self.slew.abs() > 1e-4
    }

    pub(super) fn kick(&mut self, stick: RigJoystick, delta: i32) {
        let sign = if delta > 0 { 1.0 } else { -1.0 };
        match stick {
            RigJoystick::Hoist => self.hoist = sign,
            RigJoystick::Reach => self.reach = sign,
            RigJoystick::Slew => self.slew = sign,
            RigJoystick::MagLock => {}
        }
    }

    pub(super) fn spring_return(&mut self, dt: f32, hold_slew: bool) -> bool {
        let step = dt.max(0.0) * LEVER_RETURN_RATE;
        let relax = |val: &mut f32| -> bool {
            if val.abs() <= 1e-4 {
                *val = 0.0;
                return false;
            }
            *val = if *val > 0.0 { (*val - step).max(0.0) } else { (*val + step).min(0.0) };
            true
        };
        let a = relax(&mut self.hoist);
        let b = relax(&mut self.reach);
        let c = if hold_slew { false } else { relax(&mut self.slew) };
        a || b || c
    }
}

/// Azimuthal quarter-turn heading, smooth visual-lag `90°` slew state, and joystick deflections (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CraneHeading {
    turn: u8,
    lag_dir: i8,
    slew_progress: f32,
    levers: DeskLevers,
}

impl CraneHeading {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(turn: u8, lag_dir: i8, slew_progress: f32, levers: DeskLevers) -> Self {
        Self { turn, lag_dir, slew_progress, levers }
    }

    pub(super) const fn resting(turn: u8) -> Self {
        Self::new(turn & 3, 0, 0.0, DeskLevers::centered())
    }

    pub(super) const fn active(self) -> bool {
        self.lag_dir != 0
    }

    pub(super) const fn committed_turn(self) -> u8 {
        self.turn & 3
    }

    pub(super) const fn lever_tilts(self) -> [f32; 3] {
        self.levers.tilts()
    }

    pub(super) fn kick_lever(&mut self, stick: RigJoystick, delta: i32) {
        self.levers.kick(stick, delta);
    }

    pub(super) fn slew_angle_rad(self) -> f32 {
        if !self.active() {
            return 0.0;
        }
        let t = self.slew_progress.clamp(0.0, 1.0);
        let remaining = 1.0 - t * t * (3.0 - 2.0 * t);
        (self.lag_dir as f32) * FRAC_PI_2 * remaining
    }

    pub(super) fn visual_angle_rad(self) -> f32 {
        (f32::from(self.turn & 3)) * FRAC_PI_2 + self.slew_angle_rad()
    }

    /// Instantaneous angular velocity (`rad/s`) of the rotating crane turntable during an active `90°` slew.
    pub(super) fn slew_angular_velocity(self) -> f32 {
        if !self.active() {
            return 0.0;
        }
        let t = self.slew_progress.clamp(0.0, 1.0);
        let slope = 6.0 * t * (1.0 - t) / SLEW_DURATION_SECS;
        -(self.lag_dir as f32) * FRAC_PI_2 * slope
    }

    /// Commits the exact `90°` quarter-turn immediately and sets a `-90°` visual lag to ease out smoothly.
    pub(super) fn commit_slew(&mut self, delta: i32) -> Option<i32> {
        if self.active() || delta == 0 {
            return None;
        }
        let dir: i32 = if delta > 0 { 1 } else { -1 };
        let steps = dir.rem_euclid(4);
        self.turn = (self.turn + steps as u8) & 3;
        self.lag_dir = -dir as i8;
        self.slew_progress = 0.0;
        self.levers.kick(RigJoystick::Slew, dir);
        Some(steps)
    }

    /// Advances active slew animation and joystick spring-return, returning `(changed, still_active)`.
    pub(super) fn advance(&mut self, dt: f32) -> (bool, bool) {
        let mut changed = false;
        if self.active() {
            changed = true;
            self.slew_progress = (self.slew_progress + dt.max(0.0) / SLEW_DURATION_SECS).min(1.0);
            if self.slew_progress >= 1.0 {
                self.lag_dir = 0;
                self.slew_progress = 0.0;
            }
        }
        if self.levers.spring_return(dt, self.active()) {
            changed = true;
        }
        (changed, self.active() || self.levers.active())
    }

    /// Immediately finishes any pending slew visual lag and re-centers all desk joysticks (for WAL replay).
    pub(super) fn settle(&mut self) -> bool {
        let was_active = self.active() || self.levers.active();
        self.lag_dir = 0;
        self.slew_progress = 0.0;
        self.levers = DeskLevers::centered();
        was_active
    }
}
