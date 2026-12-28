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

/// Immutable posture combining active Multi-Tool mode and coat action (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolPosture {
    mode: ToolMode,
    coat: CoatAction,
}

impl ToolPosture {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_coat(mode: ToolMode, coat: CoatAction) -> Self {
        Self { mode, coat }
    }

    /// Secondary constructor initializing `ToolPosture` with matte-black `SurfaceCoat::Charcoal`.
    pub const fn new(mode: ToolMode) -> Self {
        Self::with_coat(mode, CoatAction::apply(SurfaceCoat::Charcoal))
    }

    /// Secondary constructor initializing `Excavate` mode.
    pub const fn excavating() -> Self {
        Self::new(ToolMode::Excavate)
    }

    pub const fn stance(self, drawn: bool) -> ToolStance {
        ToolStance::observed(drawn, self.mode)
    }

    pub const fn coat(self) -> SurfaceCoat {
        self.coat.effective_coat()
    }

    pub const fn toggled_coat_action(self) -> Self {
        Self::with_coat(self.mode, self.coat.toggled())
    }

    pub fn cycled_owned_coat(self, delta: i32, manifest: &SatchelManifest) -> Self {
        Self::with_coat(self.mode, self.coat.cycled_owned(delta, manifest))
    }

    pub fn reconciled_coat(self, manifest: &SatchelManifest) -> Self {
        Self::with_coat(self.mode, self.coat.reconciled(manifest))
    }

    pub fn picked_coat(self, sampled: SurfaceCoat, manifest: &SatchelManifest) -> Option<Self> {
        self.coat
            .picked(sampled, manifest)
            .map(|next| Self::with_coat(self.mode, next))
    }

    pub const fn toggled_mode(self) -> Self {
        Self::with_coat(self.mode.toggled(), self.coat)
    }

    pub const fn constructing(self) -> Self {
        Self::with_coat(ToolMode::Construct, self.coat)
    }

    pub const fn reset_excavate(self) -> Self {
        Self::with_coat(ToolMode::Excavate, self.coat)
    }

    pub fn toggle_in(self, grip: GripManifest, tool_code: u8) -> (SatchelManifest, Self, bool) {
        let (updated, changed) = grip.toggle_right_tool(tool_code);
        (updated, self, changed)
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

    /// Resolves the `HeldRelic` currently gripped in the specified hand (`side > 0.0` right, `side < 0.0` left).
    pub fn held_on_side(self, side: f32) -> HeldRelic {
        let (right, left) = self.manifest.held_codes();
        HeldRelic::from_code(if side > 0.0 { right } else { left })
    }

    /// True when either hand currently grips `code`.
    pub fn holds_any(self, code: u8) -> bool {
        let (right, left) = self.manifest.held_codes();
        right == code || left == code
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

    /// True strictly when the clicked hand (`side > 0.0` right, `side < 0.0` left) is completely empty.
    pub fn palm_free_on_side(self, side: f32) -> bool {
        let (right, left) = self.manifest.held_codes();
        let code = if side > 0.0 { right } else { left };
        HeldRelic::from_code(code).free_palm()
    }

    /// True strictly when the clicked hand (`side > 0.0` right, `side < 0.0` left) grips a valid handheld tool.
    pub fn holds_tool_on_side(self, side: f32) -> bool {
        let (right, left) = self.manifest.held_codes();
        let code = if side > 0.0 { right } else { left };
        HeldRelic::from_code(code).fits_hand(side)
    }

    /// Preserves only defensive left-hand gear (e.g. shields), clearing any stray non-defensive left-hand item.
    fn defensive_left(self) -> u8 {
        let (_, left) = self.manifest.held_codes();
        if HeldRelic::from_code(left).offhand_defense() { left } else { 0 }
    }

    /// Preserves only the right-hand Multi-Tool, clearing any stray non-tool right-hand item.
    fn clean_right(self) -> u8 {
        let (right, _) = self.manifest.held_codes();
        if HeldRelic::from_code(right).right_hand_tool() { right } else { 0 }
    }

    /// Holsters or draws `tool_code` strictly in the right hand while preserving any defensive left-hand item.
    pub fn toggle_right_tool(self, tool_code: u8) -> (SatchelManifest, bool) {
        let (right, left) = self.manifest.held_codes();
        let clean_left = self.defensive_left();
        let mut updated = self.manifest;
        if right == tool_code || left == tool_code {
            updated.reconcile_hands(0, clean_left);
            return (updated, true);
        }
        if self.manifest.count_of(tool_code) == 0 {
            return (self.manifest, false);
        }
        updated.reconcile_hands(tool_code, clean_left);
        (updated, true)
    }

    /// Draws `tool_code` into the right hand if owned and not already drawn, preserving defensive left-hand gear.
    pub fn draw_right_tool(self, tool_code: u8) -> (SatchelManifest, bool) {
        let (right, left) = self.manifest.held_codes();
        let clean_left = self.defensive_left();
        if right == tool_code && left == clean_left {
            return (self.manifest, false);
        }
        if self.manifest.count_of(tool_code) == 0 {
            return (self.manifest, false);
        }
        let mut updated = self.manifest;
        updated.reconcile_hands(tool_code, clean_left);
        (updated, true)
    }

    /// Equips or stows defensive offhand gear (`offhand_defense`) strictly in the left hand.
    pub fn toggle_offhand_defense(self, defense_code: u8) -> (SatchelManifest, bool) {
        if !HeldRelic::from_code(defense_code).offhand_defense() {
            return (self.manifest, false);
        }
        let (_, left) = self.manifest.held_codes();
        let clean_right = self.clean_right();
        let mut updated = self.manifest;
        if left == defense_code {
            updated.reconcile_hands(clean_right, 0);
            return (updated, true);
        }
        if self.manifest.count_of(defense_code) == 0 {
            return (self.manifest, false);
        }
        updated.reconcile_hands(clean_right, defense_code);
        (updated, true)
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
