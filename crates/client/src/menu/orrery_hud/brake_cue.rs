use glam::Vec2;
use world::MeshTarget;
use crate::drive::BrakePhase;
use super::overlays::OpticOverlay;
use super::sight_stage::{COMPASS_RADIUS, HudSightStage};

/// `OpticOverlay` decorator displaying self-explanatory braking phases above the compass ring (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct BrakeCueOverlay<O> {
    origin: O,
    stage: HudSightStage,
    phase: BrakePhase,
    main_throttle: f32,
}

impl<O> BrakeCueOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        origin: O,
        stage: HudSightStage,
        phase: BrakePhase,
        main_throttle: f32,
    ) -> Self {
        Self { origin, stage, phase, main_throttle }
    }
}

impl<O: OpticOverlay> OpticOverlay for BrakeCueOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
        let pen = self.stage.pen();
        self.phase.present(self.main_throttle, |label, color| {
            pen.emit_anchor_caption(
                &label,
                Vec2::new(0.0, COMPASS_RADIUS + 0.058),
                (0.0046, 0.0066),
                color,
                target,
            );
        });
    }
}
