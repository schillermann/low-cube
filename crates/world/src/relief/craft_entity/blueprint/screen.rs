use glam::Vec3;
use crate::block::{GridCell, WedgeHeading};
use super::super::pose::CraftPose;
use super::mount::OpticMount;
use super::CraftBlueprint;

const WALL_STEP: f32 = 0.5;
const SCREEN_INSET: f32 = 0.025;
const SCREEN_OUTWARD_OFFSET: f32 = -0.025;

/// Immutable 3D world-space cockpit flatscreen quad mounted on a spacecraft bulkhead (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CockpitScreen {
    origin: Vec3,
    right_span: Vec3,
    up_span: Vec3,
    aspect: f32,
}

impl CockpitScreen {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: Vec3, right_span: Vec3, up_span: Vec3, aspect: f32) -> Self {
        Self { origin, right_span, up_span, aspect }
    }

    /// Four world-space corners in `[bottom_left, bottom_right, top_right, top_left]` order.
    pub fn corners(self) -> [Vec3; 4] {
        let bl = self.origin;
        let br = bl + self.right_span;
        let tr = br + self.up_span;
        let tl = bl + self.up_span;
        [bl, br, tr, tl]
    }

    pub const fn aspect(self) -> f32 {
        self.aspect
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        Self::new(self.origin + delta, self.right_span, self.up_span, self.aspect)
    }

    pub fn width(self) -> f32 {
        self.right_span.length()
    }

    pub fn height(self) -> f32 {
        self.up_span.length()
    }

    pub fn inward_normal(self) -> Vec3 {
        self.right_span.cross(self.up_span).normalize_or_zero()
    }

    pub fn center(self) -> Vec3 {
        self.origin + self.right_span * 0.5 + self.up_span * 0.5
    }

    pub fn right_axis(self) -> Vec3 {
        self.right_span.normalize_or_zero()
    }

    pub fn up_axis(self) -> Vec3 {
        self.up_span.normalize_or_zero()
    }

    /// Computes ray distance `t` in `[0.05, max_dist]` when `(eye, dir)` strikes the front face of this flatscreen.
    pub fn strike_distance(self, eye: Vec3, dir: Vec3, max_dist: f32) -> Option<f32> {
        let normal = self.inward_normal();
        let denom = dir.dot(normal);
        if denom >= -1e-4 {
            return None;
        }
        let t = (self.origin - eye).dot(normal) / denom;
        if t < 0.05 || t > max_dist {
            return None;
        }
        let rel = (eye + dir * t) - self.origin;
        let u = rel.dot(self.right_span) / self.right_span.length_squared().max(1e-6);
        let v = rel.dot(self.up_span) / self.up_span.length_squared().max(1e-6);
        ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some(t)
    }

    /// Tests whether a sight ray `(eye, dir)` within `max_dist` strikes the flatscreen surface from the front.
    pub fn ray_hits(self, eye: Vec3, dir: Vec3, max_dist: f32) -> bool {
        self.strike_distance(eye, dir, max_dist).is_some()
    }
}

/// Collaborator deriving the wall-to-wall cockpit flatscreen quad above a spacecraft's `FlightConsole` (`1` field).
pub struct BlueprintScreen<'a> {
    blueprint: &'a CraftBlueprint,
}

