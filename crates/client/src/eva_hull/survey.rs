use glam::Vec3;
use world::PlanetaryWorld;
use super::{EvaBodyFrame, EvaHullGuard};

const HANDHOLD_CRAWL_SPEED: f32 = 2.4;
const WALL_LATCH_STANDOFF: f32 = 1.00;

/// Polymorphic exterior `0 g` EVA hull-contact regime resolved from solid voxel probes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum EvaContact {
    /// Drifting in open space beyond arm's reach of any solid hull (zero self-propulsion).
    FreeDrift,
    /// Within gloved arm's reach of a solid hull surface (hand-over-hand crawl and Space push-off).
    Handhold { away_normal: Vec3, surface_vel: Vec3 },
    /// Magnetic boot surface within capture (`<= 1.45 m`) or sole-lock (`<= 0.09 m`) reach.
    MagSurface { hull_normal: Vec3, surface_vel: Vec3, standoff_target: Vec3, clearance: f32 },
}

/// Read-only solid-voxel survey classifying exterior `0 g` Mag-Boot latch vs. gloved handhold vs. free drift (`2` fields).
pub(crate) struct EvaHullSurvey<'a> {
    surface_up: Vec3,
    world: &'a dyn PlanetaryWorld,
}

impl<'a> EvaHullSurvey<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(surface_up: Vec3, world: &'a dyn PlanetaryWorld) -> Self {
        Self { surface_up, world }
    }

    pub(crate) fn contact(&self, position: Vec3, mag_boots_armed: bool) -> EvaContact {
        let (right, fwd, up) = EvaBodyFrame::aligned(self.surface_up).transfer(|r, f, u| (r, f, u));
        if mag_boots_armed {
            if let Some(latched) = self.probe_boot_latch(position, right, fwd, up) {
                return latched;
            }
        }
        self.probe_handhold(position, right, fwd, up)
    }

    fn probe_boot_latch(&self, position: Vec3, right: Vec3, fwd: Vec3, up: Vec3) -> Option<EvaContact> {
        for h in [-0.98f32, -1.04, -1.20, -1.45, -1.75, -2.05, -2.38] {
            let sole = position + up * h;
            for offset in [Vec3::ZERO, right * 0.18, -right * 0.18, fwd * 0.18, -fwd * 0.18] {
                let pt = sole + offset;
                if self.world.opaque_at(pt) {
                    let surface_vel = self.world.hull_velocity_at(pt).unwrap_or(Vec3::ZERO);
                    return Some(EvaContact::MagSurface {
                        hull_normal: up,
                        surface_vel,
                        standoff_target: position,
                        clearance: (-h - 0.95).max(0.0),
                    });
                }
            }
        }
        for dir in [right, -right, fwd, -fwd, up] {
            for h in [-0.35f32, -0.85] {
                let anchor = position + up * h;
                for dist in [0.32f32, 0.54] {
                    let pt = anchor + dir * dist;
                    if !self.world.opaque_at(pt) {
                        continue;
                    }
                    let hull_normal = -dir;
                    let depth = (pt - position).dot(hull_normal);
                    let standoff = position + hull_normal * (depth + WALL_LATCH_STANDOFF);
                    if EvaHullGuard::new(hull_normal, self.world).clear_at(standoff) {
                        let surface_vel = self.world.hull_velocity_at(pt).unwrap_or(Vec3::ZERO);
                        return Some(EvaContact::MagSurface {
                            hull_normal,
                            surface_vel,
                            standoff_target: standoff,
                            clearance: 0.0,
                        });
                    }
                }
            }
        }
        None
    }

    fn probe_handhold(&self, position: Vec3, right: Vec3, fwd: Vec3, up: Vec3) -> EvaContact {
        let diag_a = (right + fwd).normalize();
        let diag_b = (right - fwd).normalize();
        let dirs = [
            right, -right, fwd, -fwd, up, -up,
            diag_a, -diag_a, diag_b, -diag_b,
        ];
        let mut away_acc = Vec3::ZERO;
        let mut nearest_sq = f32::INFINITY;
        let mut surface_vel = Vec3::ZERO;
        for h in [0.0f32, -0.45, -0.95] {
            let anchor = position + up * h;
            for dir in dirs {
                for dist in [0.38f32, 0.68, 0.95] {
                    let pt = anchor + dir * dist;
                    if self.world.opaque_at(pt) {
                        away_acc -= dir;
                        let d_sq = dist * dist;
                        if d_sq < nearest_sq {
                            nearest_sq = d_sq;
                            surface_vel = self.world.hull_velocity_at(pt).unwrap_or(Vec3::ZERO);
                        }
                        break;
                    }
                }
            }
        }
        if nearest_sq.is_finite() {
            let away_normal = if away_acc.length_squared() > 1e-4 {
                away_acc.normalize()
            } else {
                up
            };
            EvaContact::Handhold { away_normal, surface_vel }
        } else {
            EvaContact::FreeDrift
        }
    }
}

/// Gaze-aligned 3D handrail crawler projecting horizontal WASD stride onto the astronaut's 3D look direction (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct HandholdStride {
    up: Vec3,
    gaze: Vec3,
}

impl HandholdStride {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(up: Vec3, gaze: Vec3) -> Self {
        Self { up, gaze }
    }

    /// Computes controlled hand-over-hand velocity along the hull without unintentionally detaching outward.
    pub(crate) fn crawl_along(&self, stride: Vec3, away_normal: Vec3, dt: f32) -> Vec3 {
        if dt <= 1e-6 || stride.length_squared() <= 1e-10 {
            return Vec3::ZERO;
        }
        let raw_v = stride / dt;
        let horiz_fwd = (self.gaze - self.up * self.gaze.dot(self.up)).normalize_or_zero();
        let directed = if horiz_fwd.length_squared() > 1e-4 && self.gaze.length_squared() > 1e-4 {
            let fwd_mag = raw_v.dot(horiz_fwd);
            let lateral = raw_v - horiz_fwd * fwd_mag;
            self.gaze.normalize() * fwd_mag + lateral
        } else {
            raw_v
        };
        let outward = directed.dot(away_normal).max(0.0);
        let tangential = directed - away_normal * outward;
        tangential.clamp_length_max(HANDHOLD_CRAWL_SPEED)
    }

    /// Computes crisp push-off velocity (`Abstoßen`) away from the hull, slightly steered toward outward gaze.
    pub(crate) fn push_off(&self, away_normal: Vec3, speed: f32) -> Vec3 {
        let gaze_out = if self.gaze.length_squared() > 1e-4 && self.gaze.dot(away_normal) > 0.2 {
            (away_normal * 0.72 + self.gaze.normalize() * 0.28).normalize()
        } else {
            away_normal
        };
        gaze_out * speed
    }
}
