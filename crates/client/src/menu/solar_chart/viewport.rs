use glam::{DVec3, Vec3};
use world::{BodyId, CelestialAtlas};
use crate::menu::widget::{ScreenBounds, ScreenPoint};
use super::camera::{BeaconPulse, ChartCamera};

/// Polymorphic selected body state on the Solar System Map avoiding `Option<BodyId>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartSelection {
    Unselected,
    Locked(BodyId),
}

/// Interactive 3D orbit, pan, logarithmic zoom, and beacon clock of `SolarChartModal` (`4` private fields).
#[derive(Clone, Copy, Debug)]
pub struct ChartViewport {
    camera: ChartCamera,
    cursor: ScreenPoint,
    dragging: bool,
    pulse: BeaconPulse,
}

impl ChartViewport {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn from_camera(camera: ChartCamera, cursor: ScreenPoint, dragging: bool, pulse: BeaconPulse) -> Self {
        Self { camera, cursor, dragging, pulse }
    }

    pub fn calibrated(atlas: CelestialAtlas, ship_pos: Vec3, cursor: ScreenPoint) -> Self {
        if let Some(eph) = atlas.ephemeris() {
            let sun = eph.snapshot_all(0.0)[0].center();
            let span = (eph.proportions().astronomical_unit() * 2.15).max(500.0);
            Self::from_camera(ChartCamera::inclined(sun, span), cursor, false, BeaconPulse::new(0.0))
        } else {
            Self::from_camera(ChartCamera::inclined(ship_pos.as_dvec3(), 480.0), cursor, false, BeaconPulse::new(0.0))
        }
    }

    pub(super) fn transfer_frame<R>(self, f: impl FnOnce(DVec3, f64) -> R) -> R {
        self.camera.transfer_frame(f)
    }

    pub(super) fn present_pulse<R>(self, f: impl FnOnce(Vec3, f32, f32, f32) -> R) -> R {
        self.pulse.present(f)
    }

    pub(super) const fn cursor_point(self) -> ScreenPoint {
        self.cursor
    }

    pub fn step(&mut self, dt: f32) {
        self.pulse = self.pulse.advanced(dt);
    }

    pub fn move_cursor(&mut self, next: ScreenPoint, inv_aspect: f32) {
        if self.dragging {
            let (nx, ny) = next.transfer(|x, y| (x, y));
            let (ox, oy) = self.cursor.transfer(|x, y| (x, y));
            let dx = (nx - ox) / inv_aspect.max(0.25);
            let dy = ny - oy;
            self.camera = self.camera.orbited(-dx * 2.2, -dy * 2.0);
        }
        self.cursor = next;
    }

    pub fn begin_drag(&mut self) {
        self.dragging = true;
    }

    pub fn end_drag(&mut self) {
        self.dragging = false;
    }

    pub fn orbit_by(&mut self, dyaw: f32, dpitch: f32) {
        self.camera = self.camera.orbited(dyaw, dpitch);
    }

    pub fn reset_angles(&mut self) {
        self.camera = self.camera.with_initial_orbit();
    }

    pub fn pan_plane(&mut self, right_steps: f64, fwd_steps: f64) {
        self.camera = self.camera.panned_plane(right_steps, fwd_steps);
    }

    pub fn pan_vertical(&mut self, up_steps: f64) {
        self.camera = self.camera.panned_vertical(up_steps);
    }

    pub fn zoom(&mut self, factor: f64, max_span: f64) {
        self.camera = self.camera.zoomed(factor, max_span);
    }

    pub fn recenter_on(&mut self, world_pt: DVec3) {
        self.camera = self.camera.recentered(world_pt);
    }

    /// Projects an Earth-centered inertial `DVec3` into 3D perspective NDC coordinates `(x, y)`.
    pub fn project(&self, world_pt: DVec3, inv_aspect: f32) -> (f32, f32) {
        self.camera.project(world_pt, inv_aspect)
    }

