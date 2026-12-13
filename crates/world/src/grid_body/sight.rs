use glam::Vec3;
use crate::block::{BlockMedium, GridCell};
use crate::frame::SurfaceFrame;
use crate::relief::MoldedStructure;
use crate::relief::{
    AimedFace, BlueprintScreen, CockpitScreen, PerchedOptic, ReliefElevation, SurfaceSightRay,
    VehicleAssembly,
};
use super::GridBody;

const LOCAL_RAY_STEP: f32 = 0.03;

/// Focused world-space contract for any 3D spatial body resolving sight-ray strikes in its own local frame.
pub trait SightBody {
    fn strike(&self, ray: SurfaceSightRay, reach: f32) -> Option<(f32, AimedFace)>;
    fn solid_at(&self, world_point: Vec3) -> bool;
}

/// Concrete `SightBody` resolving rays directly inside a `GridBody`'s continuous local frame (`1` field).
pub struct PosedGridBody<'a> {
    body: &'a GridBody,
}

impl<'a> PosedGridBody<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(body: &'a GridBody) -> Self {
        Self { body }
    }

    fn face_for_hit(&self, hit_world: Vec3, prev_world: Vec3, medium: BlockMedium) -> AimedFace {
        let pose = self.body.pose();
        let model = pose.model_matrix();
        let (t, b, n) = (
            model.x_axis.truncate().normalize_or_zero(),
            model.z_axis.truncate().normalize_or_zero(),
            model.y_axis.truncate().normalize_or_zero(),
        );
        let step = (prev_world - hit_world).normalize_or_zero();
        let (dt, db, dn) = (step.dot(t), step.dot(b), step.dot(n));
        let (normal, axes) = if dn.abs() >= dt.abs() && dn.abs() >= db.abs() {
            (if dn >= 0.0 { n } else { -n }, (t, b))
        } else if dt.abs() >= db.abs() {
            (if dt >= 0.0 { t } else { -t }, (b, n))
        } else {
            (if db >= 0.0 { b } else { -b }, (t, n))
        };
        let local = pose.local_point_of(hit_world);
        let (cu, cv) = GridCell::at_planar(local.x + 0.25, local.z + 0.25).feed_coordinates(|gu, gv| (gu, gv));
        let (uc, vc) = GridCell::new(cu, cv).center();
        let lift = self.body.blueprint().wheel_ground_lift();
        let layer_floor = ((local.y - lift) / GridCell::SPAN).floor() * GridCell::SPAN + lift;
        let center_local = Vec3::new(uc - 0.25, layer_floor + GridCell::SPAN * 0.5, vc - 0.25);
        let center = pose.world_point_at(center_local) + normal * AimedFace::HALF_SPAN;
        AimedFace::new(center, normal, axes, medium)
    }
}

impl SightBody for PosedGridBody<'_> {
    fn strike(&self, ray: SurfaceSightRay, reach: f32) -> Option<(f32, AimedFace)> {
        let hull = self.body.posed_hull();
        let steps = ((reach / LOCAL_RAY_STEP).ceil() as i32).max(1);
        let mut prev = ray.sample_point(0.0);
        for idx in 1..=steps {
            let t = (idx as f32) * LOCAL_RAY_STEP;
            if t > reach {
                break;
            }
            let pt = ray.sample_point(t);
            let local = self.body.pose().local_point_of(pt);
            let (cu, cv) = GridCell::at_planar(local.x + 0.25, local.z + 0.25).feed_coordinates(|gu, gv| (gu, gv));
            if self.body.structure().present_at(cu, cv) {
                if let Some(med) = hull.medium_at_world(pt) {
                    return Some((t, self.face_for_hit(pt, prev, med)));
                }
            }
            prev = pt;
        }
        None
    }

    fn solid_at(&self, world_point: Vec3) -> bool {
        let local = self.body.pose().local_point_of(world_point);
        let (cu, cv) = GridCell::at_planar(local.x + 0.25, local.z + 0.25).feed_coordinates(|gu, gv| (gu, gv));
        self.body.structure().present_at(cu, cv) && self.body.posed_hull().medium_at_world(world_point).is_some()
    }
}

