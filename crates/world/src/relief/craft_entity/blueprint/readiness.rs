use glam::Vec3;
use crate::block::{BlockMedium, GridCell, WedgeHeading};
use crate::frame::SurfaceFrame;
use crate::GravityField;
use super::super::super::vehicle_assembly::{AttitudeGuidance, PilotOrder};
use super::super::pose::CraftPose;
use super::screen::CockpitScreen;
use super::CraftBlueprint;

const BODY_HALF_W: f32 = 0.222;
const BODY_Z_BOT: f32 = 0.055;
const BODY_Z_TOP: f32 = 0.445;
const FACE_Y_BOT: f32 = 0.014;
const FACE_Y_TOP: f32 = 0.054;
const GLASS_INSET_X: f32 = 0.012;
const GLASS_INSET_Z: f32 = 0.014;
const OVERLAY_LIFT: f32 = 0.007;
const MIN_CRAFT_MASS: f32 = 3.0;
const MAX_THRUST_ACCEL: f32 = 32.0;
const MAX_FUSION_ACCEL: f32 = 78.5;
const MAX_KEEL_FUSION_ACCEL: f32 = 108.0;

/// Live vertical liftoff telemetry comparing spacecraft thrust against total mass and local gravity (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchReadiness {
    mass: (f32, f32),
    thrust: f32,
    accel_cap: f32,
    gravity: f32,
}

impl LaunchReadiness {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(mass: (f32, f32), thrust: f32, accel_cap: f32, gravity: f32) -> Self {
        Self { mass, thrust, accel_cap, gravity }
    }

    pub fn sampled(blueprint: &CraftBlueprint, pose: CraftPose, cargo_mass: f32, gravity: f32) -> Self {
        let up = pose.normal().normalize_or_zero();
        let dry_mass: f32 = blueprint.parts().iter().map(|p| p.part_mass()).sum();
        let full = PilotOrder::from_channels(Vec3::Y, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Engaged);
        let imp = blueprint.sample_loaded_impulse(&full, pose, 0.0);
        let accel_cap = if blueprint.fusion_equipped() {
            if blueprint.aerospace_framed() { MAX_KEEL_FUSION_ACCEL } else { MAX_FUSION_ACCEL }
        } else {
            MAX_THRUST_ACCEL
        };
        Self::new(
            (dry_mass, cargo_mass.max(0.0)),
            imp.upward_force_along(up),
            accel_cap,
            gravity.max(0.0),
        )
    }

    pub fn total_mass(self) -> f32 {
        self.mass.0 + self.mass.1
    }

    pub fn max_accel(self) -> f32 {
        (self.thrust / self.total_mass().max(MIN_CRAFT_MASS)).min(self.accel_cap)
    }

    pub fn dry_accel(self) -> f32 {
        (self.thrust / self.mass.0.max(MIN_CRAFT_MASS)).min(self.accel_cap)
    }

    pub fn weightless(self) -> bool {
        self.gravity <= 0.05
    }

    pub fn twr(self) -> f32 {
        if self.weightless() {
            99.9
        } else {
            self.max_accel() / self.gravity
        }
    }

    pub fn capable(self) -> bool {
        self.weightless() || self.max_accel() > self.gravity
    }

    /// True when the loaded craft cannot lift off, but the dry hull alone would clear local gravity.
    pub fn cargo_overloaded(self) -> bool {
        !self.capable() && self.mass.1 > 0.05 && self.dry_accel() > self.gravity
    }

    /// Minimum cargo tonnage to shed before TWR reaches `1.0` (`0.0` when already lift-capable).
    pub fn excess_tonnage(self) -> f32 {
        if self.capable() || self.weightless() {
            0.0
        } else {
            (self.total_mass() - (self.thrust / self.gravity)).max(0.0)
        }
    }

    /// Remaining payload margin in tonnes above `TWR = 1.0` (`0.0` when overloaded or weightless).
    pub fn margin_tonnage(self) -> f32 {
        if !self.capable() || self.weightless() {
            0.0
        } else {
            ((self.thrust / self.gravity) - self.total_mass()).max(0.0)
        }
    }

