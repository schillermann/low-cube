mod horizon;
mod mag_boots;
mod survey;

use glam::Vec3;
use world::VesselPhysics;

pub(crate) use self::horizon::ClearHorizon;
pub(crate) use self::mag_boots::MagBootLock;
pub(crate) use self::survey::{EvaContact, EvaHullSurvey, HandholdStride};

const MAX_EVA_SUBSTEP: f32 = 0.18;
const MAX_DEPENETRATE_STEP: f32 = 0.08;
const BODY_CAPSULE_RADIUS: f32 = 0.21;
const CAPSULE_BOTTOM_OFFSET: f32 = 0.73; // 0.73 + 0.21 = 0.94 m boot sole
const CAPSULE_TOP_OFFSET: f32 = 0.71;    // 0.71 + 0.21 = 0.92 m helmet crown

/// Continuous substepped capsule depenetration and normal-sliding sweep shared by EVA and cabin walls (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CapsuleSweep {
    max_substep: f32,
    max_depenetrate: f32,
    max_steps: usize,
}

impl CapsuleSweep {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(max_substep: f32, max_depenetrate: f32, max_steps: usize) -> Self {
        Self { max_substep, max_depenetrate, max_steps }
    }

    pub(crate) const fn eva() -> Self {
        Self::new(MAX_EVA_SUBSTEP, MAX_DEPENETRATE_STEP, 24)
    }

    pub(crate) const fn cabin() -> Self {
        Self::new(MAX_EVA_SUBSTEP, MAX_DEPENETRATE_STEP, 8)
    }

    pub(crate) fn slide(
        self,
        origin: Vec3,
        delta: Vec3,
        velocity: Vec3,
        overlap: impl Fn(Vec3) -> Vec3,
    ) -> (Vec3, Vec3) {
        let mut cur = origin;
        let mut vel = velocity;
        let initial = overlap(cur);
        if initial.length_squared() > 1e-8 {
            cur += initial.clamp_length_max(self.max_depenetrate);
        }
        let dist = delta.length();
        if dist <= 1e-6 {
            return (cur, vel);
        }
        let steps = ((dist / self.max_substep).ceil() as usize).clamp(1, self.max_steps);
        let inc = delta / (steps as f32);
        for _ in 0..steps {
            cur += inc;
            let push = overlap(cur);
            if push.length_squared() > 1e-10 {
                cur += push;
                let normal = push.normalize();
                let inward = vel.dot(normal);
                if inward < 0.0 {
                    vel -= normal * inward;
                }
            }
        }
        (cur, vel)
    }
}

/// Orthonormal EVA body axes (`right`, `fwd`, `up`) derived from an arbitrary gravity or hull normal (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct EvaBodyFrame {
    right: Vec3,
    fwd: Vec3,
    up: Vec3,
}

impl EvaBodyFrame {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(right: Vec3, fwd: Vec3, up: Vec3) -> Self {
        Self { right, fwd, up }
    }

    pub(super) fn aligned(surface_up: Vec3) -> Self {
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

    pub(super) fn transfer<R>(self, f: impl FnOnce(Vec3, Vec3, Vec3) -> R) -> R {
        f(self.right, self.fwd, self.up)
    }
}

/// Continuous capsule-vs-AABB spacecraft hull collision guard with exact normal sliding and depenetration (`2` fields).
pub(crate) struct EvaHullGuard<'a> {
    surface_up: Vec3,
    physics: &'a dyn VesselPhysics,
}

impl<'a> EvaHullGuard<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(surface_up: Vec3, physics: &'a dyn VesselPhysics) -> Self {
        Self { surface_up, physics }
    }

    fn capsule_endpoints(&self, body_center: Vec3) -> (Vec3, Vec3) {
        let up = if self.surface_up.length_squared() > 1e-4 {
            self.surface_up.normalize()
        } else {
            Vec3::Y
        };
        (body_center - up * CAPSULE_BOTTOM_OFFSET, body_center + up * CAPSULE_TOP_OFFSET)
    }

    /// Exact minimum push-out vector separating the body capsule from all solid spacecraft hulls (`Vec3::ZERO` when clear).
    pub(crate) fn overlap_push(&self, body_center: Vec3) -> Vec3 {
        let (a, b) = self.capsule_endpoints(body_center);
        self.physics.resolve_hull_capsule(a, b, BODY_CAPSULE_RADIUS)
    }

    pub(crate) fn clear_at(&self, body_center: Vec3) -> bool {
        self.overlap_push(body_center).length_squared() <= 1e-8
    }

    /// Immediately extracts an overlapping EVA body to the exact clear surface outside solid hull.
    pub(crate) fn extract_clear(&self, origin: Vec3) -> Vec3 {
        origin + self.overlap_push(origin)
    }

    pub(crate) fn step_clear(&self, origin: Vec3, delta: Vec3, velocity: Vec3) -> (Vec3, Vec3) {
        CapsuleSweep::eva().slide(origin, delta, velocity, |p| self.overlap_push(p))
    }

    /// Steps along a Mag-Boot surface and automatically climbs 1-block (`<= 0.55 m`) hull ledges without Space kick-off.
    pub(crate) fn step_mag_clear(
        &self,
        origin: Vec3,
        delta: Vec3,
        velocity: Vec3,
    ) -> (Vec3, Vec3) {
        let (flat_pos, flat_vel) = self.step_clear(origin, delta, velocity);
        let up = if self.surface_up.length_squared() > 1e-4 {
            self.surface_up.normalize()
        } else {
            return (flat_pos, flat_vel);
        };
        let tangent_req = delta - up * delta.dot(up);
        let req_len = tangent_req.length();
        if req_len <= 1e-4 {
            return (flat_pos, flat_vel);
        }
        let flat_disp = flat_pos - origin;
        let flat_tangent = (flat_disp - up * flat_disp.dot(up)).length();
        if flat_tangent >= req_len * 0.65 {
            return (flat_pos, flat_vel);
        }
        let lifted = origin + up * 0.56;
        if !self.clear_at(lifted) {
            return (flat_pos, flat_vel);
        }
        let (stepped_pos, stepped_vel) = self.step_clear(lifted, tangent_req, velocity);
        let step_disp = stepped_pos - lifted;
        let step_tangent = (step_disp - up * step_disp.dot(up)).length();
        if step_tangent > flat_tangent + 1e-3 {
            (stepped_pos, stepped_vel)
        } else {
            (flat_pos, flat_vel)
        }
    }
}
