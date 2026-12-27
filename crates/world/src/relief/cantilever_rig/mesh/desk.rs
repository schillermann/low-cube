use glam::Vec3;
use crate::MeshTarget;
use super::rig_frame::{
    AMBER_GLOW, CYAN_GLOW, EMERALD_GLOW, EMERALD_GRIP, HAZARD_AMBER, HAZARD_SHADE, PLINTH_STEEL,
    RigFrame, RigPart, TRUSS_ALLOY, TRUSS_BRIGHT, TRUSS_DARK,
};

const MAX_DESK_REACH: f32 = 2.6;
const MAX_STICK_TILT_RAD: f32 = 0.48;

/// Selected control joystick or docking clamp button on the crane's ground-level operator desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigJoystick {
    /// Left Amber joystick: raises (`+`) or lowers (`-`) the crane carriage & rocket.
    Hoist,
    /// Center Cyan joystick: extends (`+`) or retracts (`-`) the horizontal crane arm.
    Reach,
    /// Right Emerald joystick: slews the crane boom & rocket in exact `90°` snap steps (`±90°`).
    Slew,
    /// Front-center illuminated Mag-Lock button: docks a nearby parked craft or undocks the clamped craft.
    MagLock,
}

/// Visual lamp state of the physical Mag-Lock docking button on the crane operator desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClampLamp {
    Idle,
    Docked,
}

/// Helmet-display readout describing which physical crane desk joystick or button the pilot is aiming at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeskControlCue {
    HoistStick,
    ReachStick,
    SlewStick,
    MagLockDock,
    MagLockUndock,
    MagLockNoTarget,
}

impl DeskControlCue {
    pub const fn joystick(self) -> bool {
        matches!(self, Self::HoistStick | Self::ReachStick | Self::SlewStick)
    }
}

/// Tilt axis of a physical control stick without boolean mode flags.
#[derive(Clone, Copy)]
enum LeverAxis {
    ForeAft,
    Lateral,
}

impl LeverAxis {
    fn direction(self, tilt: f32) -> (f32, f32, f32) {
        let (sin_a, cos_a) = (tilt.clamp(-1.0, 1.0) * MAX_STICK_TILT_RAD).sin_cos();
        match self {
            Self::ForeAft => (0.0, sin_a, cos_a),
            Self::Lateral => (sin_a, 0.0, cos_a),
        }
    }
}

/// Stationary ground-level shipyard operator control desk with three animated 3D joysticks and a Mag-Lock button (`4` fields).
pub(super) struct ControlDesk {
    ground_top: f32,
    locked: bool,
    tilts: [f32; 3],
    clamp_lamp: ClampLamp,
}

