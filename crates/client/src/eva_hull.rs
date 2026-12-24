use glam::Vec3;
use world::PlanetaryWorld;

const MAX_EVA_SUBSTEP: f32 = 0.18;
const EVA_BODY_RADIUS: f32 = 0.20;
const EVA_DIAG_RADIUS: f32 = 0.145;
const HANDHOLD_CRAWL_SPEED: f32 = 2.4;
const WALL_LATCH_STANDOFF: f32 = 1.00;

/// Orthonormal EVA body axes (`right`, `fwd`, `up`) derived from an arbitrary gravity or hull normal (`3` fields).
#[derive(Clone, Copy, Debug)]
struct EvaBodyFrame {
    right: Vec3,
    fwd: Vec3,
    up: Vec3,
}

impl EvaBodyFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(right: Vec3, fwd: Vec3, up: Vec3) -> Self {
        Self { right, fwd, up }
    }

    fn aligned(surface_up: Vec3) -> Self {
        let up = if surface_up.length_squared() > 1e-4 {
            surface_up.normalize()
        } else {
            Vec3::Y
        };
        let ref_axis = if up.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let right = up.cross(ref_axis).normalize_or_zero();
        let fwd = right.cross(up).normalize_or_zero();
        Self::new(right, fwd, up)
    }

    fn transfer<R>(self, f: impl FnOnce(Vec3, Vec3, Vec3) -> R) -> R {
        f(self.right, self.fwd, self.up)
    }
}

/// Exterior solid-hull collision guard blocking vacuum EVA penetration through spacecraft hulls while allowing open hatches (`2` fields).
pub(crate) struct EvaHullGuard<'a> {
    surface_up: Vec3,
    world: &'a dyn PlanetaryWorld,
}

impl<'a> EvaHullGuard<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(surface_up: Vec3, world: &'a dyn PlanetaryWorld) -> Self {
        Self { surface_up, world }
    }

    pub(crate) fn blocked_probes(&self, body_center: Vec3) -> u8 {
        let (right, fwd, up) = EvaBodyFrame::aligned(self.surface_up).transfer(|r, f, u| (r, f, u));
        let (r, d) = (EVA_BODY_RADIUS, EVA_DIAG_RADIUS);
        let ring = [
            Vec3::ZERO,
            right * r,
            -right * r,
            fwd * r,
            -fwd * r,
            (right + fwd) * d,
            (right - fwd) * d,
            (-right + fwd) * d,
            (-right - fwd) * d,
        ];
        let mut hits = 0u8;
        for h in [0.92f32, 0.78, 0.40, 0.0, -0.50, -0.94] {
            let spine = body_center + up * h;
            for offset in ring {
                if self.world.opaque_at(spine + offset) {
                    hits = hits.saturating_add(1);
                }
            }
        }
        hits
    }

    pub(crate) fn step_clear(&self, origin: Vec3, delta: Vec3, velocity: Vec3) -> (Vec3, Vec3) {
        let dist = delta.length();
        if dist <= 1e-6 {
            return (origin, velocity);
        }
        let steps = ((dist / MAX_EVA_SUBSTEP).ceil() as usize).clamp(1, 24);
        let inc = delta / (steps as f32);
        let mut cur = origin;
        let mut vel = velocity;
        for _ in 0..steps {
            let base_hits = self.blocked_probes(cur);
            let full = cur + inc;
            let full_hits = self.blocked_probes(full);
            if full_hits == 0 || full_hits < base_hits {
                cur = full;
                continue;
            }
            let mut moved = cur;
            let mut moved_hits = base_hits;
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                let comp = inc.dot(axis);
                if comp.abs() <= 1e-6 {
                    continue;
                }
                let cand = moved + axis * comp;
                let cand_hits = self.blocked_probes(cand);
                if cand_hits == 0 || cand_hits < moved_hits {
                    moved = cand;
                    moved_hits = cand_hits;
                } else if vel.dot(axis) * comp > 0.0 {
                    vel -= axis * vel.dot(axis);
                }
            }
            if moved == cur {
                break;
            }
            cur = moved;
        }
        (cur, vel)
    }
}

/// Polymorphic exterior `0 g` EVA hull-contact regime resolved from solid voxel probes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum EvaContact {
    /// Drifting in open space beyond arm's reach of any solid hull (zero self-propulsion).
    FreeDrift,
    /// Within gloved arm's reach of a solid hull surface (hand-over-hand crawl and Space push-off).
    Handhold { away_normal: Vec3, surface_vel: Vec3 },
    /// Magnetic boot soles locked onto a solid hull surface (surface walking and Space kick-off).
    MagLatched { hull_normal: Vec3, surface_vel: Vec3, standoff_target: Vec3 },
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
        for h in [-0.98f32, -1.08, -1.22] {
            let sole = position + up * h;
            for offset in [Vec3::ZERO, right * 0.18, -right * 0.18, fwd * 0.18, -fwd * 0.18] {
                let pt = sole + offset;
                if self.world.opaque_at(pt) {
                    let surface_vel = self.world.hull_velocity_at(pt).unwrap_or(Vec3::ZERO);
                    return Some(EvaContact::MagLatched {
                        hull_normal: up,
                        surface_vel,
                        standoff_target: position,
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
                    if EvaHullGuard::new(hull_normal, self.world).blocked_probes(standoff) == 0 {
                        let surface_vel = self.world.hull_velocity_at(pt).unwrap_or(Vec3::ZERO);
                        return Some(EvaContact::MagLatched {
                            hull_normal,
                            surface_vel,
                            standoff_target: standoff,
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
