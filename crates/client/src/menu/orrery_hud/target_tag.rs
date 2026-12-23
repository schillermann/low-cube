use glam::{Mat4, Vec2, Vec3};
use world::MeshTarget;
use crate::drive::{TOUCHDOWN_NODES, TouchdownTrace};
use crate::menu::glyph::PixelStamp;
use super::overlays::OpticOverlay;
use super::phosphor::{ClosureKinematics, PhosphorTone};
use super::sight_stage::{BELLY_GUARD_RADIUS, HudSightStage, WorldSight};

/// `OpticOverlay` layer projecting diegetic target distance and closing rate (`CLS`) directly
/// beneath the 3D target-lock brackets in space (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct TargetRangeTagOverlay {
    target_world: Vec3,
    view_proj: Mat4,
    kinematics_ux: (ClosureKinematics, f32),
}

impl TargetRangeTagOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        target_world: Vec3,
        view_proj: Mat4,
        kinematics: ClosureKinematics,
        inv_aspect: f32,
    ) -> Self {
        Self { target_world, view_proj, kinematics_ux: (kinematics, inv_aspect) }
    }
}

impl OpticOverlay for TargetRangeTagOverlay {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let clip = self.view_proj * self.target_world.extend(1.0);
        if clip.w <= 0.15 {
            return;
        }
        let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
        if nx.abs() > 1.06 || ny.abs() > 1.06 {
            return;
        }
        let (kin, ux) = self.kinematics_ux;
        let tone = kin.chevron_tone(34.0);
        let dist_y = (ny - 0.088).clamp(-0.92, 0.90);
        let rate_y = (dist_y - 0.044).clamp(-0.96, 0.86);
        PixelStamp::metric(0.0062, ux, tone.readout_core())
            .emit_centered(&kin.distance_label(), nx, dist_y, target);
        let cls = format!("CLS {}", kin.rate_label());
        PixelStamp::metric(0.0048, ux, tone.color())
            .emit_centered(&cls, nx, rate_y, target);
    }
}

/// `OpticOverlay` layer projecting diegetic lunar/planetary pad altitude (`ALT`) and sink rate
/// directly beneath the Belly-Camera touchdown marker (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct BellyAltitudeTagOverlay {
    stage: HudSightStage,
    trace: TouchdownTrace,
    kinematics: ClosureKinematics,
}

impl BellyAltitudeTagOverlay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        stage: HudSightStage,
        trace: TouchdownTrace,
        kinematics: ClosureKinematics,
    ) -> Self {
        Self { stage, trace, kinematics }
    }

    fn emit_at(&self, anchor: Vec2, target: &mut dyn MeshTarget) {
        let pen = self.stage.pen();
        let tone = self.kinematics.chevron_tone(12.5);
        let alt_label = format!("ALT {}", self.kinematics.distance_label());
        let rate_label = self.kinematics.rate_label();
        let alt_pt = pen.step_ndc(anchor, Vec2::new(0.0, -0.074));
        let rate_pt = pen.step_ndc(anchor, Vec2::new(0.0, -0.114));
        pen.emit_caption(&alt_label, alt_pt, (0.0042, 0.0060), tone.readout_core(), target);
        pen.emit_caption(&rate_label, rate_pt, (0.0034, 0.0048), tone.color(), target);
    }
}

impl OpticOverlay for BellyAltitudeTagOverlay {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let mut anchored = false;
        self.trace.visit_predicted(|fp| {
            fp.transfer(|trail, _, _, _| {
                let impact = trail[TOUCHDOWN_NODES - 1];
                let anchor = match self.stage.project_world(impact, BELLY_GUARD_RADIUS) {
                    WorldSight::OnScreen(ndc) => ndc,
                    WorldSight::OffScreen { rim_point, .. } => rim_point,
                };
                self.emit_at(anchor, target);
                anchored = true;
            });
        });
        if !anchored {
            let pen = self.stage.pen();
            let center = pen.step_ndc(Vec2::ZERO, Vec2::new(0.0, -0.02));
            let tone = self.kinematics.chevron_tone(12.5);
            let alt_label = format!("ALT {}", self.kinematics.distance_label());
            pen.emit_caption(&alt_label, pen.step_ndc(center, Vec2::new(0.0, -0.06)), (0.0042, 0.0060), tone.readout_core(), target);
            pen.emit_caption(&self.kinematics.rate_label(), pen.step_ndc(center, Vec2::new(0.0, -0.10)), (0.0034, 0.0048), PhosphorTone::NominalBeam.color(), target);
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};
    use world::{MeshTarget, Quad};
    use super::super::overlays::{OpticOverlay, OverlayLayers, TargetLockOverlay};
    use super::super::phosphor::ClosureKinematics;
    use super::TargetRangeTagOverlay;

    struct TagProbe {
        below_lock: usize,
    }
    impl MeshTarget for TagProbe {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|v0, _, v2, _, _, _| {
                if (v0.y + v2.y) * 0.5 < -0.06 {
                    self.below_lock += 1;
                }
            });
        }
    }

    #[test]
    fn diegetic_target_tag_emits_distance_and_closing_rate_below_lock_brackets() {
        let vp = Mat4::perspective_rh_gl(1.1, 16.0 / 9.0, 0.1, 500.0)
            * Mat4::look_to_rh(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        let tgt = Vec3::new(0.0, 0.0, -40.0);
        let locked = TargetLockOverlay::new(tgt, vp, 0.5625);
        let tagged = TargetRangeTagOverlay::new(tgt, vp, ClosureKinematics::new(315.0, -18.4), 0.5625);
        let mut probe = TagProbe { below_lock: 0 };
        let layers: [&dyn OpticOverlay; 2] = [&locked, &tagged];
        OverlayLayers::new(&layers).emit(&mut probe);
        assert!(probe.below_lock >= 12, "Diegetic tag must render distance and CLS rate beneath lock");
    }
}
