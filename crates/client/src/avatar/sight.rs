use glam::{Mat4, Quat, Vec3};
use world::SightCone;
use crate::attire::{BodyPose, SightMode, StrideRhythm};
use crate::controls::KeyboardControls;
use crate::earthworks::SurfaceReach;
use crate::heading::SurfaceHeading;
use crate::horizon::{CameraHorizon, HorizonTilt};
use crate::lens::{PerspectiveLens, ProjectionLens};
use crate::order::LocomotionOrder;
use crate::orientation::{SensitivityLook, ViewOrientation};
use crate::posture::AvatarPosture;

#[derive(Clone, Copy)]
struct HorizonPacing {
    snap_dot: f32,
    surface_rate: f32,
    camera_rate: f32,
}

impl HorizonPacing {
    const fn new(snap_dot: f32, surface_rate: f32, camera_rate: f32) -> Self {
        Self { snap_dot, surface_rate, camera_rate }
    }
    const fn pedestrian() -> Self { Self::new(0.7, 8.0, 4.0) }
    const fn cockpit() -> Self { Self::new(-0.5, 20.0, 16.0) }
}

/// Encapsulated camera orientation, surface alignment, look sensitivity, and projection lens.
pub struct AvatarSight {
    surface_rot: Quat,
    camera_rot: Quat,
    look: SensitivityLook,
    lens: PerspectiveLens,
}

impl AvatarSight {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(surface_rot: Quat, camera_rot: Quat, look: SensitivityLook, lens: PerspectiveLens) -> Self {
        Self { surface_rot, camera_rot, look, lens }
    }

    pub fn surface_up(&self) -> Vec3 {
        self.surface_rot * Vec3::Y
    }

