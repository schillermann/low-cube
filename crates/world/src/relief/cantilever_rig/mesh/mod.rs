mod boom;
mod desk;
mod rig_frame;
mod tower;

use glam::Vec3;
use crate::MeshTarget;
use crate::block::GridCell;
use crate::frame::SurfaceFrame;
use self::boom::{BoomFloodlights, DockingFlange, LatticeBoom, SlewJoint, TwinKneeBrace};
use self::desk::ControlDesk;
pub use self::desk::{ClampLamp, DeskControlCue, RigJoystick};
use self::rig_frame::{RigFrame, RigPart};
use self::tower::{CellAnchorPad, HoistCarriage, LatticeMast, LaunchPlinth};

const BLOCK_STEP: f32 = GridCell::SPAN;

/// Instantaneous crane slew angle, lock state, operator joystick deflections, and Mag-Lock lamp (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct RigMotion {
    angle_rad: f32,
    locked: bool,
    tilts: [f32; 3],
    clamp_lamp: ClampLamp,
}

impl RigMotion {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_lamp(angle_rad: f32, locked: bool, tilts: [f32; 3], clamp_lamp: ClampLamp) -> Self {
        Self { angle_rad, locked, tilts, clamp_lamp }
    }

    pub const fn new(angle_rad: f32, locked: bool, tilts: [f32; 3]) -> Self {
        Self::with_lamp(angle_rad, locked, tilts, ClampLamp::Idle)
    }

    fn boom_frame<'a>(self, cell: GridCell, frame: &'a SurfaceFrame) -> RigFrame<'a> {
        RigFrame::anchored_at_angle(cell, self.angle_rad, frame)
    }

    const fn desk(self, ground_top: f32) -> ControlDesk {
        ControlDesk::new(ground_top, self.locked, self.tilts, self.clamp_lamp)
    }
}

/// Polyhedral 3D geometry of a Space-Age shipyard lattice docking crane (`Gittermast-Werft`, `4` fields).
pub struct RigGeometry {
    ground_top: f32,
    hoist_elev: f32,
    reach_steps: i32,
    motion: RigMotion,
}

impl RigGeometry {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_motion(ground_top: f32, hoist_elev: f32, reach_steps: i32, motion: RigMotion) -> Self {
        Self { ground_top, hoist_elev, reach_steps, motion }
    }

    /// Secondary constructor aligned to a discrete quarter-turn `turn` with centered joysticks.
    pub fn new(ground_top: f32, hoist_elev: f32, reach_steps: i32, turn: u8) -> Self {
        let motion = RigMotion::new(f32::from(turn & 3) * std::f32::consts::FRAC_PI_2, false, [0.0; 3]);
        Self::with_motion(ground_top, hoist_elev, reach_steps, motion)
    }

    /// Emits the stationary lattice tower + hoist carriage and the 360° rotatable slew-joint docking boom.
    pub fn emit(&self, cell: GridCell, frame: &SurfaceFrame, target: &mut dyn MeshTarget) {
        let tower_rig = RigFrame::anchored(cell, 0, frame);
        let pad = CellAnchorPad::new(cell, self.ground_top);
        pad.emit(&tower_rig, target);
        if self.reach_steps <= 0 {
            return;
        }
        let plinth = LaunchPlinth::new(self.ground_top);
        let desk = self.motion.desk(self.ground_top);
        let mast = LatticeMast::new(self.ground_top + 0.29, self.hoist_elev + 0.65);
        let carriage = HoistCarriage::new(self.hoist_elev);
        let stationary: [&dyn RigPart; 4] = [&plinth, &desk, &mast, &carriage];
        for part in stationary {
            part.emit(&tower_rig, target);
        }
        let boom_rig = self.motion.boom_frame(cell, frame);
        let arm_len = self.arm_len();
        let joint = SlewJoint::new(self.hoist_elev);
        let boom = LatticeBoom::new(self.hoist_elev, arm_len);
        let brace = TwinKneeBrace::new(self.ground_top, self.hoist_elev, arm_len);
        let flange = DockingFlange::new(self.hoist_elev, arm_len);
        let floods = BoomFloodlights::new(self.ground_top, self.hoist_elev, arm_len);
        let rotating: [&dyn RigPart; 5] = [&joint, &boom, &brace, &flange, &floods];
        for part in rotating {
            part.emit(&boom_rig, target);
        }
    }

    const fn arm_len(&self) -> f32 {
        (self.reach_steps as f32) * BLOCK_STEP - 0.25
    }

    /// Resolves the crane's two rotating directional boom floodlight beams aimed toward the rocket.
    pub fn floodlight_beams(&self, cell: GridCell, frame: &SurfaceFrame) -> [crate::CraneBeam; 2] {
        if self.reach_steps <= 0 {
            return [crate::CraneBeam::extinguished(); 2];
        }
        let boom_rig = self.motion.boom_frame(cell, frame);
        BoomFloodlights::new(self.ground_top, self.hoist_elev, self.arm_len()).beams(&boom_rig)
    }

    /// Resolves the eye-level shipyard operator display screen quad above the crane's three joysticks.
    pub fn terminal_screen(&self, cell: GridCell, frame: &SurfaceFrame) -> Option<(crate::relief::CockpitScreen, bool)> {
        if self.reach_steps <= 0 {
            return None;
        }
        let desk_rig = RigFrame::anchored(cell, 0, frame);
        Some(self.motion.desk(self.ground_top).terminal_screen(&desk_rig))
    }

    /// Tests whether a 3D sight ray aims at a crane desk control and returns both control kind and 3D world anchor.
    pub fn hit_joystick_anchor(
        &self,
        cell: GridCell,
        frame: &SurfaceFrame,
        eye: Vec3,
        dir: Vec3,
    ) -> Option<(RigJoystick, Vec3)> {
        let desk_rig = RigFrame::anchored(cell, 0, frame);
        let desk = self.motion.desk(self.ground_top);
        let stick = desk.hit_joystick(&desk_rig, eye, dir)?;
        Some((stick, desk.control_anchor(&desk_rig, stick)))
    }
}

#[cfg(test)]
mod tests;
