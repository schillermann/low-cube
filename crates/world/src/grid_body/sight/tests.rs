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
