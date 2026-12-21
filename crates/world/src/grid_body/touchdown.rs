use glam::Vec3;
use crate::{PlanetaryWorld, SurfaceContact};
use super::motion::BodyMotion;
use super::GridBody;

const CRUST_SLIDE_FRICTION: f32 = 6.0;
const CRUST_SPIN_DAMPING: f32 = 8.0;

/// Planetary atmosphere drag and solid-crust touchdown guard preventing unpiloted `FreeFlight` ships from sinking into worlds (`1` field).
pub struct OrbitalTouchdown<'a, W: ?Sized> {
    world: &'a W,
}

impl<'a, W: PlanetaryWorld + ?Sized> OrbitalTouchdown<'a, W> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(world: &'a W) -> Self {
        Self { world }
    }

    /// Arrests descent against solid crusts and applies gas/atmosphere drag to a stepped free-flying `GridBody`.
    pub fn confine_body(&self, body: &mut GridBody, dt: f32) {
        if !body.mooring().free_moving() || dt <= 1e-7 {
            return;
        }
        let motion = body.motion();
        let origin = motion.pose().origin();
        let vel = motion.linear_vel();
        let drag = match self.world.surface_contact(origin, 0.0) {
            SurfaceContact::GasEnvelope { drag } => drag,
            SurfaceContact::SolidCrust { .. } => self.world.canopy_drag(origin),
            SurfaceContact::Vacuum => 0.0,
        };
        let mut next_vel = if drag > 0.0 {
            vel * (1.0 - (drag * dt).clamp(0.0, 0.85))
        } else {
            vel
        };
        let mut next_omega = motion.angular_vel();
        let mut next_origin = origin;

        if let SurfaceContact::SolidCrust { ground, normal } = self.world.surface_contact(origin, 0.0) {
            let surf_up = normal.normalize_or_zero();
            let clearance = Self::hull_clearance(body, surf_up);
            let alt = (origin - ground).dot(surf_up) - clearance;
            let v_norm = next_vel.dot(surf_up);
            if alt <= 0.005 && v_norm <= 0.0 {
                next_origin = ground + surf_up * clearance;
                let tangential = next_vel - surf_up * v_norm;
                let damped = tangential * (1.0 - (CRUST_SLIDE_FRICTION * dt).clamp(0.0, 1.0));
                next_vel = if damped.length_squared() < 1e-4 { Vec3::ZERO } else { damped };
                let spin = next_omega * (1.0 - (CRUST_SPIN_DAMPING * dt).clamp(0.0, 1.0));
                next_omega = if spin.length_squared() < 1e-6 { Vec3::ZERO } else { spin };
            }
        }

        if next_origin != origin || next_vel != vel || next_omega != motion.angular_vel() {
            body.apply_motion(BodyMotion::new(
                motion.pose().with_origin(next_origin),
                next_vel,
                next_omega,
                motion.proper_accel(),
            ));
        }
    }

    fn hull_clearance(body: &GridBody, surf_up: Vec3) -> f32 {
        let (hull_top, hull_radius) = body.blueprint().hull_envelope();
        let hull_up = body.pose().normal().normalize_or_zero();
        let c = hull_up.dot(surf_up).clamp(-1.0, 1.0);
        let sin_perp = (1.0 - c * c).max(0.0).sqrt();
        -((c * hull_top).min(0.0) - sin_perp * hull_radius)
    }
}