/// Yegor `SightBody` decorator layering a cockpit flatscreen strike surface over a spacecraft hull (`2` fields).
pub struct FlatscreenBody<B> {
    origin: B,
    screen: CockpitScreen,
}

impl<B> FlatscreenBody<B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: B, screen: CockpitScreen) -> Self {
        Self { origin, screen }
    }
}

impl<B: SightBody> SightBody for FlatscreenBody<B> {
    fn strike(&self, ray: SurfaceSightRay, reach: f32) -> Option<(f32, AimedFace)> {
        let inner = self.origin.strike(ray, reach);
        let eye = ray.sample_point(0.0);
        let dir = (ray.sample_point(1.0) - eye).normalize_or_zero();
        let Some(t_screen) = self.screen.strike_distance(eye, dir, reach) else {
            return inner;
        };
        let screen_face = AimedFace::new(
            eye + dir * t_screen,
            self.screen.inward_normal(),
            (self.screen.right_axis(), self.screen.up_axis()),
            BlockMedium::FlightConsole,
        );
        match inner {
            Some((t_in, _)) if t_in < t_screen - 0.01 => inner,
            _ => Some((t_screen, screen_face)),
        }
    }

    fn solid_at(&self, world_point: Vec3) -> bool {
        self.origin.solid_at(world_point)
    }
}

/// Yegor `SightBody` decorator selecting the nearer ray strike and union solidity of two bodies (`2` fields).
pub struct NearestSight<A, B> {
    first: A,
    second: B,
}

impl<A, B> NearestSight<A, B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(first: A, second: B) -> Self {
        Self { first, second }
    }
}

impl<A: SightBody, B: SightBody> SightBody for NearestSight<A, B> {
    fn strike(&self, ray: SurfaceSightRay, reach: f32) -> Option<(f32, AimedFace)> {
        match (self.first.strike(ray, reach), self.second.strike(ray, reach)) {
            (Some((ta, fa)), Some((tb, fb))) => Some(if ta <= tb { (ta, fa) } else { (tb, fb) }),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    fn solid_at(&self, world_point: Vec3) -> bool {
        self.first.solid_at(world_point) || self.second.solid_at(world_point)
    }
}

/// Composite `SightBody` resolving continuous local-frame strikes across all settled `GridBody` craft (`1` field).
pub struct FleetSight<'a> {
    bodies: &'a [GridBody],
}

impl<'a> FleetSight<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(bodies: &'a [GridBody]) -> Self {
        Self { bodies }
    }

    /// Resolves a continuous local-frame seat perch on the nearest struck `GridBody` without planet-grid snapping.
    pub fn perch_along(&self, ray: SurfaceSightRay, reach: f32) -> Option<VehicleAssembly> {
        let mut best: Option<(f32, &GridBody, Vec3)> = None;
        for body in self.bodies {
            if let Some((t, _)) = PosedGridBody::new(body).strike(ray, reach) {
                if best.is_none_or(|(bt, _, _)| t < bt) {
                    best = Some((t, body, ray.sample_point(t)));
                }
            }
        }
        let (_, body, hit_world) = best?;
        let seat = body.posed_hull().perch_at(hit_world)?;
        let optic = BlueprintScreen::new(body.blueprint())
            .resolve_feed(body.pose())
            .map_or(PerchedOptic::Absent, |(s, r)| PerchedOptic::Mounted(s, r));
        Some(seat.with_perched_optic(optic))
    }
}

impl SightBody for FleetSight<'_> {
    fn strike(&self, ray: SurfaceSightRay, reach: f32) -> Option<(f32, AimedFace)> {
        let mut nearest: Option<(f32, AimedFace)> = None;
        for body in self.bodies {
            let hull = PosedGridBody::new(body);
            let candidate = match BlueprintScreen::new(body.blueprint()).resolve(body.pose()) {
                Some(screen) => FlatscreenBody::new(hull, screen).strike(ray, reach),
                None => hull.strike(ray, reach),
            };
            if let Some((t, face)) = candidate {
                if nearest.is_none_or(|(best_t, _)| t < best_t) {
                    nearest = Some((t, face));
                }
            }
        }
        nearest
    }

    fn solid_at(&self, world_point: Vec3) -> bool {
        self.bodies.iter().any(|b| PosedGridBody::new(b).solid_at(world_point))
    }
}

