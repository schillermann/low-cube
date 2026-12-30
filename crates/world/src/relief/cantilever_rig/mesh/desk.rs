use glam::Vec3;
use crate::MeshTarget;
use super::super::walkway::{DESK_FWD, DESK_HEIGHT, DESK_LAT, PLINTH_HEIGHT};
use super::rig_frame::{
    AMBER_GLOW, CYAN_GLOW, EMERALD_GLOW, EMERALD_GRIP, HAZARD_AMBER, PLINTH_STEEL, RigFrame,
    RigPart, TRUSS_ALLOY, TRUSS_BRIGHT, TRUSS_DARK,
};

const MAX_DESK_REACH: f32 = 2.6;
const MAX_STICK_TILT_RAD: f32 = 0.48;
const STICK_FWD: f32 = 0.44;

/// Selected control joystick or docking clamp button on the crane's interior ground-level operator desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigJoystick {
    /// Left Amber joystick: raises (`+`) or lowers (`-`) the crane carriage & rocket.
    Hoist,
    /// Center Cyan joystick: extends (`+`) or retracts (`-`) the horizontal crane arm.
    Reach,
    /// Right Emerald joystick: slews the crane tower, boom & rocket in exact `90°` snap steps (`±90°`).
    Slew,
    /// Operator-facing illuminated Mag-Lock button: docks a nearby parked craft or undocks the clamped craft.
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
            Self::ForeAft => (sin_a, 0.0, cos_a),
            Self::Lateral => (0.0, -sin_a, cos_a),
        }
    }
}

