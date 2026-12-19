use std::f32::consts::TAU;
use glam::{DVec3, Vec3};

const ORBIT_YAW_INIT: f32 = 0.58;
const ORBIT_PITCH_INIT: f32 = 0.56;
const PERSPECTIVE_DIST: f64 = 3.2;

/// Immutable oscillating beacon phase delivering flash tone and expanding sonar ring (`1` private field).
#[derive(Clone, Copy, Debug)]
pub(super) struct BeaconPulse {
    secs: f32,
}

impl BeaconPulse {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(secs: f32) -> Self {
        Self { secs }
    }

    pub(super) fn advanced(self, dt: f32) -> Self {
        Self::new((self.secs + dt.max(0.0)) % 600.0)
    }

    /// Tells a collaborator `(beacon_color, blink_wave, sonar_radius, sonar_fade)` without exposing raw phase.
    pub(super) fn present<R>(self, f: impl FnOnce(Vec3, f32, f32, f32) -> R) -> R {
        let blink = 0.5 + 0.5 * (self.secs * TAU * 2.2).sin();
        let ring = (self.secs * 1.15).fract();
        let col = Vec3::new(1.00, 0.56, 0.14).lerp(Vec3::new(1.00, 0.98, 0.72), blink);
        let sonar_r = 0.016 + ring * 0.044;
        let sonar_fade = (1.0 - ring).clamp(0.15, 1.0);
        f(col, blink, sonar_r, sonar_fade)
    }
}

/// Immutable true 3D perspective orbit camera for `SolarChartModal` (`3` private fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct ChartCamera {
    focus: DVec3,
    half_span: f64,
    angles: (f32, f32),
}

impl ChartCamera {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(focus: DVec3, half_span: f64, angles: (f32, f32)) -> Self {
        Self { focus, half_span, angles }
    }

    pub(super) const fn inclined(focus: DVec3, half_span: f64) -> Self {
        Self::new(focus, half_span, (ORBIT_YAW_INIT, ORBIT_PITCH_INIT))
    }

    pub(super) fn transfer_frame<R>(self, f: impl FnOnce(DVec3, f64) -> R) -> R {
        f(self.focus, self.half_span)
    }

    pub(super) fn orbited(self, dyaw: f32, dpitch: f32) -> Self {
        let yaw = (self.angles.0 + dyaw).rem_euclid(TAU);
        let pitch = (self.angles.1 + dpitch).clamp(-1.32, 1.32);
        Self::new(self.focus, self.half_span, (yaw, pitch))
    }

    pub(super) const fn with_initial_orbit(self) -> Self {
        Self::new(self.focus, self.half_span, (ORBIT_YAW_INIT, ORBIT_PITCH_INIT))
    }

    pub(super) fn panned_plane(self, right_steps: f64, fwd_steps: f64) -> Self {
        let yaw = f64::from(self.angles.0);
        let right = DVec3::new(yaw.cos(), 0.0, -yaw.sin());
        let fwd = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let step = self.half_span * 0.14;
        Self::new(self.focus + (right * right_steps + fwd * fwd_steps) * step, self.half_span, self.angles)
    }

    pub(super) fn panned_vertical(self, up_steps: f64) -> Self {
        let next = DVec3::new(self.focus.x, self.focus.y + up_steps * self.half_span * 0.10, self.focus.z);
        Self::new(next, self.half_span, self.angles)
    }

    pub(super) fn zoomed(self, factor: f64, max_span: f64) -> Self {
        let span = (self.half_span * factor).clamp(16.0, max_span.max(1_200.0));
        Self::new(self.focus, span, self.angles)
    }

    pub(super) const fn recentered(self, world_pt: DVec3) -> Self {
        Self::new(world_pt, self.half_span, self.angles)
    }

    fn basis(self) -> (DVec3, DVec3, DVec3) {
        let yaw = f64::from(self.angles.0);
        let pitch = f64::from(self.angles.1);
        let cp = pitch.cos();
        let cam_dir = DVec3::new(cp * yaw.sin(), pitch.sin(), cp * yaw.cos());
        let right = DVec3::new(yaw.cos(), 0.0, -yaw.sin());
        let up = cam_dir.cross(right).normalize();
        (right, up, cam_dir)
    }

    /// Projects a 3D world point through the perspective orbit camera into `(ndc_x, ndc_y, depth_scale)`.
    pub(super) fn project_depth(self, world_pt: DVec3, inv_aspect: f32) -> (f32, f32, f32) {
        let scale = self.half_span.max(1.0);
        let rel = (world_pt - self.focus) / scale;
        let (right, up, cam_dir) = self.basis();
        let x_cam = rel.dot(right);
        let y_cam = rel.dot(up);
        let z_cam = rel.dot(cam_dir);
        let denom = (PERSPECTIVE_DIST - z_cam).max(0.35);
        let persp = (PERSPECTIVE_DIST / denom) as f32;
        let sx = (x_cam as f32) * persp * 0.78 * inv_aspect;
        let sy = (y_cam as f32) * persp * 0.72 - 0.03;
        (sx, sy, persp)
    }

    pub(super) fn project(self, world_pt: DVec3, inv_aspect: f32) -> (f32, f32) {
        let (sx, sy, _) = self.project_depth(world_pt, inv_aspect);
        (sx, sy)
    }
}