/// Planetary crust `SightBody` delegating terrain and fixed-block queries to `SurfaceFrame` and `ReliefElevation` (`4` fields).
pub struct CrustSight<'a> {
    frame: &'a SurfaceFrame,
    relief: &'a dyn ReliefElevation,
    half: i32,
    half_size: f32,
}

impl<'a> CrustSight<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        frame: &'a SurfaceFrame,
        relief: &'a dyn ReliefElevation,
        half: i32,
        half_size: f32,
    ) -> Self {
        Self { frame, relief, half, half_size }
    }

    pub const fn for_opacity(frame: &'a SurfaceFrame, relief: &'a dyn ReliefElevation) -> Self {
        Self::new(frame, relief, 0, 0.0)
    }
}

impl SightBody for CrustSight<'_> {
    fn strike(&self, ray: SurfaceSightRay, _reach: f32) -> Option<(f32, AimedFace)> {
        let face = ray.aimed_face(self.frame, self.relief, self.half, self.half_size, |cu, cv, layer| {
            self.relief.layer_medium_at(cu, cv, layer)
        })?;
        let eye = ray.sample_point(0.0);
        let dist = face.transfer(|center, _, _, _| (center - eye).length());
        Some((dist, face))
    }

    fn solid_at(&self, world_point: Vec3) -> bool {
        let (u, v) = self.frame.decompose(world_point);
        let elev = self.frame.elevation_of(world_point);
        let (cu, cv) = GridCell::at_planar(u, v).feed_coordinates(|gu, gv| (gu, gv));
        let core_top = (self.relief.crust_floor_at(cu, cv) as f32) * GridCell::SPAN;
        elev <= core_top || self.relief.hit_top_at(u, v, elev).is_some()
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::block::BlockMedium;
    use crate::relief::{AimedFace, CockpitScreen, SurfaceSightRay};
    use super::{FlatscreenBody, NearestSight, SightBody};

    struct FixedStrike {
        dist: f32,
        medium: BlockMedium,
        solid: bool,
    }

    impl SightBody for FixedStrike {
        fn strike(&self, _ray: SurfaceSightRay, reach: f32) -> Option<(f32, AimedFace)> {
            (self.dist <= reach).then(|| {
                (self.dist, AimedFace::new(Vec3::ZERO, Vec3::NEG_X, (Vec3::Z, Vec3::Y), self.medium))
            })
        }

        fn solid_at(&self, _world_point: Vec3) -> bool {
            self.solid
        }
    }

    #[test]
    fn flatscreen_body_decorator_intercepts_front_strike_as_flight_console() {
        let origin = FixedStrike { dist: 2.0, medium: BlockMedium::TitaniumHull, solid: true };
        let screen = CockpitScreen::new(Vec3::new(1.0, -0.5, -0.5), Vec3::Z, Vec3::Y, 1.0);
        let body = FlatscreenBody::new(origin, screen);
        let (t, face) = body
            .strike(SurfaceSightRay::new(Vec3::ZERO, Vec3::X), 4.0)
            .expect("Front ray must strike flatscreen decorator");
        assert!((t - 1.0).abs() < 1e-3);
        assert_eq!(face.medium(), BlockMedium::FlightConsole);
        assert!(body.solid_at(Vec3::ZERO));
    }

    #[test]
    fn nearest_sight_decorator_picks_closer_body_and_unions_solidity() {
        let far = FixedStrike { dist: 3.2, medium: BlockMedium::TurfEarth, solid: false };
        let near = FixedStrike { dist: 1.4, medium: BlockMedium::BoardingLadder, solid: true };
        let composed = NearestSight::new(far, near);
        let (t, face) = composed.strike(SurfaceSightRay::new(Vec3::ZERO, Vec3::X), 5.0).unwrap();
        assert!((t - 1.4).abs() < 1e-4);
        assert_eq!(face.medium(), BlockMedium::BoardingLadder);
        assert!(composed.solid_at(Vec3::ZERO));
    }
}
