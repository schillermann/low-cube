use glam::Vec3;
use crate::block::{BlockMedium, GridCell};
use super::super::vehicle_assembly::VehicleAssembly;
use super::blueprint::{BlueprintScreen, CraftBlueprint};
use super::pose::CraftPose;
use super::spatial::PosedHull;

/// Focused 1-method contract resolving a seated perch on a posed `CraftBlueprint`.
pub(crate) trait HullPerch {
    fn resolve(&self, hit_world: Vec3) -> Option<VehicleAssembly>;
}

/// Core `HullPerch` seating onto the hull part nearest to the struck world point (`2` fields).
pub(crate) struct NearestHullPerch<'a> {
    blueprint: &'a CraftBlueprint,
    pose: CraftPose,
}

impl<'a> NearestHullPerch<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(blueprint: &'a CraftBlueprint, pose: CraftPose) -> Self {
        Self { blueprint, pose }
    }
}

impl HullPerch for NearestHullPerch<'_> {
    fn resolve(&self, hit_world: Vec3) -> Option<VehicleAssembly> {
        let hull = PosedHull::new(self.blueprint, self.pose);
        hull.medium_at_world(hit_world)?;
        let (_, seat_world, _) = hull.nearest_seat_to(hit_world)?;
        Some(VehicleAssembly::new(seat_world, self.pose.hull_rotation(), self.pose.heading(), Vec::new()))
    }
}

/// `HullPerch` decorator routing clicks on a cockpit flatscreen or console onto the craft's dedicated seat (`3` fields).
pub(crate) struct DedicatedSeatPerch<'a, P> {
    origin: P,
    blueprint: &'a CraftBlueprint,
    pose: CraftPose,
}

impl<'a, P> DedicatedSeatPerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: P, blueprint: &'a CraftBlueprint, pose: CraftPose) -> Self {
        Self { origin, blueprint, pose }
    }

    fn hits_cockpit_control(&self, hit_world: Vec3) -> bool {
        let on_console = PosedHull::new(self.blueprint, self.pose)
            .medium_at_world(hit_world)
            .is_some_and(|m| {
                matches!(
                    m,
                    BlockMedium::FlightConsole
                        | BlockMedium::PhosphorConsole
                        | BlockMedium::SteeringWheel
                        | BlockMedium::CrashCouch
                        | BlockMedium::CrewBerth
                )
            });
        if on_console {
            return true;
        }
        BlueprintScreen::new(self.blueprint)
            .resolve(self.pose)
            .is_some_and(|screen| {
                let c = screen.corners();
                let center = (c[0] + c[1] + c[2] + c[3]) * 0.25;
                let rel = hit_world - center;
                rel.dot(screen.right_axis()).abs() <= screen.width() * 0.5 + 0.15
                    && rel.dot(screen.up_axis()).abs() <= screen.height() * 0.5 + 0.25
                    && rel.dot(screen.inward_normal()).abs() <= 0.45
            })
    }

    fn dedicated_seat_assembly(&self, hit_world: Vec3) -> Option<VehicleAssembly> {
        let lift = self.blueprint.wheel_ground_lift();
        let car_frame = self.pose.surface_frame();
        let shift = self.pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let mut best: Option<(VehicleAssembly, f32)> = None;
        for part in self.blueprint.parts() {
            if !matches!(
                part.block_medium(),
                BlockMedium::CrashCouch | BlockMedium::CrewBerth
            ) {
                continue;
            }
            let (off, floor_off, heading) = part.seat_slot();
            let (cx, cy) = GridCell::new(off.0, off.1).center();
            let seat_world = shift + car_frame.point_at(cx, cy, floor_off + lift);
            let dist = (seat_world - hit_world).length();
            if best.as_ref().is_none_or(|(_, cur)| dist < *cur) {
                let facing = heading.forward_vector(&car_frame);
                best = Some((VehicleAssembly::new(seat_world, self.pose.hull_rotation(), facing, Vec::new()), dist));
            }
        }
        best.map(|(seat, _)| seat)
    }
}