impl ControlDesk {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        ground_top: f32,
        locked: bool,
        tilts: [f32; 3],
        clamp_lamp: ClampLamp,
    ) -> Self {
        Self { ground_top, locked, tilts, clamp_lamp }
    }

    fn emit_clamp_button(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let z0 = self.ground_top;
        let (fwd_c, lat_c) = (0.0_f32, -0.975_f32);
        let (bezel, cap, glow) = match self.clamp_lamp {
            ClampLamp::Docked => (HAZARD_AMBER, AMBER_GLOW, 0.94),
            ClampLamp::Idle => (TRUSS_ALLOY, CYAN_GLOW, 0.72),
        };
        rig.emit_prism(
            (fwd_c - 0.095, fwd_c + 0.095),
            (lat_c - 0.052, lat_c + 0.052),
            (z0 + 0.85, z0 + 0.985),
            PLINTH_STEEL,
            bezel,
            target,
        );
        rig.emit_glow_cube(
            (fwd_c - 0.068, fwd_c + 0.068),
            (lat_c - 0.058, lat_c + 0.020),
            (z0 + 0.885, z0 + 1.028),
            cap,
            glow,
            target,
        );
    }

    fn emit_joystick(
        &self,
        rig: &RigFrame<'_>,
        fwd_c: f32,
        tilt: f32,
        axis: LeverAxis,
        tones: (Vec3, Vec3),
        target: &mut dyn MeshTarget,
    ) {
        let z0 = self.ground_top;
        let lat_c = -0.855_f32;
        let pivot_z = z0 + 0.985;
        let (df, dl, dz) = axis.direction(tilt);
        let at_len = |r: f32| (fwd_c + df * r, lat_c + dl * r, pivot_z + dz * r);

        rig.emit_prism((fwd_c - 0.062, fwd_c + 0.062), (lat_c - 0.062, lat_c + 0.062), (z0 + 0.96, z0 + 1.005), PLINTH_STEEL, PLINTH_STEEL, target);
        rig.emit_glow_cube((fwd_c - 0.050, fwd_c + 0.050), (lat_c - 0.092, lat_c - 0.070), (z0 + 0.96, z0 + 0.976), tones.1, 0.92, target);
        rig.emit_strut(at_len(0.0), at_len(0.175), 0.017, (TRUSS_BRIGHT, TRUSS_ALLOY), target);
        rig.emit_strut(at_len(0.165), at_len(0.235), 0.034, (tones.0, tones.0), target);
        let cap = at_len(0.250);
        rig.emit_glow_cube(
            (cap.0 - 0.026, cap.0 + 0.026),
            (cap.1 - 0.026, cap.1 + 0.026),
            (cap.2 - 0.018, cap.2 + 0.018),
            tones.1,
            0.92,
            target,
        );
    }

    fn stick_cap(&self, rig: &RigFrame<'_>, fwd_c: f32, tilt: f32, axis: LeverAxis) -> Vec3 {
        let (df, dl, dz) = axis.direction(tilt);
        rig.point(fwd_c + df * 0.250, -0.855 + dl * 0.250, self.ground_top + 0.985 + dz * 0.250)
    }

    pub(super) fn control_anchor(&self, rig: &RigFrame<'_>, stick: RigJoystick) -> Vec3 {
        match stick {
            RigJoystick::Hoist => self.stick_cap(rig, -0.20, self.tilts[0], LeverAxis::ForeAft),
            RigJoystick::Reach => self.stick_cap(rig, 0.00, self.tilts[1], LeverAxis::ForeAft),
            RigJoystick::Slew => self.stick_cap(rig, 0.20, self.tilts[2], LeverAxis::Lateral),
            RigJoystick::MagLock => rig.point(0.0, -0.975, self.ground_top + 0.960),
        }
    }

    pub(super) fn terminal_screen(&self, rig: &RigFrame<'_>) -> (crate::relief::CockpitScreen, bool) {
        let z0 = self.ground_top;
        let lat_axis = (rig.point(0.0, 1.0, 0.0) - rig.point(0.0, 0.0, 0.0)).normalize_or_zero();
        let up_axis = (rig.point(0.0, 0.0, 1.0) - rig.point(0.0, 0.0, 0.0)).normalize_or_zero();
        let fwd_axis = (rig.point(1.0, 0.0, 0.0) - rig.point(0.0, 0.0, 0.0)).normalize_or_zero();
        let right_axis = lat_axis.cross(up_axis).normalize_or_zero();
        let hoist_on_right = fwd_axis.dot(right_axis) < 0.0;
        let width = 0.68_f32;
        let bottom_mid = rig.point(0.0, -0.748, z0 + 1.38);
        let top_mid = rig.point(0.0, -0.774, z0 + 1.72);
        let bl = bottom_mid - right_axis * (width * 0.5);
        let up_span = top_mid - bottom_mid;
        let right_span = right_axis * width;
        let aspect = width / up_span.length().max(0.01);
        (crate::relief::CockpitScreen::new(bl, right_span, up_span, aspect), hoist_on_right)
    }

    pub(super) fn hit_joystick(&self, rig: &RigFrame<'_>, eye: Vec3, dir: Vec3) -> Option<RigJoystick> {
        let (orig, ray) = rig.to_local_ray(eye, dir);
        let z0 = self.ground_top;
        let button_hit = self
            .ray_box(orig, ray, (-0.115, 0.115), (-1.055, -0.920), (z0 + 0.82, z0 + 1.05))
            .map(|t| (t, RigJoystick::MagLock));
        let candidates = [
            (RigJoystick::Hoist, (-0.36, -0.105)),
            (RigJoystick::Reach, (-0.095, 0.095)),
            (RigJoystick::Slew, (0.105, 0.36)),
        ];
        candidates
            .into_iter()
            .filter_map(|(stick, fx)| self.ray_box(orig, ray, fx, (-0.94, -0.64), (z0 + 0.96, z0 + 1.38)).map(|t| (t, stick)))
            .chain(button_hit)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, stick)| stick)
    }

    fn ray_box(&self, o: (f32, f32, f32), d: (f32, f32, f32), bx: (f32, f32), by: (f32, f32), bz: (f32, f32)) -> Option<f32> {
        let (mut t_min, mut t_max) = (0.0_f32, MAX_DESK_REACH);
        for (org, dir, (lo, hi)) in [(o.0, d.0, bx), (o.1, d.1, by), (o.2, d.2, bz)] {
            if dir.abs() < 1e-6 {
                if org < lo || org > hi {
                    return None;
                }
            } else {
                let (t0, t1) = ((lo - org) / dir, (hi - org) / dir);
                t_min = t_min.max(t0.min(t1));
                t_max = t_max.min(t0.max(t1));
                if t_min > t_max {
                    return None;
                }
            }
        }
        (t_max >= 0.0 && t_min <= MAX_DESK_REACH).then_some(t_min)
    }
}

