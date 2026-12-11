use world::{BlockMold, SatchelManifest, SurfaceCoat};
use crate::attire::HeldRelic;
use super::coat_action::CoatAction;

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

/// Which hand (`Right` or `Left`) grips or remembers the ambidextrous EVA Multi-Tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolHand {
    Right,
    Left,
}

/// Immutable posture combining active Multi-Tool mode, remembered grip hand, and coat action (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolPosture {
    mode: ToolMode,
    preferred_hand: ToolHand,
    coat: CoatAction,
}

impl ToolPosture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_coat(mode: ToolMode, preferred_hand: ToolHand, coat: CoatAction) -> Self {
        Self { mode, preferred_hand, coat }
    }

    /// Secondary constructor initializing `ToolPosture` with matte-black `SurfaceCoat::Charcoal`.
    pub const fn new(mode: ToolMode, preferred_hand: ToolHand) -> Self {
        Self::with_coat(mode, preferred_hand, CoatAction::apply(SurfaceCoat::Charcoal))
    }

    /// Secondary constructor initializing `Excavate` mode with the given preferred hand.
    pub const fn excavating(preferred_hand: ToolHand) -> Self {
        Self::new(ToolMode::Excavate, preferred_hand)
    }

    pub const fn stance(self, drawn: bool) -> ToolStance {
        ToolStance::observed(drawn, self.mode)
    }

    pub const fn coat(self) -> SurfaceCoat {
        self.coat.effective_coat()
    }

    pub const fn toggled_coat_action(self) -> Self {
        Self::with_coat(self.mode, self.preferred_hand, self.coat.toggled())
    }

    pub fn cycled_owned_coat(self, delta: i32, manifest: &SatchelManifest) -> Self {
        Self::with_coat(self.mode, self.preferred_hand, self.coat.cycled_owned(delta, manifest))
    }

    pub fn reconciled_coat(self, manifest: &SatchelManifest) -> Self {
        Self::with_coat(self.mode, self.preferred_hand, self.coat.reconciled(manifest))
    }

    pub fn picked_coat(self, sampled: SurfaceCoat, manifest: &SatchelManifest) -> Option<Self> {
        self.coat
            .picked(sampled, manifest)
            .map(|next| Self::with_coat(self.mode, self.preferred_hand, next))
    }

    pub const fn toggled_mode(self) -> Self {
        Self::with_coat(self.mode.toggled(), self.preferred_hand, self.coat)
    }

    pub const fn constructing(self) -> Self {
        Self::with_coat(ToolMode::Construct, self.preferred_hand, self.coat)
    }

    pub const fn with_observed_hand(self, observed: Option<ToolHand>) -> Self {
        match observed {
            Some(hand) => Self::with_coat(self.mode, hand, self.coat),
            None => self,
        }
    }

    pub const fn reset_excavate(self, observed: Option<ToolHand>) -> Self {
        match observed {
            Some(hand) => Self::with_coat(ToolMode::Excavate, hand, self.coat),
            None => Self::with_coat(ToolMode::Excavate, self.preferred_hand, self.coat),
        }
    }

    pub fn toggle_in(self, grip: GripManifest, tool_code: u8) -> (SatchelManifest, Self, bool) {
        let (updated, remembered, changed) = grip.toggle_tool(tool_code, self.preferred_hand);
        (updated, Self::with_coat(self.mode, remembered, self.coat), changed)
    }
}

/// Observed two-handed grip over a survivor's `SatchelManifest` (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct GripManifest {
    manifest: SatchelManifest,
}

impl GripManifest {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(manifest: SatchelManifest) -> Self {
        Self { manifest }
    }

    /// Returns whichever hand currently holds `tool_code`, preferring right if both do.
    pub fn active_hand(self, tool_code: u8) -> Option<ToolHand> {
        let (right, left) = self.manifest.held_codes();
        if right == tool_code {
            Some(ToolHand::Right)
        } else if left == tool_code {
            Some(ToolHand::Left)
        } else {
            None
        }
    }

    /// True strictly when the clicked hand (`side > 0.0` right, `side < 0.0` left) holds `tool_code`.
    pub fn holds_on_side(self, tool_code: u8, side: f32) -> bool {
        let (right, left) = self.manifest.held_codes();
        if side > 0.0 {
            right == tool_code
        } else {
            left == tool_code
        }
    }

    /// True strictly when the clicked hand (`side > 0.0` right, `side < 0.0` left) grips a handheld tool.
    pub fn holds_tool_on_side(self, side: f32) -> bool {
        let (right, left) = self.manifest.held_codes();
        let code = if side > 0.0 { right } else { left };
        HeldRelic::from_code(code).handheld_tool()
    }

    /// Holsters or draws `tool_code` on its active/preferred hand while preserving the other hand's item.
    pub fn toggle_tool(self, tool_code: u8, preferred: ToolHand) -> (SatchelManifest, ToolHand, bool) {
        let (right, left) = self.manifest.held_codes();
        let mut updated = self.manifest;
        if right == tool_code {
            updated.reconcile_hands(0, left);
            return (updated, ToolHand::Right, true);
        }
        if left == tool_code {
            updated.reconcile_hands(right, 0);
            return (updated, ToolHand::Left, true);
        }
        if self.manifest.count_of(tool_code) == 0 {
            return (self.manifest, preferred, false);
        }
        match preferred {
            ToolHand::Right => updated.reconcile_hands(tool_code, left),
            ToolHand::Left => updated.reconcile_hands(right, tool_code),
        }
        (updated, preferred, true)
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

    /// Returns the first placeable block available in the satchel and its cube `BlockMold`.
    pub fn selected_block(self) -> Option<(HeldRelic, BlockMold)> {
        for relic in HeldRelic::TRAY_ORDER {
            if relic.construct_block() && self.manifest.count_of(relic.code()) > 0 {
                return Some((relic, BlockMold::cube().in_medium(relic.block_medium())));
            }
        }
        None
    }
}
