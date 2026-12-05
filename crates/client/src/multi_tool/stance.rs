use world::{BlockMold, SatchelManifest};
use crate::attire::HeldRelic;

/// Active operating mode of the drawn EVA Multi-Tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolMode {
    Excavate,
    Construct,
}

impl ToolMode {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Excavate => Self::Construct,
            Self::Construct => Self::Excavate,
        }
    }
}

/// Three-state Multi-Tool stance uniting free hands (remembering last active mode) and drawn modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolStance {
    HandsFree { last_mode: ToolMode },
    Equipped(ToolMode),
}

impl ToolStance {
    /// Derives the live stance directly from `origin`'s held-tool truth and the remembered `ToolMode`.
    pub const fn observed(drawn: bool, mode: ToolMode) -> Self {
        if drawn {
            Self::Equipped(mode)
        } else {
            Self::HandsFree { last_mode: mode }
        }
    }

    pub const fn excavating_mode(self) -> bool {
        matches!(self, Self::Equipped(ToolMode::Excavate))
    }

    pub const fn constructing_mode(self) -> bool {
        matches!(self, Self::Equipped(ToolMode::Construct))
    }

    /// Polymorphic Tell-Don't-Ask dispatch across the three Multi-Tool stances with forwarded context.
    pub fn dispatch_with<C, R>(
        self,
        ctx: C,
        on_hands_free: impl FnOnce(C) -> R,
        on_excavate: impl FnOnce(C) -> R,
        on_construct: impl FnOnce(C) -> R,
    ) -> R {
        match self {
            Self::HandsFree { .. } => on_hands_free(ctx),
            Self::Equipped(ToolMode::Excavate) => on_excavate(ctx),
            Self::Equipped(ToolMode::Construct) => on_construct(ctx),
        }
    }
}

/// Resolves the active placeable block from a survivor's satchel for Construct mode (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct SatchelBlockChoice {
    manifest: SatchelManifest,
}

impl SatchelBlockChoice {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(manifest: SatchelManifest) -> Self {
        Self { manifest }
    }

    /// Returns the first placeable block available in the satchel and its default cube `BlockMold`.
    pub fn selected_block(self) -> Option<(HeldRelic, BlockMold)> {
        for relic in HeldRelic::TRAY_ORDER {
            if relic.placeable_block()
                && !matches!(relic, HeldRelic::FieldCamera | HeldRelic::VehicleBlueprint)
                && self.manifest.count_of(relic.code()) > 0
            {
                return Some((relic, BlockMold::cube().in_medium(relic.block_medium())));
            }
        }
        None
    }
}