impl<P: HullPerch> HullPerch for DedicatedSeatPerch<'_, P> {
    fn resolve(&self, hit_world: Vec3) -> Option<VehicleAssembly> {
        if self.hits_cockpit_control(hit_world) {
            if let Some(seat) = self.dedicated_seat_assembly(hit_world) {
                return Some(seat);
            }
        }
        self.origin.resolve(hit_world)
    }
}

/// `HullPerch` decorator rejecting any resolved perch whose overhead column is blocked by hull parts (`3` fields).
pub(crate) struct ClearanceHullPerch<'a, P> {
    origin: P,
    blueprint: &'a CraftBlueprint,
    pose: CraftPose,
}

impl<'a, P> ClearanceHullPerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: P, blueprint: &'a CraftBlueprint, pose: CraftPose) -> Self {
        Self { origin, blueprint, pose }
    }

    fn headroom_blocked(&self, seat_world: Vec3) -> bool {
        let lift = self.blueprint.wheel_ground_lift();
        let car_frame = self.pose.surface_frame();
        let shift = self.pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let rel = seat_world - shift;
        let (u, v) = car_frame.decompose(rel);
        let (cu, cv) = GridCell::at_planar(u, v).feed_coordinates(|gu, gv| (gu, gv));
        let seat_elev = car_frame.elevation_of(rel);
        let probes = [seat_elev + 0.55, seat_elev + 1.05];
        self.blueprint.parts().iter().any(|p| {
            p.cell_top_at(cu, cv, lift).is_some_and(|(fl, ce)| {
                fl > seat_elev + 0.05 && probes.iter().any(|&h| h >= fl - 0.02 && h <= ce + 0.02)
            })
        })
    }
}

impl<P: HullPerch> HullPerch for ClearanceHullPerch<'_, P> {
    fn resolve(&self, hit_world: Vec3) -> Option<VehicleAssembly> {
        let seat = self.origin.resolve(hit_world)?;
        (!self.headroom_blocked(seat.origin())).then_some(seat)
    }
}

/// `HullPerch` decorator refusing to resolve a seat when the ray strikes a bulkhead doorway (`3` fields).
pub(crate) struct DoorwayGuardedPerch<'a, P> {
    origin: P,
    blueprint: &'a CraftBlueprint,
    pose: CraftPose,
}

impl<'a, P> DoorwayGuardedPerch<'a, P> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(origin: P, blueprint: &'a CraftBlueprint, pose: CraftPose) -> Self {
        Self { origin, blueprint, pose }
    }
}

impl<P: HullPerch> HullPerch for DoorwayGuardedPerch<'_, P> {
    fn resolve(&self, hit_world: Vec3) -> Option<VehicleAssembly> {
        let on_doorway = PosedHull::new(self.blueprint, self.pose)
            .medium_at_world(hit_world)
            .is_some_and(BlockMedium::boarding_access);
        if on_doorway {
            return None;
        }
        self.origin.resolve(hit_world)
    }
}

#[cfg(test)]
mod tests {
    use crate::block::{BlockMold, HatchForm, MoldArchetype, WedgeHeading};
    use super::super::super::vehicle_assembly::VehiclePart;
    use super::*;