    pub fn view_direction(&self) -> Vec3 {
        (self.look.combine_with_surface(self.surface_rot) * Vec3::NEG_Z).normalize()
    }

    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.look.rotate(dx, dy);
    }

    pub fn swivel_around(&mut self, axis: Vec3, angle_rad: f32) {
        if angle_rad.abs() <= 1e-6 || axis.length_squared() <= 1e-6 {
            return;
        }
        let rot = Quat::from_axis_angle(axis.normalize(), angle_rad);
        self.surface_rot = (rot * self.surface_rot).normalize();
        self.camera_rot = (rot * self.camera_rot).normalize();
    }

    pub fn reset_horizon(&mut self) {
        self.surface_rot = Quat::IDENTITY;
        self.camera_rot = Quat::IDENTITY;
        self.lens = PerspectiveLens::human_eye();
        self.look.level_pitch();
        self.look.constrain_shoulders(false, 0.0);
    }

    fn align_horizon(&mut self, target_up: Vec3, pacing: HorizonPacing, dt: f32) {
        let current_up = self.surface_up();
        let dot = current_up.dot(target_up);
        if dot <= 0.9999 {
            let rot_to_target = Quat::from_rotation_arc(current_up, target_up);
            let step_rot = if dot < pacing.snap_dot {
                rot_to_target
            } else {
                Quat::IDENTITY.slerp(rot_to_target, 1.0 - (-pacing.surface_rate * dt).exp())
            };
            self.surface_rot = (step_rot * self.surface_rot).normalize();
        }
        if self.camera_rot.dot(self.surface_rot).abs() > 0.9999 {
            self.camera_rot = self.surface_rot;
        } else {
            self.camera_rot = self.camera_rot.slerp(self.surface_rot, 1.0 - (-pacing.camera_rate * dt).exp()).normalize();
        }
    }

    pub fn reorient_surface(&mut self, target_up: Vec3, dt: f32) {
        self.align_horizon(target_up, HorizonPacing::pedestrian(), dt);
    }

    pub fn reorient_cockpit(&mut self, target_up: Vec3, dt: f32) {
        self.align_horizon(target_up, HorizonPacing::cockpit(), dt);
    }

    pub const fn surface_rotation(&self) -> Quat {
        self.surface_rot
    }

    pub fn local_view_rotation(&self) -> Quat {
        self.look.combine_with_surface(Quat::IDENTITY)
    }

    pub fn adopt_horizon(&mut self, next_rot: Quat) {
        self.surface_rot = next_rot;
        self.camera_rot = next_rot;
    }

    pub fn adopt_horizon_preserving_gaze(&mut self, next_rot: Quat, world_fwd: Vec3) {
        self.adopt_horizon(next_rot);
        let local_fwd = (next_rot.inverse() * world_fwd).normalize_or_zero();
        if local_fwd.x.hypot(local_fwd.z) > 0.02 {
            let pitch = local_fwd.y.clamp(-1.0, 1.0).asin();
            let yaw = (-local_fwd.x).atan2(-local_fwd.z);
            self.look.orient_angles(yaw, pitch);
        }
    }

    pub fn drive_order(&self, controls: &dyn KeyboardControls, order: &mut LocomotionOrder) {
        SurfaceHeading::aligned(self.surface_rot, &self.look).drive_locomotion(controls, order);
    }

    pub fn advance_lens(&mut self, order: &LocomotionOrder, posture: AvatarPosture, dt: f32) {
        if posture.cardiac_constriction() > 0.0 {
            self.lens = self.lens.transition_with_rate(posture.cardiac_fov(), 8.0, dt);
        } else {
            self.lens = order.advance_lens(self.lens, dt);
        }
    }

    pub fn transition_perish_lens(&mut self, posture: AvatarPosture, dt: f32) {
        self.lens = self.lens.transition_to(posture.cardiac_fov(), dt);
    }

    pub fn constrain_shoulders(&mut self, wedged: bool, yaw_play: f32) {
        self.look.constrain_shoulders(wedged, yaw_play);
    }

    pub fn anchor_vehicle_heading(&mut self, heading: Vec3) {
        let up = self.surface_up();
        let flat = (heading - up * heading.dot(up)).normalize_or_zero();
        let base_fwd = (self.surface_rot * Vec3::NEG_Z).normalize_or_zero();
        let base_right = (self.surface_rot * Vec3::X).normalize_or_zero();
        let car_yaw = (-flat.dot(base_right)).atan2(flat.dot(base_fwd));
        self.look.anchor_heading(car_yaw, 1.42);
    }

    pub fn steer_vehicle(&mut self, steer_px: f32) {
        self.look.shift_anchor(steer_px);
    }

    pub fn body_pose(&self, position: Vec3, posture: AvatarPosture, rhythm: StrideRhythm) -> BodyPose {
        let view_rot = self.look.combine_with_surface(self.camera_rot);
        posture.body_pose(position, self.camera_rot, view_rot, rhythm)
    }

    pub fn project_view(&self, aspect: f32, tilt_radians: f32, posture: AvatarPosture, position: Vec3) -> Mat4 {
        let horizon = CameraHorizon::aligned(self.camera_rot, &self.look);
        let frame = HorizonTilt::new(&horizon, tilt_radians);
        self.lens.projection_matrix(aspect) * posture.view_matrix(&frame, position)
    }

    pub fn project_lens_view(&self, aspect: f32, eye: Vec3, forward: Vec3, up: Vec3) -> Mat4 {
        self.project_zoomed_lens(aspect, (eye, forward, up, 1.0))
    }

    pub fn project_zoomed_lens(&self, aspect: f32, (eye, forward, up, zoom): (Vec3, Vec3, Vec3, f32)) -> Mat4 {
        self.lens.magnified(zoom).projection_matrix(aspect) * Mat4::look_to_rh(eye, forward, up)
    }

    pub fn project_placed_or_sight(
        &self,
        aspect: f32,
        tilt_radians: f32,
        posture: AvatarPosture,
        position: Vec3,
        placed_lens: Option<(Vec3, Vec3, Vec3, f32)>,
    ) -> Mat4 {
        if let Some(zoomed) = placed_lens {
            return self.project_zoomed_lens(aspect, zoomed);
        }
        self.project_view(aspect, tilt_radians, posture, position)
    }

    pub fn sight_cone_at(
        &self,
        sight: SightMode,
        visual_pos: Vec3,
        pose: &BodyPose,
        placed_lens: Option<(Vec3, Vec3, Vec3, f32)>,
    ) -> SightCone {
        if let Some((eye, fwd, _, _)) = placed_lens {
            return SightCone::from_view(eye, fwd);
        }
        if matches!(sight, SightMode::FirstPersonSight) {
            SightCone::from_view(pose.eye_origin(), self.view_direction())
        } else {
            SightCone::omnidirectional(visual_pos)
        }
    }

    pub fn surface_reach(&self, pose_eye: Vec3, pos: Vec3, standing: bool, driving: bool) -> SurfaceReach {
        let (up, dir) = (self.surface_up(), self.view_direction());
        let d_up = dir.dot(up);
        let (eye, ray_dir) = if d_up > 0.975 {
            (pos + up * (pose_eye - pos).dot(up), up)
        } else if !standing && !driving && d_up < -0.815 {
            (pos + up * (pose_eye - pos).dot(up), -up)
        } else {
            (pose_eye, dir)
        };
        SurfaceReach::new(eye, ray_dir, pos)
    }
}