    /// Transfers `(dry_mass, cargo_mass, max_accel, gravity)` to a cockpit display without getters.
    pub fn transfer<R>(self, f: impl FnOnce(f32, f32, f32, f32) -> R) -> R {
        f(self.mass.0, self.mass.1, self.max_accel(), self.gravity)
    }
}

/// Tilted lower-bulkhead tablet cell geometry resolving into a 3D `CockpitScreen` (`3` private fields).
#[derive(Clone, Copy)]
struct BulkheadPane {
    slot: (i32, i32),
    floor_elev: f32,
    heading: WedgeHeading,
}

impl BulkheadPane {
    const fn new(slot: (i32, i32), floor_elev: f32, heading: WedgeHeading) -> Self {
        Self { slot, floor_elev, heading }
    }

    fn to_screen(self, car_frame: &SurfaceFrame, shift: Vec3) -> CockpitScreen {
        let (uc, vc) = GridCell::new(self.slot.0, self.slot.1).center();
        let wall_origin = shift + car_frame.point_at(uc, vc, self.floor_elev);
        let up = car_frame.normal().normalize_or_zero();
        let outward = self.heading.forward_vector(car_frame).normalize_or_zero();
        let right = outward.cross(up).normalize_or_zero();

        let gx = BODY_HALF_W - GLASS_INSET_X;
        let z0 = BODY_Z_BOT + GLASS_INSET_Z;
        let z1 = BODY_Z_TOP - GLASS_INSET_Z;
        let span = BODY_Z_TOP - BODY_Z_BOT;
        let y0 = FACE_Y_BOT + (FACE_Y_TOP - FACE_Y_BOT) * ((z0 - BODY_Z_BOT) / span);
        let y1 = FACE_Y_BOT + (FACE_Y_TOP - FACE_Y_BOT) * ((z1 - BODY_Z_BOT) / span);

        let pt = |x: f32, y: f32, z: f32| wall_origin + right * x + outward * y + up * z;
        let bl = pt(-gx, y0, z0);
        let br = pt(gx, y0, z0);
        let tl = pt(-gx, y1, z1);
        let right_span = br - bl;
        let up_span = tl - bl;
        let normal = right_span.cross(up_span).normalize_or_zero();
        let aspect = right_span.length() / up_span.length().max(1e-4);
        CockpitScreen::new(bl + normal * OVERLAY_LIFT, right_span, up_span, aspect)
    }
}

/// Three lower cockpit bulkhead tablets `[Port, Center, Starboard]` paired with dry propulsion envelope (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchTriptych {
    panes: [CockpitScreen; 3],
    dry_mass: f32,
    upward_thrust: f32,
    accel_cap: f32,
}