    /// Projects an Earth-centered inertial `DVec3` into `(ndc_x, ndc_y, perspective_scale)`.
    pub fn project_depth(&self, world_pt: DVec3, inv_aspect: f32) -> (f32, f32, f32) {
        self.camera.project_depth(world_pt, inv_aspect)
    }

    pub const fn canvas_bounds() -> ScreenBounds {
        ScreenBounds::new(-0.92, -0.76, 0.92, 0.74)
    }

    pub const fn mode_button() -> ScreenBounds {
        ScreenBounds::new(-0.90, -0.91, -0.34, -0.80)
    }

    pub const fn zoom_in_button() -> ScreenBounds {
        ScreenBounds::new(-0.30, -0.91, -0.08, -0.80)
    }

    pub const fn zoom_out_button() -> ScreenBounds {
        ScreenBounds::new(-0.05, -0.91, 0.17, -0.80)
    }

    pub const fn ship_button() -> ScreenBounds {
        ScreenBounds::new(0.20, -0.91, 0.52, -0.80)
    }

    pub const fn close_button() -> ScreenBounds {
        ScreenBounds::new(0.55, -0.91, 0.90, -0.80)
    }

    /// Resolves the NDC screen point of a named `BodyId` for clicking or automated UI tests.
    #[cfg(test)]
    pub fn body_screen_point(&self, id: BodyId, atlas: CelestialAtlas, inv_aspect: f32) -> Option<ScreenPoint> {
        if let Some(eph) = atlas.ephemeris() {
            let snap = eph.snapshot_all(0.0).into_iter().find(|s| s.id() == id)?;
            let (sx, sy) = self.project(snap.center(), inv_aspect);
            return Some(ScreenPoint::new(sx, sy));
        }
        atlas.transfer(|_, moon_c, moon_h| match id {
            BodyId::EARTH => {
                let (sx, sy) = self.project(DVec3::ZERO, inv_aspect);
                Some(ScreenPoint::new(sx, sy))
            }
            BodyId::LUNA if moon_h > 0.0 => {
                let (sx, sy) = self.project(moon_c.as_dvec3(), inv_aspect);
                Some(ScreenPoint::new(sx, sy))
            }
            _ => None,
        })
    }

    /// Picks the closest visible celestial cube under `self.cursor` within interactive click tolerance.
    pub fn pick_body(&self, atlas: CelestialAtlas, inv_aspect: f32) -> Option<BodyId> {
        let (cx, cy) = self.cursor.transfer(|x, y| (x, y));
        let span = self.transfer_frame(|_, s| s);
        if let Some(eph) = atlas.ephemeris() {
            let snaps = eph.snapshot_all(0.0);
            let mut best: Option<(f32, BodyId)> = None;
            for s in snaps {
                if s.parent_id() != BodyId::SOL && s.id() != BodyId::SOL && s.orbit_radius() < span * 0.035 {
                    continue;
                }
                let (bx, by) = self.project(s.center(), inv_aspect);
                if !(-0.93..=0.93).contains(&bx) || !(-0.77..=0.75).contains(&by) {
                    continue;
                }
                let d = ((cx - bx) / inv_aspect.max(0.35)).hypot(cy - by);
                let hit_r = if s.id() == BodyId::SOL { 0.065 } else { 0.052 };
                if d <= hit_r && best.map_or(true, |(b, _)| d < b) {
                    best = Some((d, s.id()));
                }
            }
            return best.map(|(_, id)| id);
        }
        atlas.transfer(|_, moon_c, moon_h| {
            for (id, pt) in [(BodyId::EARTH, DVec3::ZERO), (BodyId::LUNA, moon_c.as_dvec3())] {
                if id == BodyId::LUNA && moon_h <= 0.0 {
                    continue;
                }
                let (bx, by) = self.project(pt, inv_aspect);
                if ((cx - bx) / inv_aspect.max(0.35)).hypot(cy - by) <= 0.06 {
                    return Some(id);
                }
            }
            None
        })
    }
}