impl<'a> BlueprintScreen<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(blueprint: &'a CraftBlueprint) -> Self {
        Self { blueprint }
    }

    pub fn resolve_feed(&self, pose: CraftPose) -> Option<(CockpitScreen, (Vec3, Vec3, Vec3))> {
        let screen = self.resolve(pose)?;
        let mut views = Vec::new();
        self.blueprint.push_camera_views(pose, &mut views);
        let nose = views
            .into_iter()
            .find(|v| matches!(v.transfer(|_, _, _, m| m), OpticMount::RocketNose))?;
        Some((screen, nose.transfer(|eye, fwd, up, _| (eye, fwd, up))))
    }

    pub fn resolve(&self, pose: CraftPose) -> Option<CockpitScreen> {
        let bp = self.blueprint;
        if !bp.spacefaring() || !bp.camera_equipped() {
            return None;
        }
        let console = bp.parts().iter().find(|p| p.flight_console())?;
        let ((cx, cy), c_floor, heading) = console.seat_slot();
        let (east_west, c_slot) = match heading {
            WedgeHeading::East | WedgeHeading::West => (true, cy),
            WedgeHeading::North | WedgeHeading::South => (false, cx),
        };

        let mut cells: Vec<(i32, i32)> = Vec::new();
        for part in bp.parts() {
            let ((ox, oy), p_floor, p_heading) = part.seat_slot();
            if p_heading != heading || p_floor < c_floor - 0.05 {
                continue;
            }
            let same_wall = if east_west { ox == cx } else { oy == cy };
            if !same_wall {
                continue;
            }
            let h_slot = if east_west { oy } else { ox };
            let v_layer = ((p_floor - c_floor) / WALL_STEP).round() as i32;
            if v_layer >= 0 {
                cells.push((h_slot, v_layer));
            }
        }
        if !cells.contains(&(c_slot, 0)) {
            return None;
        }

        let mut h_min = c_slot;
        while cells.contains(&(h_min - 1, 0)) {
            h_min -= 1;
        }
        let mut h_max = c_slot;
        while cells.contains(&(h_max + 1, 0)) {
            h_max += 1;
        }
        let mut v_max = 0;
        while (h_min..=h_max).all(|h| cells.contains(&(h, v_max + 1))) {
            v_max += 1;
        }
        if h_max <= h_min || v_max < 1 {
            return None;
        }

        let car_frame = pose.surface_frame();
        let shift = pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let lift = bp.wheel_ground_lift();
        let up = car_frame.normal().normalize_or_zero();
        let outward = heading.forward_vector(&car_frame).normalize_or_zero();
        let right = outward.cross(up).normalize_or_zero();

        let (cell_a, cell_b) = if east_west {
            (GridCell::new(cx, h_min), GridCell::new(cx, h_max))
        } else {
            (GridCell::new(h_min, cy), GridCell::new(h_max, cy))
        };
        let (ua, va) = cell_a.center();
        let (ub, vb) = cell_b.center();
        let wall_base = car_frame.point_at((ua + ub) * 0.5, (va + vb) * 0.5, 0.0)
            + outward * SCREEN_OUTWARD_OFFSET;

        let half_w = ((h_max - h_min + 1) as f32) * (WALL_STEP * 0.5) - SCREEN_INSET;
        let width = (half_w * 2.0).max(0.10);
        let wall_lo = c_floor + lift + SCREEN_INSET;
        let wall_hi = c_floor + ((v_max + 1) as f32) * WALL_STEP + lift - SCREEN_INSET;
        let wall_height = (wall_hi - wall_lo).max(0.10);
        let height = (width / 1.58).min(wall_height);
        let z_lo = wall_lo + (wall_height - height) * 0.48;

        let origin = shift + wall_base - right * half_w + up * z_lo;
        let feed_aspect = (width * 0.97) / (height * 0.952);
        Some(CockpitScreen::new(origin, right * width, up * height, feed_aspect))
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::McrnDartBlueprint;
    use super::super::super::super::vehicle_assembly::VehicleAxes;
    use super::super::super::pose::CraftPose;
    use super::BlueprintScreen;

    #[test]
    fn mcrn_dart_cockpit_screen_spans_entire_east_bulkhead_above_console() {
        let bp = McrnDartBlueprint::new().craft();
        let pose = CraftPose::parked(Vec3::ZERO, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::X);
        let screen = BlueprintScreen::new(&bp).resolve(pose).expect("MCRN DART must expose a cockpit flatscreen");
        assert!((screen.width() - 1.45).abs() < 0.02, "expected ~1.45m width, got {}", screen.width());
        assert!((screen.height() - 0.92).abs() < 0.03, "expected ~0.92m landscape height, got {}", screen.height());
        assert!(screen.width() > screen.height() * 1.4, "flatscreen must be landscape");
        let outward = Vec3::X;
        assert!(
            screen.inward_normal().dot(-outward) > 0.99,
            "flatscreen normal {:?} must face inward toward CrashCouch",
            screen.inward_normal()
        );
    }
}