    fn cockpit_fixture() -> CraftBlueprint {
        let part = |ox: i32, oy: i32, layer: i32, arch: MoldArchetype, h: WedgeHeading, med: BlockMedium| {
            VehiclePart::new((ox, oy), (layer as f32) * 0.5, BlockMold::atom_from_stamp([arch.code(), h.code(), med.code()]))
        };
        let mut parts = Vec::new();
        for ox in -1..=1 {
            for oy in -1..=1 {
                parts.push(part(ox, oy, 9, MoldArchetype::FullCube, WedgeHeading::North, BlockMedium::TitaniumHull));
            }
        }
        parts.push(part(0, 0, 10, MoldArchetype::FullCube, WedgeHeading::East, BlockMedium::CrashCouch));
        parts.push(part(0, -2, 10, HatchForm::FloorPocket.sealed_archetype(), WedgeHeading::South, BlockMedium::CockpitHatch));
        parts.push(part(0, 0, 15, MoldArchetype::SteppedStair, WedgeHeading::North, BlockMedium::RocketCamera));
        for oy in -1..=1 {
            let med = if oy == 0 { BlockMedium::FlightConsole } else { BlockMedium::CabinPanel };
            parts.push(part(2, oy, 10, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::TitaniumHull));
            parts.push(part(2, oy, 11, MoldArchetype::HullPlate, WedgeHeading::East, med));
            parts.push(part(2, oy, 12, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::TitaniumHull));
            parts.push(part(2, oy, 13, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::TitaniumHull));
            parts.push(part(2, oy, 14, MoldArchetype::HullPlate, WedgeHeading::East, BlockMedium::TitaniumHull));
        }
        CraftBlueprint::commission(Vec3::ZERO, parts)
    }

    #[test]
    fn clearance_decorator_rejects_wall_block_and_dedicated_seat_routes_flatscreen_to_crash_couch() {
        let bp = cockpit_fixture();
        let pose = CraftPose::parked(
            Vec3::new(0.25, 8.0, 0.25),
            glam::Quat::IDENTITY,
            Vec3::NEG_Z,
        );
        let screen = BlueprintScreen::new(&bp).resolve(pose).expect("MCRN Dart must expose cockpit screen");
        let c = screen.corners();
        let screen_center = (c[0] + c[1] + c[2] + c[3]) * 0.25;
        let car_frame = pose.surface_frame();
        let shift = pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let (wu, wv) = GridCell::new(2, 0).center();
        let lift = bp.wheel_ground_lift();
        let wall_behind_screen = shift + car_frame.point_at(wu, wv, 12.0 * 0.5 + lift + 0.25);

        let raw = ClearanceHullPerch::new(NearestHullPerch::new(&bp, pose), &bp, pose);
        assert!(raw.resolve(wall_behind_screen).is_none(), "Solid wall block without headroom must be rejected");

        let decorated = ClearanceHullPerch::new(
            DedicatedSeatPerch::new(NearestHullPerch::new(&bp, pose), &bp, pose),
            &bp,
            pose,
        );
        let seated = decorated
            .resolve(wall_behind_screen)
            .expect("Clicking flatscreen/wall console must route cleanly onto CrashCouch");
        let expected_couch_y = 8.0 + 10.0 * 0.5 + lift;
        assert!(
            (seated.origin().y - expected_couch_y).abs() < 0.05,
            "Routed CrashCouch seat must sit inside cockpit at y={expected_couch_y}, got {:?}",
            seated.origin()
        );
        assert!(
            (screen_center.y - seated.origin().y).abs() < 2.0,
            "CrashCouch must sit directly beneath the cockpit flatscreen"
        );
        assert!(
            seated.heading().dot(Vec3::X) > 0.99,
            "CrashCouch must face East toward the cockpit monitor regardless of pose heading, got {:?}",
            seated.heading()
        );
    }

    #[test]
    fn doorway_guarded_perch_rejects_closed_cockpit_hatch() {
        let bp = cockpit_fixture();
        let pose = CraftPose::parked(
            Vec3::new(0.25, 8.0, 0.25),
            glam::Quat::IDENTITY,
            Vec3::NEG_Z,
        );
        let car_frame = pose.surface_frame();
        let shift = pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let (hu, hv) = GridCell::new(0, -2).center();
        let lift = bp.wheel_ground_lift();
        let hatch_hit = shift + car_frame.point_at(hu, hv, 10.0 * 0.5 + lift + 0.25);

        let guarded = DoorwayGuardedPerch::new(
            ClearanceHullPerch::new(
                DedicatedSeatPerch::new(NearestHullPerch::new(&bp, pose), &bp, pose),
                &bp,
                pose,
            ),
            &bp,
            pose,
        );
        assert!(guarded.resolve(hatch_hit).is_none(), "DoorwayGuardedPerch must reject CockpitHatch hits");
    }
}
