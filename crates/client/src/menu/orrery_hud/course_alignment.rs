use glam::Vec2;
use world::MeshTarget;
use crate::drive::{FlightKinematics, TransferArc};
use super::overlays::OpticOverlay;
use super::sight_stage::{COMPASS_RADIUS, HudSightStage};

/// `OpticOverlay` layer stamping traffic-light `ON TARGET` / `STEER TO AIM` / `FLIP TO BRAKE` guidance below the compass ring (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct CourseAlignmentOverlay {
    stage: HudSightStage,
    kinematics: FlightKinematics,
    arc: TransferArc,
}

impl CourseAlignmentOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        stage: HudSightStage,
        kinematics: FlightKinematics,
        arc: TransferArc,
    ) -> Self {
        Self { stage, kinematics, arc }
    }
}

impl OpticOverlay for CourseAlignmentOverlay {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let pen = self.stage.pen();
        let guidance = self.kinematics.burn_guidance(&self.arc);
        self.kinematics.transfer(|ship_pos, nose_axis, velocity| {
            let flight_vec = if velocity.length_squared() > 2.25 {
                velocity.normalize_or_zero()
            } else {
                nose_axis.normalize_or_zero()
            };
            let telemetry = self.arc.sample_telemetry(ship_pos, flight_vec);
            telemetry.transfer(|_, _, angle_deg, aligned| {
                let (col, text) = guidance.alignment_callout(nose_axis, angle_deg, aligned);
                pen.emit_anchor_caption(
                    &text,
                    Vec2::new(0.0, -COMPASS_RADIUS - 0.056),
                    (0.0044, 0.0064),
                    col,
                    target,
                );
            });
        });
    }
}