impl LaunchTriptych {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        panes: [CockpitScreen; 3],
        dry_mass: f32,
        upward_thrust: f32,
        accel_cap: f32,
    ) -> Self {
        Self { panes, dry_mass, upward_thrust, accel_cap }
    }

    pub fn resolve(blueprint: &CraftBlueprint, pose: CraftPose) -> Option<Self> {
        if !blueprint.spacefaring() {
            return None;
        }
        let console = blueprint.parts().iter().find(|p| p.flight_console())?;
        let (c_slot, c_floor, heading) = console.seat_slot();
        let center_lat = heading.lateral_index(c_slot.0, c_slot.1);

        let mut port_slot = None;
        let mut stbd_slot = None;
        for part in blueprint.parts() {
            if part.block_medium() != BlockMedium::CabinPanel {
                continue;
            }
            let (slot, p_floor, p_heading) = part.seat_slot();
            if p_heading != heading || (p_floor - c_floor).abs() > 0.05 {
                continue;
            }
            let lat = p_heading.lateral_index(slot.0, slot.1);
            if lat < center_lat {
                port_slot = Some(slot);
            } else if lat > center_lat {
                stbd_slot = Some(slot);
            }
        }
        let (port, stbd) = (port_slot?, stbd_slot?);

        let car_frame = pose.surface_frame();
        let shift = pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let floor_elev = c_floor + blueprint.wheel_ground_lift();
        let panes = [
            BulkheadPane::new(port, floor_elev, heading).to_screen(&car_frame, shift),
            BulkheadPane::new(c_slot, floor_elev, heading).to_screen(&car_frame, shift),
            BulkheadPane::new(stbd, floor_elev, heading).to_screen(&car_frame, shift),
        ];

        let dry = LaunchReadiness::sampled(blueprint, pose, 0.0, 0.0);
        Some(Self::new(panes, dry.mass.0, dry.thrust, dry.accel_cap))
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        let [p, c, s] = self.panes;
        Self::new([p.shifted(delta), c.shifted(delta), s.shifted(delta)], self.dry_mass, self.upward_thrust, self.accel_cap)
    }

    pub fn within_sight(self, eye: Vec3, max_dist_sq: f32) -> bool {
        let to_eye = eye - self.panes[1].center();
        to_eye.length_squared() < max_dist_sq && to_eye.dot(self.panes[1].inward_normal()) > 0.0
    }

    pub fn readiness_at(self, cargo_mass: f32, gravity: f32) -> LaunchReadiness {
        LaunchReadiness::new((self.dry_mass, cargo_mass.max(0.0)), self.upward_thrust, self.accel_cap, gravity.max(0.0))
    }

    pub fn readiness_in(self, cargo_mass: f32, field: &dyn GravityField) -> LaunchReadiness {
        let gravity = field.apply_pull(self.panes[1].center(), 1.0).length();
        self.readiness_at(cargo_mass, gravity)
    }

    /// Transfers `[Port, Center, Starboard]` 3D glass quads to a cockpit renderer without getters.
    pub fn present_panes<R>(self, f: impl FnOnce([CockpitScreen; 3]) -> R) -> R {
        f(self.panes)
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::{CraftPose, McrnDartBlueprint, VehicleAxes};
    use super::LaunchTriptych;

    #[test]
    fn mcrn_dart_triptych_resolves_three_lower_monitors_and_detects_earth_overload() {
        let bp = McrnDartBlueprint::new().craft();
        let pose = CraftPose::parked(Vec3::ZERO, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
        let triptych = LaunchTriptych::resolve(&bp, pose)
            .expect("MCRN DART must expose 3 lower cockpit monitors");
        triptych.present_panes(|[port, center, stbd]| {
            for pane in [port, center, stbd] {
                assert!((pane.width() - 0.42).abs() < 0.02);
                assert!((pane.height() - 0.364).abs() < 0.02);
            }
            assert!(port.center().distance(center.center()) > 0.45);
            assert!(center.center().distance(stbd.center()) > 0.45);
        });

        let empty = triptych.readiness_at(0.0, 9.81);
        assert!(empty.capable() && !empty.cargo_overloaded() && empty.twr() > 10.5);

        let full = crate::PilotOrder::from_channels(Vec3::Y, Vec3::ZERO, Vec3::ZERO, crate::AttitudeGuidance::Engaged);
        let full_imp = bp.sample_loaded_impulse(&full, pose, 0.0);
        assert!(
            (full_imp.upward_force_along(Vec3::Y) - 5_600.0).abs() < 1e-2,
            "Vertical RCS must suppress during Epstein burn, got {:.2}",
            full_imp.upward_force_along(Vec3::Y)
        );
        let nominal_g = full_imp.overdrive_fusion_velocity_delta(bp.aerospace_framed(), false, 1.0).length() / 9.81;
        let overdrive_order = crate::PilotOrder::from_channels(Vec3::Y * 1.5, Vec3::ZERO, Vec3::ZERO, crate::AttitudeGuidance::Engaged);
        let overdrive_g = bp.sample_loaded_impulse(&overdrive_order, pose, 0.0).overdrive_fusion_velocity_delta(bp.aerospace_framed(), true, 1.0).length() / 9.81;
        assert!(nominal_g > 10.5 && overdrive_g > 16.0, "MCRN Dart must reach ~11 G nominal ({nominal_g:.1} G) and ~16.5 G at 150% overdrive ({overdrive_g:.1} G)");

        let overloaded = triptych.readiness_at(700.0, 9.81);
        assert!(!overloaded.capable() && overloaded.cargo_overloaded() && overloaded.twr() < 1.0);
        assert!(overloaded.excess_tonnage() > 90.0);

        assert!(triptych.readiness_at(700.0, 0.0).capable());
    }
}
