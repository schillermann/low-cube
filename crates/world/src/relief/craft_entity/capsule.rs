use glam::Vec3;
use super::blueprint::CraftBlueprint;

/// Axis-aligned solid box inside a spacecraft's ship-local coordinate frame (`2` fields).
#[derive(Clone, Copy, Debug)]
struct SolidBox {
    min: Vec3,
    max: Vec3,
}

impl SolidBox {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    fn face_escape(self, p: Vec3, capsule_center: Vec3, radius: f32) -> Vec3 {
        let box_center = (self.min + self.max) * 0.5;
        let faces = [
            if capsule_center.x <= box_center.x {
                (p.x - self.min.x, Vec3::NEG_X)
            } else {
                (self.max.x - p.x, Vec3::X)
            },
            if capsule_center.y <= box_center.y {
                (p.y - self.min.y, Vec3::NEG_Y)
            } else {
                (self.max.y - p.y, Vec3::Y)
            },
            if capsule_center.z <= box_center.z {
                (p.z - self.min.z, Vec3::NEG_Z)
            } else {
                (self.max.z - p.z, Vec3::Z)
            },
        ];
        let mut best = faces[0];
        for face in &faces[1..] {
            if face.0 < best.0 {
                best = *face;
            }
        }
        let outward = capsule_center - capsule_center.clamp(self.min, self.max);
        if outward.length_squared() > 1e-6 {
            let (ax, ay, az) = (outward.x.abs(), outward.y.abs(), outward.z.abs());
            let dom = if ay >= ax && ay >= az { 1 } else if ax >= az { 0 } else { 2 };
            if faces[dom].0 <= best.0 + 0.08 {
                best = faces[dom];
            }
        }
        best.1 * (best.0.max(0.0) + radius)
    }

    fn segment_midpoint_inside(self, a: Vec3, ab: Vec3) -> Option<Vec3> {
        let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
        for axis in 0..3 {
            let (o, d, lo, hi) = (a[axis], ab[axis], self.min[axis], self.max[axis]);
            if d.abs() < 1e-8 {
                if o < lo || o > hi {
                    return None;
                }
            } else {
                let inv = 1.0 / d;
                let (s0, s1) = ((lo - o) * inv, (hi - o) * inv);
                t0 = t0.max(s0.min(s1));
                t1 = t1.min(s0.max(s1));
                if t0 > t1 {
                    return None;
                }
            }
        }
        Some(a + ab * (0.5 * (t0 + t1)))
    }

    fn closest_segment_t(self, a: Vec3, ab: Vec3) -> f32 {
        let mut best_t = 0.0_f32;
        let mut best_sq = f32::INFINITY;
        for t in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
            let p = a + ab * t;
            let sq = (p - p.clamp(self.min, self.max)).length_squared();
            if sq < best_sq {
                best_sq = sq;
                best_t = t;
            }
        }
        let ab_sq = ab.length_squared();
        if ab_sq > 1e-10 {
            for _ in 0..3 {
                let p = a + ab * best_t;
                let q = p.clamp(self.min, self.max);
                best_t = ((q - a).dot(ab) / ab_sq).clamp(0.0, 1.0);
            }
        }
        best_t
    }

    /// Computes exact minimum translation vector separating capsule `(a, b, radius)` from this solid box.
    fn push_out_capsule(self, a: Vec3, b: Vec3, radius: f32) -> Option<Vec3> {
        let cap_min = a.min(b) - Vec3::splat(radius);
        let cap_max = a.max(b) + Vec3::splat(radius);
        if cap_max.x <= self.min.x
            || cap_min.x >= self.max.x
            || cap_max.y <= self.min.y
            || cap_min.y >= self.max.y
            || cap_max.z <= self.min.z
            || cap_min.z >= self.max.z
        {
            return None;
        }
        let ab = b - a;
        let center = (a + b) * 0.5;
        if let Some(mid) = self.segment_midpoint_inside(a, ab) {
            return Some(self.face_escape(mid, center, radius));
        }
        let p = a + ab * self.closest_segment_t(a, ab);
        let delta = p - p.clamp(self.min, self.max);
        let dist_sq = delta.length_squared();
        if dist_sq >= radius * radius {
            return None;
        }
        if dist_sq > 1e-10 {
            let dist = dist_sq.sqrt();
            Some(delta * ((radius - dist) / dist))
        } else {
            Some(self.face_escape(p, center, radius))
        }
    }
}

/// Ship-local continuous body capsule resolved against exact solid hull boxes via 6-pass relaxation (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(crate) struct HullCapsule {
    a: Vec3,
    b: Vec3,
    radius: f32,
}

impl HullCapsule {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(a: Vec3, b: Vec3, radius: f32) -> Self {
        Self { a, b, radius }
    }

    /// Resolves this capsule against all solid blocks and hatch frames in `blueprint`, returning cumulative ship-local push-out.
    pub(crate) fn resolve_blueprint(self, blueprint: &CraftBlueprint) -> Vec3 {
        if blueprint.parts().is_empty() || self.radius <= 0.0 {
            return Vec3::ZERO;
        }
        let spatial = blueprint.spatial();
        let pad = Vec3::splat(self.radius + 0.5);
        if !spatial.overlaps_box(self.a.min(self.b) - pad, self.a.max(self.b) + pad) {
            return Vec3::ZERO;
        }
        let lift = blueprint.wheel_ground_lift();
        let (mut a, mut b) = (self.a, self.b);
        let mut total = Vec3::ZERO;
        for _ in 0..6 {
            let min_p = a.min(b) - pad;
            let max_p = a.max(b) + pad;
            let u0 = crate::block::GridCell::at_planar(min_p.x + 0.25, min_p.z + 0.25)
                .feed_coordinates(|cu, _| cu) - 1;
            let v0 = crate::block::GridCell::at_planar(min_p.x + 0.25, min_p.z + 0.25)
                .feed_coordinates(|_, cv| cv) - 1;
            let u1 = crate::block::GridCell::at_planar(max_p.x + 0.25, max_p.z + 0.25)
                .feed_coordinates(|cu, _| cu) + 1;
            let v1 = crate::block::GridCell::at_planar(max_p.x + 0.25, max_p.z + 0.25)
                .feed_coordinates(|_, cv| cv) + 1;
            let mut deepest = Vec3::ZERO;
            let mut deepest_sq = 0.0_f32;
            spatial.visit_region(blueprint.parts(), (u0, u1), (v0, v1), |part| {
                super::super::PartFootprint::new(part).visit_solid_boxes(lift, &mut |min, max| {
                    if let Some(push) = SolidBox::new(min, max).push_out_capsule(a, b, self.radius) {
                        let sq = push.length_squared();
                        if sq > deepest_sq {
                            deepest_sq = sq;
                            deepest = push;
                        }
                    }
                });
                false
            });
            if deepest_sq <= 1e-10 {
                break;
            }
            a += deepest;
            b += deepest;
            total += deepest;
        }
        total
    }
}
