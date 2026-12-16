use glam::Vec3;
use world::{BlockMold, HologramProjection, MeshTarget, Quad, SurfaceCoat};
use super::super::super::limb::{AxialLimb, FacetedSolid, LimbFrame};
use super::super::HeldRelic;
use super::placard::{
    CoatEmblem, DeckGlyph, DoubleSidedGlyph, PickaxeEmblem, SpinningGlyph, SwayingPlacard,
};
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

/// Pure-OOP `DeckGlyph` decorator projecting four upward emitter filaments and elevating any glyph into `HoloBeamTarget` (`3` fields).
#[derive(Clone, Copy)]
struct DeckProngBeam<G> {
    origin: G,
    elevation: f32,
    tint: Vec3,
}

impl<G> DeckProngBeam<G> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(origin: G, elevation: f32, tint: Vec3) -> Self {
        Self { origin, elevation, tint }
    }
}

impl<G: DeckGlyph> DeckGlyph for DeckProngBeam<G> {
    fn emit_glyph(&self, deck_frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (tip_x, tip_y, tip_z) = RotaryChassis::HOLO_PRONG_TIP;
        let mut beam = HoloBeamTarget::new(self.tint, target);
        for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            AxialLimb::new(
                Vec3::new(sx * tip_x, tip_y, sz * tip_z),
                Vec3::new(sx * 0.015, 0.138, sz * 0.015),
                0.0014,
                0.0009,
                self.tint,
            )
            .emit(deck_frame, false, &mut beam);
        }
        let elevated = deck_frame.shifted(0.0, self.elevation, 0.0);
        self.origin.emit_glyph(&elevated, &mut beam);
    }
}

/// 3D relic miniature adapter implementing `DeckGlyph` for Construct-mode item holograms (`2` fields).
#[derive(Clone, Copy)]
struct RelicGlyph {
    relic: HeldRelic,
    mold: BlockMold,
}

impl RelicGlyph {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(relic: HeldRelic, mold: BlockMold) -> Self {
        Self { relic, mold }
    }
}

impl DeckGlyph for RelicGlyph {
    fn emit_glyph(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        self.relic.figure(self.mold).emit_gun_hologram(frame, target);
    }
}

/// Self-illuminated `MeshTarget` decorator preserving exact swatch colors at `ToolHologram::DECK_GLOW` (`1` field).
struct CoatGlassTarget<'a> {
    origin: &'a mut dyn MeshTarget,
}

impl<'a> CoatGlassTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(origin: &'a mut dyn MeshTarget) -> Self {
        Self { origin }
    }
}

impl MeshTarget for CoatGlassTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        let glass = quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, n, col, ToolHologram::DECK_GLOW)
        });
        self.origin.push_quad(glass);
    }
}

/// Holographic subject projected atop the Multi-Tool emitter deck: either a 3D item miniature or a 2D placard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeckSubject {
    RelicFigure { relic: HeldRelic, mold: BlockMold },
    ExcavatePlacard,
    CoatPlacard(SurfaceCoat),
}

/// Floating holographic projection hovering above the Multi-Tool gun's top emitter deck (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct ToolHologram {
    subject: DeckSubject,
    phase: f32,
    tint: Vec3,
}

impl ToolHologram {
    /// Emissive glow band reserved exclusively for Multi-Tool top-deck holograms and mode placards.
    pub const DECK_GLOW: f32 = 0.68;

    /// Industrial warning-amber tint distinguishing the 2D excavation placard from cyan Construct blueprints.
    pub const EXCAVATE_AMBER: Vec3 = Vec3::new(1.18, 0.80, 0.16);

    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn from_subject(subject: DeckSubject, phase: f32, tint: Vec3) -> Self {
        Self { subject, phase, tint }
    }

    /// Secondary constructor for a spinning 3D item miniature tinted with an explicit holographic color.
    pub const fn new(relic: HeldRelic, mold: BlockMold, spin: f32, tint: Vec3) -> Self {
        Self::from_subject(DeckSubject::RelicFigure { relic, mold }, spin, tint)
    }

    /// Secondary constructor coloring a 3D item hologram in electric cyan when ready or warm amber when ingredients lack.
    pub const fn for_readiness(relic: HeldRelic, mold: BlockMold, spin: f32, ready: bool) -> Self {
        let tint = if ready {
            Vec3::new(0.24, 0.94, 1.08)
        } else {
            Vec3::new(1.24, 0.72, 0.22)
        };
        Self::new(relic, mold, spin, tint)
    }

    /// Secondary constructor for the flat 2D swaying stylized-pickaxe warning sign active in Excavation mode.
    pub const fn excavate_placard(phase: f32) -> Self {
        Self::from_subject(DeckSubject::ExcavatePlacard, phase, Self::EXCAVATE_AMBER)
    }

    /// Secondary constructor for the flat 2D swaying pigment swatch placard active when `PigmentNozzle` is mounted.
    pub const fn coat_placard(coat: SurfaceCoat, phase: f32) -> Self {
        Self::from_subject(DeckSubject::CoatPlacard(coat), phase, Vec3::new(0.68, 0.94, 1.00))
    }

    /// True strictly when this projection yields to an armed Holo-Slate blueprint (Construct item holograms only).
    pub const fn yields_to_blueprint(self) -> bool {
        matches!(self.subject, DeckSubject::RelicFigure { .. })
    }

    /// Returns a copy of this hologram advanced to the given continuous animation `phase` in radians.
    pub const fn at_spin(self, phase: f32) -> Self {
        Self::from_subject(self.subject, phase, self.tint)
    }

    /// Emits the upward projection filaments and either the spinning 3D item or swaying 2D excavation sign atop the gun.
    pub fn emit_atop_gun(self, side: f32, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        if let DeckSubject::RelicFigure { relic, .. } = self.subject {
            if relic.free_palm() {
                return;
            }
        }
        let deck_frame = frame.shifted(-side * 0.025, 0.0, 0.054 + RotaryChassis::HOLO_DECK_Z_OFFSET);
        let mut projected = HologramProjection::new(target);
        match self.subject {
            DeckSubject::RelicFigure { relic, mold } => {
                DeckProngBeam::new(
                    SpinningGlyph::new(RelicGlyph::new(relic, mold), self.phase),
                    0.166,
                    self.tint,
                )
                .emit_glyph(&deck_frame, &mut projected);
            }
            DeckSubject::ExcavatePlacard => {
                DeckProngBeam::new(
                    DoubleSidedGlyph::new(SwayingPlacard::new(PickaxeEmblem::new(0.021), self.phase)),
                    0.156,
                    self.tint,
                )
                .emit_glyph(&deck_frame, &mut projected);
            }
            DeckSubject::CoatPlacard(coat) => {
                let (tip_x, tip_y, tip_z) = RotaryChassis::HOLO_PRONG_TIP;
                let mut glass = CoatGlassTarget::new(&mut projected);
                for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    AxialLimb::new(
                        Vec3::new(sx * tip_x, tip_y, sz * tip_z),
                        Vec3::new(sx * 0.015, 0.138, sz * 0.015),
                        0.0014,
                        0.0009,
                        self.tint,
                    )
                    .emit(&deck_frame, false, &mut glass);
                }
                let elevated = deck_frame.shifted(0.0, 0.156, 0.0);
                DoubleSidedGlyph::new(SwayingPlacard::new(CoatEmblem::new(0.021, coat), self.phase))
                    .emit_glyph(&elevated, &mut glass);
            }
        }
    }
}
