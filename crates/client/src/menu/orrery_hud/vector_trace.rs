use glam::Vec3;
use world::{MeshTarget, Quad};
use super::phosphor::PhosphorTone;

const PHOSPHOR_DEEP: Vec3 = PhosphorTone::GlassTint.color();
const PHOSPHOR_GREEN: Vec3 = PhosphorTone::NominalBeam.color();

/// `MeshTarget` decorator smoothly fading in the flight HUD during rocket engine boot-up (`2` fields).
pub struct VectorTraceTarget {
    quads: Vec<Quad>,
    progress: f32,
}

impl VectorTraceTarget {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(quads: Vec<Quad>, progress: f32) -> Self {
        Self { quads, progress }
    }

    pub fn new(progress: f32) -> Self {
        Self::from_parts(Vec::with_capacity(256), progress.clamp(0.0, 1.0))
    }

    fn smoothstep(&self, t: f32) -> f32 {
        let _ = self.progress;
        let c = t.clamp(0.0, 1.0);
        c * c * (3.0 - 2.0 * c)
    }

    fn phosphor_shade(&self, orig: Vec3) -> Vec3 {
        let _ = self.progress;
        let luma = (0.299 * orig.x + 0.587 * orig.y + 0.114 * orig.z).clamp(0.0, 1.0);
        if luma < 0.18 {
            PHOSPHOR_DEEP.lerp(PHOSPHOR_GREEN * 0.25, luma / 0.18)
        } else {
            let bright = ((luma - 0.18) / 0.82).sqrt();
            (PHOSPHOR_GREEN * (0.45 + 0.55 * bright)).min(Vec3::ONE)
        }
    }

    /// Flushes the smoothly faded-in flight HUD quads into `target`.
    pub fn flush(&self, target: &mut dyn MeshTarget) {
        let p = self.progress;
        let fade = self.smoothstep((p - 0.24) / 0.68);
        if fade <= 0.01 {
            return;
        }
        let color_mix = self.smoothstep((p - 0.68) / 0.30);
        for quad in &self.quads {
            let glow = quad.radiate(|g| g);
            let out = quad.transfer(|v0, v1, v2, v3, n, orig| {
                let tinted = self.phosphor_shade(orig).lerp(orig, color_mix) * fade;
                Quad::glowing(v0, v1, v2, v3, n, tinted, glow * fade)
            });
            target.push_quad(out);
        }
    }
}

impl MeshTarget for VectorTraceTarget {
    fn push_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use world::{MeshTarget, Quad};
    use super::VectorTraceTarget;

    struct FadeRecord(Vec<Vec3>);
    impl MeshTarget for FadeRecord {
        fn push_quad(&mut self, quad: Quad) {
            quad.transfer(|_, _, _, _, _, col| self.0.push(col));
        }
    }

    fn seed_hud(target: &mut dyn MeshTarget, count: usize) {
        for i in 0..count {
            let y = -0.4 + (i as f32) * 0.05;
            target.push_quad(Quad::glowing(
                Vec3::new(-0.1, y, 0.0),
                Vec3::new(0.1, y, 0.0),
                Vec3::new(0.1, y + 0.02, 0.0),
                Vec3::new(-0.1, y + 0.02, 0.0),
                Vec3::Z,
                Vec3::new(0.95, 0.40, 0.20),
                0.90,
            ));
        }
    }

    #[test]
    fn hud_waits_for_corner_expansion_then_fades_in_smoothly() {
        let mut early = VectorTraceTarget::new(0.10);
        seed_hud(&mut early, 8);
        let mut early_out = FadeRecord(Vec::new());
        early.flush(&mut early_out);
        assert!(early_out.0.is_empty(), "HUD body must wait while avionics corners expand");

        let mut mid = VectorTraceTarget::new(0.55);
        seed_hud(&mut mid, 8);
        let mut mid_out = FadeRecord(Vec::new());
        mid.flush(&mut mid_out);

        let mut done = VectorTraceTarget::new(1.0);
        seed_hud(&mut done, 8);
        let mut done_out = FadeRecord(Vec::new());
        done.flush(&mut done_out);

        assert_eq!(done_out.0.len(), 8);
        assert!(done_out.0[0].length() > mid_out.0[0].length());
    }
}
