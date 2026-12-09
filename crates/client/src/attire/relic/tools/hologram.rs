use glam::Vec3;
use world::{BlockMold, MeshTarget, Quad};
use super::super::super::limb::{AxialLimb, FacetedSolid, LimbFrame};
use super::super::HeldRelic;
use super::rotary_chassis::RotaryChassis;

/// Self-illuminated holographic `MeshTarget` decorator projecting gun-mounted miniatures without phantom point lights (`2` fields).
struct HoloBeamTarget<'a> {
    tint: Vec3,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> HoloBeamTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(tint: Vec3, origin: &'a mut dyn MeshTarget) -> Self {
        Self { tint, origin }
    }
}

impl<'a> MeshTarget for HoloBeamTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        let holo = quad.transfer(|v0, v1, v2, v3, n, col| {
            let luma = (col.x * 0.299 + col.y * 0.587 + col.z * 0.114).clamp(0.32, 1.0);
            Quad::glowing(v0, v1, v2, v3, n, self.tint * (0.68 + 0.58 * luma), ToolHologram::DECK_GLOW)
        });
        self.origin.push_quad(holo);
    }
}

/// Floating 3D holographic block projection hovering above the Multi-Tool gun's top emitter deck (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct ToolHologram {
    relic: HeldRelic,
    mold: BlockMold,
    spin: f32,
    tint: Vec3,
}

impl ToolHologram {
    /// Emissive glow band reserved exclusively for Multi-Tool top-deck block holograms.
    pub const DECK_GLOW: f32 = 0.68;

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(relic: HeldRelic, mold: BlockMold, spin: f32, tint: Vec3) -> Self {
        Self { relic, mold, spin, tint }
    }

    /// Secondary constructor coloring the hologram in electric cyan when ready or warm amber when ingredients lack.
    pub const fn for_readiness(relic: HeldRelic, mold: BlockMold, spin: f32, ready: bool) -> Self {
        let tint = if ready {
            Vec3::new(0.24, 0.94, 1.08)
        } else {
            Vec3::new(1.24, 0.72, 0.22)
        };
        Self::new(relic, mold, spin, tint)
    }

    /// Returns a copy of this hologram rotated to the given continuous `spin` angle in radians.
    pub const fn at_spin(self, spin: f32) -> Self {
        Self::new(self.relic, self.mold, spin, self.tint)
    }

    /// Emits the upward projection filaments and rotating 3D block hologram atop the Multi-Tool emitter deck.
    pub fn emit_atop_gun(self, side: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if !self.relic.placeable_block() || matches!(self.relic, HeldRelic::FieldCamera) {
            return;
        }
        let (gx, deck_z) = (-side * 0.025, 0.054 + RotaryChassis::HOLO_DECK_Z_OFFSET);
        let (tip_x, tip_y, tip_z) = RotaryChassis::HOLO_PRONG_TIP;
        let mut beam = HoloBeamTarget::new(self.tint, target);
        for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            AxialLimb::new(
                Vec3::new(gx + sx * tip_x, tip_y, deck_z + sz * tip_z),
                Vec3::new(gx + sx * 0.015, 0.138, deck_z + sz * 0.015),
                0.0014,
                0.0009,
                self.tint,
            )
            .emit(frame, false, &mut beam);
        }
        let holo_frame = frame.shifted(gx, 0.166, deck_z).yawed(self.spin);
        self.relic.figure(self.mold).emit_gun_hologram(&holo_frame, &mut beam);
    }
}