/// Interior ground-level operator control desk oriented toward the crane arm (`+fwd`) (`4` fields).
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

    const fn floor_z(&self) -> f32 {
        self.ground_top + PLINTH_HEIGHT
    }

    fn emit_clamp_button(&self, rig: &RigFrame<'_>, target: &mut dyn MeshTarget) {
        let zf = self.floor_z();
        let (fwd_c, lat_c) = (DESK_FWD.0 + 0.015, 0.0_f32);
        let (bezel, cap, glow) = match self.clamp_lamp {
            ClampLamp::Docked => (HAZARD_AMBER, AMBER_GLOW, 0.94),
            ClampLamp::Idle => (TRUSS_ALLOY, CYAN_GLOW, 0.72),
        };
        rig.emit_prism(
            (fwd_c - 0.052, fwd_c + 0.052),
            (lat_c - 0.095, lat_c + 0.095),
            (zf + 0.72, zf + 0.855),
            PLINTH_STEEL,
            bezel,
            target,
        );
        rig.emit_glow_cube(
            (fwd_c - 0.058, fwd_c + 0.020),
            (lat_c - 0.068, lat_c + 0.068),
            (zf + 0.755, zf + 0.895),
            cap,
            glow,
            target,
        );
    }

    fn emit_joystick(
        &self,
        rig: &RigFrame<'_>,
        lat_c: f32,
        tilt: f32,
        axis: LeverAxis,
        tones: (Vec3, Vec3),
        target: &mut dyn MeshTarget,
    ) {
        let zf = self.floor_z();
        let pivot_z = zf + DESK_HEIGHT + 0.025;
        let (df, dl, dz) = axis.direction(tilt);
        let at_len = |r: f32| (STICK_FWD + df * r, lat_c + dl * r, pivot_z + dz * r);

        rig.emit_prism(
            (STICK_FWD - 0.062, STICK_FWD + 0.062),
            (lat_c - 0.062, lat_c + 0.062),
            (zf + DESK_HEIGHT, zf + DESK_HEIGHT + 0.045),
            PLINTH_STEEL,
            PLINTH_STEEL,
            target,
        );
        rig.emit_glow_cube(
            (STICK_FWD - 0.092, STICK_FWD - 0.070),
            (lat_c - 0.050, lat_c + 0.050),
            (zf + DESK_HEIGHT, zf + DESK_HEIGHT + 0.016),
            tones.1,
            0.92,
            target,
        );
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

    fn stick_cap(&self, rig: &RigFrame<'_>, lat_c: f32, tilt: f32, axis: LeverAxis) -> Vec3 {
        let (df, dl, dz) = axis.direction(tilt);
        rig.point(STICK_FWD + df * 0.250, lat_c + dl * 0.250, self.floor_z() + DESK_HEIGHT + 0.025 + dz * 0.250)
    }

    pub(super) fn control_anchor(&self, rig: &RigFrame<'_>, stick: RigJoystick) -> Vec3 {
        match stick {
            RigJoystick::Hoist => self.stick_cap(rig, 0.22, self.tilts[0], LeverAxis::ForeAft),
            RigJoystick::Reach => self.stick_cap(rig, 0.00, self.tilts[1], LeverAxis::ForeAft),
            RigJoystick::Slew => self.stick_cap(rig, -0.22, self.tilts[2], LeverAxis::Lateral),
            RigJoystick::MagLock => rig.point(DESK_FWD.0 + 0.015, 0.0, self.floor_z() + 0.83),
        }
    }

    pub(super) fn terminal_screen(&self, rig: &RigFrame<'_>) -> (crate::relief::CockpitScreen, bool) {
        let zf = self.floor_z();
        let (fwd_axis, lat_axis, up_axis) = rig.axes();
        let right_axis = fwd_axis.cross(up_axis).normalize_or_zero();
        let hoist_on_right = lat_axis.dot(right_axis) > 0.0;
        let width = 0.64_f32;
        let bottom_mid = rig.point(DESK_FWD.1 - 0.096, 0.0, zf + 1.06);
        let top_mid = rig.point(DESK_FWD.1 - 0.094, 0.0, zf + 1.375);
        let bl = bottom_mid - right_axis * (width * 0.5);
        let up_span = top_mid - bottom_mid;
        let right_span = right_axis * width;
        let aspect = width / up_span.length().max(0.01);
        (crate::relief::CockpitScreen::new(bl, right_span, up_span, aspect), hoist_on_right)
    }

    pub(super) fn hit_joystick(&self, rig: &RigFrame<'_>, eye: Vec3, dir: Vec3) -> Option<RigJoystick> {
        let (orig, ray) = rig.to_local_ray(eye, dir);
        let zf = self.floor_z();
        let button_hit = self
            .ray_box(orig, ray, (DESK_FWD.0 - 0.06, DESK_FWD.0 + 0.09), (-0.115, 0.115), (zf + 0.70, zf + 0.94))
            .map(|t| (t, RigJoystick::MagLock));
        let candidates = [
            (RigJoystick::Hoist, (0.105, 0.36)),
            (RigJoystick::Reach, (-0.095, 0.095)),
            (RigJoystick::Slew, (-0.36, -0.105)),
        ];
        candidates
            .into_iter()
            .filter_map(|(stick, ly)| {
                self.ray_box(orig, ray, (STICK_FWD - 0.14, STICK_FWD + 0.14), ly, (zf + DESK_HEIGHT - 0.04, zf + DESK_HEIGHT + 0.40))
                    .map(|t| (t, stick))
            })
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
        let zf = self.floor_z();
        rig.emit_prism(DESK_FWD, DESK_LAT, (zf, zf + 0.08), PLINTH_STEEL, PLINTH_STEEL, target);
        rig.emit_prism((DESK_FWD.0 + 0.04, DESK_FWD.1 - 0.04), (DESK_LAT.0 + 0.04, DESK_LAT.1 - 0.04), (zf + 0.08, zf + 0.84), TRUSS_DARK, TRUSS_DARK, target);
        rig.emit_prism(DESK_FWD, DESK_LAT, (zf + 0.84, zf + DESK_HEIGHT), TRUSS_ALLOY, TRUSS_DARK, target);
        for side in [-0.30_f32, 0.30] {
            rig.emit_prism((DESK_FWD.1 - 0.09, DESK_FWD.1 - 0.03), (side - 0.028, side + 0.028), (zf + DESK_HEIGHT, zf + 1.08), TRUSS_DARK, TRUSS_ALLOY, target);
        }
        // Compact angled telemetry display right below eye level so operator looks straight out at the crane arm & rocket.
        rig.emit_prism((DESK_FWD.1 - 0.09, DESK_FWD.1 - 0.02), (-0.34, 0.34), (zf + 1.04, zf + 1.40), PLINTH_STEEL, TRUSS_DARK, target);
        let accent = if self.locked { AMBER_GLOW } else { CYAN_GLOW };
        rig.emit_glow_cube((DESK_FWD.1 - 0.095, DESK_FWD.1 - 0.088), (-0.32, 0.32), (zf + 1.38, zf + 1.40), accent, 0.92, target);
        self.emit_joystick(rig, 0.22, self.tilts[0], LeverAxis::ForeAft, (HAZARD_AMBER, AMBER_GLOW), target);
        self.emit_joystick(rig, 0.00, self.tilts[1], LeverAxis::ForeAft, (TRUSS_BRIGHT, CYAN_GLOW), target);
        self.emit_joystick(rig, -0.22, self.tilts[2], LeverAxis::Lateral, (EMERALD_GRIP, EMERALD_GLOW), target);
        self.emit_clamp_button(rig, target);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use crate::block::GridCell;
    use crate::frame::SurfaceFrame;
    use super::{ClampLamp, ControlDesk, DESK_FWD, RigFrame, RigJoystick};

    #[test]
    fn terminal_screen_sits_in_front_of_housing_and_aligns_columns_over_sticks() {
        let desk = ControlDesk::new(0.0, false, [0.0; 3], ClampLamp::Idle);
        let housing_front = DESK_FWD.1 - 0.09;
        for frame in [
            SurfaceFrame::new(Vec3::X, Vec3::Z, Vec3::Y, 0.0),
            SurfaceFrame::new(Vec3::X, Vec3::Y, Vec3::Z, 0.0),
        ] {
            let rig = RigFrame::anchored(GridCell::new(0, 0), 0, &frame);
            let (screen, hoist_on_right) = desk.terminal_screen(&rig);
            for corner in screen.corners() {
                let (local, _) = rig.to_local_ray(corner, Vec3::X);
                assert!(
                    local.0 < housing_front - 0.002,
                    "Every terminal corner must sit in front of housing face ({housing_front}), got fwd={}",
                    local.0
                );
            }
            let hoist_side = (desk.control_anchor(&rig, RigJoystick::Hoist) - screen.center()).dot(screen.right_axis());
            assert_eq!(hoist_on_right, hoist_side > 0.0, "HOIST column must align vertically over physical Hoist stick");
        }
    }
}