impl RigPart for ControlDesk {
    fn emit(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let z0 = self.ground_top;
        rig.emit_prism((-0.34, 0.34), (-0.98, -0.64), (z0 + 0.14, z0 + 0.22), PLINTH_STEEL, PLINTH_STEEL, target);
        rig.emit_prism((-0.30, 0.30), (-0.93, -0.68), (z0 + 0.22, z0 + 0.84), TRUSS_DARK, TRUSS_DARK, target);
        rig.emit_prism((-0.315, -0.295), (-0.91, -0.70), (z0 + 0.62, z0 + 0.72), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((0.295, 0.315), (-0.91, -0.70), (z0 + 0.62, z0 + 0.72), HAZARD_AMBER, HAZARD_SHADE, target);
        rig.emit_prism((-0.35, 0.35), (-0.99, -0.66), (z0 + 0.84, z0 + 0.96), TRUSS_ALLOY, TRUSS_DARK, target);
        // Twin vertical risers lifting the eye-level shipyard operator display cleanly above the joysticks.
        for side in [-0.30_f32, 0.30] {
            rig.emit_prism((side - 0.028, side + 0.028), (-0.73, -0.67), (z0 + 0.96, z0 + 1.37), TRUSS_DARK, TRUSS_ALLOY, target);
        }
        // Eye-level digital display housing framed in dark shipyard steel directly in front of the lattice mast.
        rig.emit_prism((-0.36, 0.36), (-0.745, -0.665), (z0 + 1.35, z0 + 1.75), PLINTH_STEEL, TRUSS_DARK, target);
        let accent = if self.locked { AMBER_GLOW } else { CYAN_GLOW };
        rig.emit_glow_cube((-0.34, 0.34), (-0.748, -0.742), (z0 + 1.725, z0 + 1.745), accent, 0.92, target);
        self.emit_joystick(rig, -0.20, self.tilts[0], LeverAxis::ForeAft, (HAZARD_AMBER, AMBER_GLOW), target);
        self.emit_joystick(rig, 0.00, self.tilts[1], LeverAxis::ForeAft, (TRUSS_BRIGHT, CYAN_GLOW), target);
        self.emit_joystick(rig, 0.20, self.tilts[2], LeverAxis::Lateral, (EMERALD_GRIP, EMERALD_GLOW), target);
        self.emit_clamp_button(rig, target);
    }
}
