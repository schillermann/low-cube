use glam::Vec3;
use world::MeshTarget;
use crate::drive::EngineIgnition;
use crate::menu::visor_box::{AvionicsPhosphor, VisorAperture, VisorBox, VisorContent, VisorSpan};
use super::overlays::OpticOverlay;
use super::phosphor::PhosphorTone;

const WELL_HUD: Vec3 = PhosphorTone::GlassTint.color();
const RIM_HUD: Vec3 = PhosphorTone::SpineRule.color();
const CORNER_HUD: Vec3 = PhosphorTone::NominalBeam.color();

/// Thin named `VisorContent` adapter forwarding `VisorBox` emission to an inner `OpticOverlay` (`1` field).
struct OverlayContent<'a, O> {
    origin: &'a O,
}

impl<'a, O> OverlayContent<'a, O> {
    const fn new(origin: &'a O) -> Self {
        Self { origin }
    }
}

impl<O: OpticOverlay> VisorContent for OverlayContent<'_, O> {
    fn emit(&self, _aperture: VisorAperture, target: &mut dyn MeshTarget) {
        self.origin.emit(target);
    }
}

/// `OpticOverlay` decorator framing any inner HUD overlay via the unified `VisorBox` driven by `EngineIgnition` (`4` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct BootFrameOverlay<O> {
    origin: O,
    bounds: (f32, f32, f32, f32),
    ignition: EngineIgnition,
    inv_aspect: f32,
}

impl<O> BootFrameOverlay<O> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        origin: O,
        bounds: (f32, f32, f32, f32),
        ignition: EngineIgnition,
        inv_aspect: f32,
    ) -> Self {
        Self { origin, bounds, ignition, inv_aspect }
    }
}

impl<O: OpticOverlay> OpticOverlay for BootFrameOverlay<O> {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let aperture = match self.ignition {
            EngineIgnition::Offline => return,
            EngineIgnition::Online => VisorAperture::settled(),
            EngineIgnition::Booting(_) => VisorAperture::boot(self.ignition.progress()),
        };
        let (x0, y0, x1, y1) = self.bounds;
        let skin = AvionicsPhosphor::new(WELL_HUD, RIM_HUD, CORNER_HUD);
        let content = OverlayContent::new(&self.origin);
        VisorBox::new(VisorSpan::from_edges(x0, y0, x1, y1), aperture, &skin, self.inv_aspect)
            .emit(&content, target);
    }
}
