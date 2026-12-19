use std::f32::consts::TAU;
use glam::Vec3;
use world::{MeshTarget, Quad};

const LINEAR_DOSE_RATE: f32 = 0.022;
const QUADRATIC_DOSE_RATE: f32 = 0.010;
const RECOVERY_RATE: f32 = 0.14;
const CRITICAL_BURDEN: f32 = 0.50;

/// Sustained spacecraft proper-acceleration vascular tunnel vision, cumulative G-LOC burden, and warning pulse (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct HighGStrain {
    constriction: f32,
    burden: f32,
    pulse_phase: f32,
}

impl HighGStrain {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(constriction: f32, burden: f32, pulse_phase: f32) -> Self {
        Self { constriction, burden, pulse_phase }
    }

    pub const fn relaxed() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub const fn constriction(self) -> f32 {
        self.constriction
    }

    pub const fn collapsed(self) -> bool {
        self.burden >= 1.0
    }

    pub const fn warning_beat(self, previous: Self) -> bool {
        self.burden >= CRITICAL_BURDEN
            && (previous.burden < CRITICAL_BURDEN
                || (previous.pulse_phase as u32) < (self.pulse_phase as u32))
    }

    pub fn sustain_with_onset(self, proper_g: f32, onset_g: f32, dt: f32) -> Self {
        let step = dt.max(0.0);
        let excess = (proper_g - onset_g).max(0.0);
        let (next_burden, target, rate) = if excess > 0.0 {
            let dose_rate = LINEAR_DOSE_RATE * excess + QUADRATIC_DOSE_RATE * excess * excess;
            let burden = (self.burden + dose_rate * step).clamp(0.0, 1.0);
            let visual = ((excess / 5.0).clamp(0.0, 1.0) * 0.64).max(burden * 0.94);
            (burden, visual.clamp(0.0, 0.96), 1.65)
        } else {
            let burden = (self.burden - RECOVERY_RATE * step).max(0.0);
            (burden, (burden * 0.45).clamp(0.0, 0.96), 2.40)
        };
        let next = self.constriction + (target - self.constriction) * (rate * step).clamp(0.0, 1.0);
        let next_phase = if next_burden >= CRITICAL_BURDEN {
            self.pulse_phase + (1.4 + 1.6 * next_burden) * step
        } else {
            0.0
        };
        Self::new(next.clamp(0.0, 0.96), next_burden, next_phase)
    }

    pub fn fov_narrowing_rad(self) -> f32 {
        (28.0 * self.constriction).to_radians()
    }

    pub fn emit_tunnel_vision_for_aspect(self, aspect: f32, target: &mut dyn MeshTarget) {
        let c = self.constriction;
        if c <= 0.015 {
            return;
        }
        let ux = (1.0 / aspect.max(0.5)).clamp(0.25, 1.5);
        let b = self.burden.clamp(0.0, 1.0);
        let soft_inner = (0.82 * (1.0 - c)).max(0.06);
        let outer_r = (1.45 / ux).max(1.50);
        let (feather, edge_alpha) = (0.78 + 0.30 * c, (c * 1.38 + b * 0.18).clamp(0.0, 0.96));
        let alpha_at = |r: f32| {
            let u = ((r - soft_inner * 0.48) / feather).clamp(0.0, 1.0);
            (u * u * (3.0 - 2.0 * u) * edge_alpha).clamp(0.0, 1.0)
        };
        let (bands, segs) = (8usize, 28usize);
        for band in 0..bands {
            let (t0, t1) = ((band as f32) / (bands as f32), ((band + 1) as f32) / (bands as f32));
            let (r0, r1, tm) = (outer_r * t0, outer_r * t1, (t0 + t1) * 0.5);
            let (a0, a1) = (alpha_at(r0), alpha_at(r1).max(1e-4));
            let tint = (1.0 - tm * 0.72) * (0.06 + 0.10 * c + 0.12 * b);
            let col = Vec3::new(tint * (0.85 + 0.15 * b), tint * (0.30 * (1.0 - b)), tint * (0.45 * (1.0 - b)));
            let grad_norm = Vec3::new(r0 * ux, ((r1 - r0) * ux).max(1e-4), (a0 / a1).clamp(0.0, 1.0));
            for s in 0..segs {
                let (ang0, ang1) = ((s as f32) * TAU / (segs as f32), ((s + 1) as f32) * TAU / (segs as f32));
                let (c0, s0, c1, s1) = (ang0.cos(), ang0.sin(), ang1.cos(), ang1.sin());
                let (p0, p1) = (Vec3::new(c0 * r0 * ux, s0 * r0, 0.0), Vec3::new(c1 * r0 * ux, s1 * r0, 0.0));
                let (p2, p3) = (Vec3::new(c1 * r1 * ux, s1 * r1, 0.0), Vec3::new(c0 * r1 * ux, s0 * r1, 0.0));
                target.push_quad(Quad::glowing(p0, p1, p2, p3, grad_norm, col, -a1));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::posture::AvatarPosture;
    use super::HighGStrain;

    #[test]
    fn sub_threshold_load_never_collapses_and_recovers_after_spike() {
        let mut strain = HighGStrain::relaxed();
        for _ in 0..60 {
            strain = strain.sustain_with_onset(16.5, 13.5, 0.05);
        }
        assert!(!strain.collapsed() && strain.constriction() > 0.35);
        for _ in 0..200 {
            strain = strain.sustain_with_onset(1.0, 13.5, 0.05);
        }
        assert!(!strain.collapsed() && strain.constriction() < 0.01);
    }

    #[test]
    fn sustained_high_g_overdrive_ends_in_lethal_perish_and_juice_extends_survival() {
        let mut plain = AvatarPosture::crouching();
        let mut juiced = AvatarPosture::crouching();
        let mut plain_secs = 0.0;
        let mut juiced_secs = 0.0;
        for _ in 0..400 {
            if !plain.perished() {
                plain = plain.sustain_high_g(16.5, 4.0, 0.05);
                plain_secs += 0.05;
            }
            if !juiced.perished() {
                juiced = juiced.sustain_high_g(16.5, 13.5, 0.05);
                juiced_secs += 0.05;
            }
        }
        assert!(plain.perished(), "Sustained 16.5 G on plain seat must be fatal");
        assert!(juiced.perished(), "Sustained 16.5 G even with Crash-Couch Juice (13.5 G) must end fatally");
        assert!(juiced_secs > plain_secs * 4.0 && juiced_secs < 10.0);
    }

    #[test]
    fn standing_up_preserves_lingering_high_g_strain_instead_of_instant_reset() {
        let mut strained = AvatarPosture::crouching();
        for _ in 0..40 {
            strained = strained.sustain_high_g(16.5, 13.5, 0.05);
        }
        let stood = strained.stand_up_recovering(0.05);
        assert!(stood.cardiac_constriction() > 0.25, "Standing up must not instantly erase high-G burden");
    }

    #[test]
    fn critical_pre_blackout_burden_emits_warning_heartbeats_before_collapse() {
        let mut posture = AvatarPosture::crouching();
        let mut beats = 0u32;
        for _ in 0..200 {
            let prev = posture;
            posture = posture.sustain_high_g(16.5, 13.5, 0.05);
            if posture.strain_warning_beat(prev) {
                beats += 1;
            }
            if posture.perished() {
                break;
            }
        }
        assert!(posture.perished() && beats >= 5, "Expected >= 5 warning heartbeats before collapse, got {beats}");
    }
}
