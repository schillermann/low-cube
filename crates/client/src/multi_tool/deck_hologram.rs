use world::{MeshTarget, Quad};
use crate::attire::{SightMode, ToolHologram};
use crate::avatar::Avatar;
use super::stance::{SatchelBlockChoice, ToolStance};

/// Pure-OOP `MeshTarget` decorator keeping the Multi-Tool emitter deck dark outside Construct mode (`1` field).
pub struct DarkDeckTarget<'a> {
    origin: &'a mut dyn MeshTarget,
}

impl<'a> DarkDeckTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(origin: &'a mut dyn MeshTarget) -> Self {
        Self { origin }
    }
}

impl MeshTarget for DarkDeckTarget<'_> {
    fn push_quad(&mut self, quad: Quad) {
        if !quad.radiate(|g| (g - ToolHologram::DECK_GLOW).abs() < 0.01) {
            self.origin.push_quad(quad);
        }
    }
}

/// Stance-gated Multi-Tool emitter-deck hologram stage (`3` fields).
pub(super) struct StanceDeckStage<'a> {
    origin: &'a dyn Avatar,
    stance: ToolStance,
    coat: world::SurfaceCoat,
}

impl<'a> StanceDeckStage<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(origin: &'a dyn Avatar, stance: ToolStance, coat: world::SurfaceCoat) -> Self {
        Self { origin, stance, coat }
    }

    pub(super) fn emit_figure_with(
        &self,
        sight: Option<SightMode>,
        target: &mut dyn MeshTarget,
        emit_origin: impl FnOnce(&dyn Avatar, &mut dyn MeshTarget),
    ) {
        self.stance.dispatch_with(
            (self, target, emit_origin),
            |(stage, t, emit)| {
                let mut dark = DarkDeckTarget::new(t);
                emit(stage.origin, &mut dark);
            },
            |(stage, t, emit)| {
                let mut dark = DarkDeckTarget::new(t);
                emit(stage.origin, &mut dark);
                stage.emit_excavate_placard(sight, t);
            },
            |(stage, t, emit)| {
                emit(stage.origin, t);
                stage.emit_satchel_hologram(sight, t);
            },
        );
    }

    pub(super) fn emit_tool_hologram(
        &self,
        sight: Option<SightMode>,
        hologram: ToolHologram,
        target: &mut dyn MeshTarget,
    ) {
        self.stance.dispatch_with(
            (self, target),
            |_| {},
            |(stage, t)| {
                if stage.deck_ready() && !hologram.yields_to_blueprint() {
                    stage.origin.emit_tool_hologram(sight, hologram, t);
                }
            },
            |(stage, t)| {
                if stage.deck_ready() && hologram.yields_to_blueprint() {
                    stage.origin.emit_tool_hologram(sight, hologram, t);
                }
            },
        );
    }

    fn emit_excavate_placard(&self, sight: Option<SightMode>, target: &mut dyn MeshTarget) {
        if !self.deck_ready() {
            return;
        }
        let hologram = if self.origin.mounted_nozzle().coating_nozzle() {
            ToolHologram::coat_placard(self.coat, 0.0)
        } else {
            ToolHologram::excavate_placard(0.0)
        };
        self.origin.emit_tool_hologram(sight, hologram, target);
    }

    fn emit_satchel_hologram(&self, sight: Option<SightMode>, target: &mut dyn MeshTarget) {
        if !self.deck_ready() {
            return;
        }
        let Some((relic, mold)) = self
            .origin
            .selected_satchel_block()
            .or_else(|| SatchelBlockChoice::new(self.origin.snapshot_manifest()).selected_block())
        else {
            return;
        };
        let hologram = ToolHologram::for_readiness(relic, mold, 0.0, true);
        self.origin.emit_tool_hologram(sight, hologram, target);
    }

    fn deck_ready(&self) -> bool {
        !self.origin.satchel_open()
            && !self.origin.helm_occupied()
            && self.origin.tool_muzzle().is_some()
    }
}
