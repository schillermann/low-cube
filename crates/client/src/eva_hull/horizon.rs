use glam::{Quat, Vec3};
use world::VesselPhysics;
use crate::avatar::AvatarSight;
use crate::eva_jetpack::EvaCollarAttitude;
use super::EvaHullGuard;

/// Collision-cleared EVA horizon aligning airlock corridors and pressurized-collar attitude without swinging into hull (`2` fields).
pub(crate) struct ClearHorizon<'a> {
    position: Vec3,
    physics: &'a dyn VesselPhysics,
}

impl<'a> ClearHorizon<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn new(position: Vec3, physics: &'a dyn VesselPhysics) -> Self {
        Self { position, physics }
    }

    /// Selects and applies cockpit, planetary crust, or open-airlock horizon alignment, returning `Some(clear_pos)` in an airlock corridor.
    pub(crate) fn align_motion(
        &self,
        sight: &mut AvatarSight,
        deck_or_hull_up: Option<Vec3>,
        landable: bool,
        terrain_up: Vec3,
        dt: f32,
    ) -> Option<Vec3> {
        if let Some(up) = deck_or_hull_up {
            sight.reorient_cockpit(up, dt);
            None
        } else if landable {
            sight.reorient_surface(terrain_up, dt);
            None
        } else if let Some(hatch_up) = self.physics.open_hatch_up_near(self.position) {
            Some(self.align_airlock(sight, hatch_up, dt))
        } else {
            None
        }
    }

    /// Smoothly aligns EVA body upright to an opening/open airlock while keeping world gaze locked on the doorway.
    fn align_airlock(&self, sight: &mut AvatarSight, target_up: Vec3, dt: f32) -> Vec3 {
        let current_up = sight.surface_up();
        let dot = current_up.dot(target_up);
        if dot > 0.9999 {
            return self.position;
        }
        let old_fwd = sight.view_direction();
        let surface_rot = sight.surface_rotation();
        let rot = if dot < -0.98 {
            let roll_axis = (old_fwd - current_up * old_fwd.dot(current_up)).normalize_or_zero();
            let axis = if roll_axis.length_squared() > 0.25 { roll_axis } else { surface_rot * Vec3::NEG_Z };
            Quat::from_axis_angle(axis, std::f32::consts::PI)
        } else {
            Quat::from_rotation_arc(current_up, target_up)
        };
        let step = Quat::IDENTITY.slerp(rot, 1.0 - (-10.0 * dt).exp());
        let next_rot = (step * surface_rot).normalize();
        let cur_depth = EvaHullGuard::new(current_up, self.physics).overlap_push(self.position).length_squared();
        let next_guard = EvaHullGuard::new(next_rot * Vec3::Y, self.physics);
        let next_push = next_guard.overlap_push(self.position);
        let resolved_pos = if next_push.length_squared() <= cur_depth + 1e-6 {
            self.position
        } else {
            let nudged = self.position + next_push.clamp_length_max(0.08);
            if next_guard.overlap_push(nudged).length_squared() <= cur_depth + 1e-4 {
                nudged
            } else {
                return self.position;
            }
        };
        sight.adopt_horizon_preserving_gaze(next_rot, old_fwd);
        resolved_pos
    }

    /// Rotates body and camera horizon smoothly in free `0 g` space via `±65°` collar pitch and `Alt + A/D` roll without swinging into solid hull.
    pub(crate) fn step_collar(&self, sight: &mut AvatarSight, roll_input: f32, dt: f32) {
        let surface_rot = sight.surface_rotation();
        let next = EvaCollarAttitude::pressurized()
            .rotate_body(surface_rot, sight.local_view_rotation(), roll_input, dt);
        if next.dot(surface_rot).abs() > 0.999999 {
            return;
        }
        let cur_depth = EvaHullGuard::new(sight.surface_up(), self.physics).overlap_push(self.position).length_squared();
        let next_depth = EvaHullGuard::new(next * Vec3::Y, self.physics).overlap_push(self.position).length_squared();
        if next_depth <= cur_depth + 1e-6 {
            sight.adopt_horizon(next);
        }
    }
}
