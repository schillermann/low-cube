use glam::Vec3;
use crate::block::{BlockMedium, ConsoleOrrery, GridCell};
use crate::frame::SurfaceFrame;
use crate::MeshTarget;
use super::super::sight_ray::SurfaceSightRay;
use super::super::vehicle_assembly::VehicleAssembly;
use super::{CraftBlueprint, CraftPose};

/// 6-DOF spatial hull view uniting a `CraftBlueprint` with a world-space `CraftPose`.
#[derive(Clone, Copy)]
pub(crate) struct PosedHull<'a> {
    blueprint: &'a CraftBlueprint,
    pose: CraftPose,
}

impl<'a> PosedHull<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(blueprint: &'a CraftBlueprint, pose: CraftPose) -> Self {
        Self { blueprint, pose }
    }

    pub(in crate::relief) fn emit_local(blueprint: &CraftBlueprint, target: &mut dyn MeshTarget) {
        let local_frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        let lift = blueprint.wheel_ground_lift();
        let (top_col, wall_col) = (Vec3::new(0.45, 0.30, 0.17), Vec3::new(0.41, 0.27, 0.15));
        for part in blueprint.parts() {
            if !part.kinematic_part() {
                part.emit_driven(lift, 0.0, 0.0, &local_frame, top_col, wall_col, target);
            }
        }
    }

    pub(in crate::relief) fn emit_local_stationary(blueprint: &CraftBlueprint, target: &mut dyn MeshTarget) {
        let local_frame = SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0);
        let lift = blueprint.wheel_ground_lift();
        let (top_col, wall_col) = (Vec3::new(0.45, 0.30, 0.17), Vec3::new(0.41, 0.27, 0.15));
        for part in blueprint.parts() {
            part.emit_driven(lift, 0.0, 0.0, &local_frame, top_col, wall_col, target);
        }
    }

    pub(in crate::relief) fn emit_kinematic(self, target: &mut dyn MeshTarget) {
        let car_frame = self.pose.surface_frame();
        let shift = self.pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let lift = self.blueprint.wheel_ground_lift();
        let active_motion = self.pose.wheel_spin().abs() > 1e-4 || self.pose.steer_turn().abs() > 1e-4;
        let space = self.blueprint.spacefaring();
        let order = super::super::vehicle_assembly::PilotOrder::from_pose_motion(
            self.pose.wheel_spin(),
            self.pose.steer_turn(),
        );
        let (com, rcs_lin, rcs_torque) = if space && active_motion {
            let com = self.blueprint.mass_center(lift, &car_frame);
            let (lin, trq) = self.blueprint.rcs_demands(&order, self.pose, &car_frame);
            (com, lin, trq)
        } else {
            (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO)
        };
        {
            let mut shifted = super::blueprint::ShiftedMeshTarget::new(shift, target);
            let (top_col, wall_col) = (Vec3::new(0.45, 0.30, 0.17), Vec3::new(0.41, 0.27, 0.15));
            for part in self.blueprint.parts() {
                if part.kinematic_part()
                    && (!space
                        || !part.emit_space_kinematic(
                            lift,
                            &car_frame,
                            com,
                            &order,
                            rcs_lin,
                            rcs_torque,
                            &mut shifted,
                        ))
                {
                    part.emit_driven(
                        lift,
                        self.pose.wheel_spin(),
                        self.pose.steer_turn(),
                        &car_frame,
                        top_col,
                        wall_col,
                        &mut shifted,
                    );
                }
            }
        }
        for part in self.blueprint.parts() {
            if let Some(base) = part.console_base_at(lift, &car_frame) {
                ConsoleOrrery::new(self.pose.origin(), shift + base, (self.pose.heading(), self.pose.normal())).emit(target);
            }
        }
    }

    pub(crate) fn medium_at_world(self, world_pt: Vec3) -> Option<BlockMedium> {
        let local = self.pose.local_point_of(world_pt);
        let (car_u, car_v, car_elev) = (local.x + 0.25, local.z + 0.25, local.y);
        let (cu, cv) = GridCell::at_planar(car_u, car_v).feed_coordinates(|gu, gv| (gu, gv));
        let lift = self.blueprint.wheel_ground_lift();
        self.blueprint.parts().iter().rev().find_map(|part| {
            if let Some((floor_h, ceil_h)) = part.cell_top_at(cu, cv, lift) {
                (car_elev >= floor_h - 0.02 && car_elev <= ceil_h + 0.02).then(|| part.block_medium())
            } else {
                part.hatch_hit_top_at(car_u, car_v, car_elev, lift).map(|_| BlockMedium::CockpitHatch)
            }
        })
    }

    pub(crate) fn touches_world_floor(self, cell_floor_world: Vec3) -> bool {
        let local = self.pose.local_point_of(cell_floor_world);
        let (car_u, car_v, car_floor) = (local.x + 0.25, local.z + 0.25, local.y);
        let lift = self.blueprint.wheel_ground_lift();
        self.blueprint.parts().iter().any(|part| {
            let Some((floor_h, _)) = part.any_ceiling(lift) else { return false };
            let mut b = (0, 0, 0, 0);
            part.expand_span((1, 0, 0, 1), &mut b);
            let (px, py) = GridCell::new(b.0 + b.1, b.2 + b.3).center();
            (car_u - px).abs() + (car_v - py).abs() <= 0.65 && (car_floor - floor_h).abs() <= 0.62
        })
    }

    pub(crate) fn targets_helm(self, hit_world: Vec3, ray: SurfaceSightRay) -> bool {
        struct HullHelmDeck<'a> {
            hull: PosedHull<'a>,
            hit_world: Vec3,
        }
        impl crate::relief::helm_probe::HelmDeck for HullHelmDeck<'_> {
            fn helm_medium(&self) -> Option<BlockMedium> {
                if self.hull.blueprint.spacefaring() {
                    Some(BlockMedium::FlightConsole)
                } else if self.hull.blueprint.parts().iter().any(|p| p.block_medium() == BlockMedium::SteeringWheel) {
                    Some(BlockMedium::SteeringWheel)
                } else {
                    None
                }
            }
            fn direct_medium(&self) -> Option<BlockMedium> {
                self.hull.medium_at_world(self.hit_world)
            }
            fn flatscreen_hit(&self, ray: SurfaceSightRay) -> bool {
                let Some(screen) = super::blueprint::BlueprintScreen::new(self.hull.blueprint).resolve(self.hull.pose) else {
                    return false;
                };
                let eye = ray.sample_point(0.0);
                let dir = (ray.sample_point(1.0) - eye).normalize_or_zero();
                screen.ray_hits(eye, dir, (self.hit_world - eye).length().min(3.2) + 0.15)
            }
            fn ray_touches_medium(&self, ray: SurfaceSightRay, medium: BlockMedium) -> bool {
                let lift = self.hull.blueprint.wheel_ground_lift();
                (1..=28).any(|step| {
                    let local = self.hull.pose.local_point_of(ray.sample_point((step as f32) * 0.06));
                    let (cu, cv) = GridCell::at_planar(local.x + 0.25, local.z + 0.25).feed_coordinates(|gu, gv| (gu, gv));
                    self.hull.blueprint.parts().iter().any(|p| {
                        p.block_medium() == medium
                            && p.cell_top_at(cu, cv, lift)
                                .is_some_and(|(fl, ce)| local.y >= fl - 0.15 && local.y <= ce + 1.15)
                    })
                })
            }
        }
        let deck = crate::relief::helm_probe::DoorwayGuardedDeck::new(HullHelmDeck { hull: self, hit_world });
        crate::relief::helm_probe::HelmProbe::new(deck).targets_helm(ray)
    }

    pub(crate) fn perch_at(self, hit_world: Vec3) -> Option<VehicleAssembly> {
        use super::perch::{
            ClearanceHullPerch, DedicatedSeatPerch, DoorwayGuardedPerch, HullPerch,
            NearestHullPerch,
        };
        let cleared = ClearanceHullPerch::new(
            DedicatedSeatPerch::new(
                NearestHullPerch::new(self.blueprint, self.pose),
                self.blueprint,
                self.pose,
            ),
            self.blueprint,
            self.pose,
        );
        DoorwayGuardedPerch::new(cleared, self.blueprint, self.pose).resolve(hit_world)
    }

    pub(crate) fn nearest_seat_to(self, eye_world: Vec3) -> Option<((i32, i32), Vec3, f32)> {
        let lift = self.blueprint.wheel_ground_lift();
        let car_frame = self.pose.surface_frame();
        let shift = self.pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let mut best: Option<((i32, i32), Vec3, f32)> = None;
        for part in self.blueprint.parts() {
            let (off, floor_off, _) = part.seat_slot();
            let (cx, cy) = GridCell::new(off.0, off.1).center();
            let seat_world = shift + car_frame.point_at(cx, cy, floor_off + lift);
            let dist = (seat_world - eye_world).length();
            if best.is_none_or(|(_, _, cur)| dist < cur) {
                best = Some((off, seat_world, dist));
            }
        }
        best
    }

    pub(crate) fn tripod_hub(self) -> Option<(Vec3, Vec3, Vec3)> {
        let car_frame = self.pose.surface_frame();
        let shift = self.pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let lift = self.blueprint.wheel_ground_lift();
        self.blueprint.parts().iter().find_map(|p| {
            let (hub, fwd, up) = p.tripod_hub_at(lift, &car_frame)?;
            Some((shift + hub, fwd, up))
        })
    }

    pub(in crate::relief) fn visit_soles(self, mut visitor: impl FnMut(Vec3)) {
        let car_frame = self.pose.surface_frame();
        let shift = self.pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let lift = self.blueprint.wheel_ground_lift();
        for part in self.blueprint.parts() {
            visitor(shift + part.world_sole_center(lift, &car_frame));
        }
    }

    pub(in crate::relief) fn passenger_seat_along_ray(self, eye: Vec3, direction: Vec3) -> Option<Vec3> {
        let dir = direction.normalize_or_zero();
        if dir.length_squared() < 1e-4 {
            return None;
        }
        let lift = self.blueprint.wheel_ground_lift();
        let mut best: Option<(Vec3, f32)> = None;
        for part in self.blueprint.parts() {
            let Some((ox, oy, floor_off)) = part.passenger_seat_slot() else { continue };
            let local = Vec3::new((ox as f32) * 0.5, floor_off + lift, (oy as f32) * 0.5);
            let (world_seat, _, up) = self.pose.world_seat_at(local);
            let target_pt = world_seat + up * 0.25;
            let to_seat = target_pt - eye;
            let along = to_seat.dot(dir);
            if !(0.15..=4.2).contains(&along) {
                continue;
            }
            let radial_sq = (to_seat - dir * along).length_squared();
            if radial_sq <= 0.45 && best.is_none_or(|(_, d)| along < d) {
                best = Some((local, along));
            }
        }
        best.map(|(local, _)| local)
    }

    pub(in crate::relief) fn constrain_at(self, position: Vec3, player_height: f32) -> Option<Vec3> {
        if self.blueprint.parts().is_empty() {
            return None;
        }
        let car_frame = self.pose.surface_frame();
        let shift = self.pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let rel = position - shift;
        let (u, v) = car_frame.decompose(rel);
        let elev = car_frame.elevation_of(rel);
        let cell = GridCell::at_planar(u, v);
        let (cu, cv) = cell.feed_coordinates(|gu, gv| (gu, gv));
        let local = cell.local_fraction(u, v);
        let lift = self.blueprint.wheel_ground_lift();
        let foot_elev = elev - player_height;
        let mut top_support: Option<f32> = None;
        for part in self.blueprint.parts() {
            let cur = top_support.unwrap_or(f32::NEG_INFINITY);
            if let Some(next) = part.constrain_support_at((cu, cv), local, lift, cur, (foot_elev, player_height)) {
                if next.is_finite() {
                    top_support = Some(next);
                }
            }
        }
        top_support.map(|h| shift + car_frame.point_at(u, v, h + player_height))
    }
}
