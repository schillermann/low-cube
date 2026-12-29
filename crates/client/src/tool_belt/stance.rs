use world::SatchelManifest;
use crate::attire::HeldRelic;

/// Polymorphic active industrial belt tool currently gripped in the survivor's hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeltTool {
    HandsFree,
    CoreDrill,
    WeldTorch,
    CoatGun,
}

impl BeltTool {
    pub const fn from_relic(relic: HeldRelic) -> Self {
        match relic {
            HeldRelic::CoreDrill => Self::CoreDrill,
            HeldRelic::WeldTorch => Self::WeldTorch,
            HeldRelic::CoatGun => Self::CoatGun,
            _ => Self::HandsFree,
        }
    }

    pub const fn drilling(self) -> bool {
        matches!(self, Self::CoreDrill)
    }

    pub const fn coating(self) -> bool {
        matches!(self, Self::CoatGun)
    }
}

/// Observed two-handed grip over a survivor's `SatchelManifest` (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct GripManifest {
    manifest: SatchelManifest,
}

impl GripManifest {
    const BELT_ORDER: [HeldRelic; 3] = [
        HeldRelic::CoreDrill,
        HeldRelic::WeldTorch,
        HeldRelic::CoatGun,
    ];

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(manifest: SatchelManifest) -> Self {
        Self { manifest }
    }

    /// Resolves the `HeldRelic` currently gripped in the specified hand (`side > 0.0` right, `side < 0.0` left).
    pub fn held_on_side(self, side: f32) -> HeldRelic {
        let (right, left) = self.manifest.held_codes();
        HeldRelic::from_code(if side > 0.0 { right } else { left })
    }

    /// Resolves the active standalone belt tool gripped in the right (or left) hand.
    pub fn active_belt_tool(self) -> BeltTool {
        let (right, left) = self.manifest.held_codes();
        let right_tool = BeltTool::from_relic(HeldRelic::from_code(right));
        if right_tool != BeltTool::HandsFree {
            right_tool
        } else {
            BeltTool::from_relic(HeldRelic::from_code(left))
        }
    }

    /// True when either hand currently grips `code`.
    pub fn holds_any(self, code: u8) -> bool {
        let (right, left) = self.manifest.held_codes();
        right == code || left == code
    }

    /// True strictly when the clicked hand (`side > 0.0` right, `side < 0.0` left) grips `tool_code`.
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

    /// Preserves only defensive left-hand gear or a stowed placeable block in the left hand.
    fn preserved_left(self) -> u8 {
        let (_, left) = self.manifest.held_codes();
        let relic = HeldRelic::from_code(left);
        if relic.offhand_defense() || relic.placeable_block() { left } else { 0 }
    }

    /// Preserves only a valid right-hand tool, clearing any stray non-tool right-hand item.
    fn clean_right(self) -> u8 {
        let (right, _) = self.manifest.held_codes();
        if HeldRelic::from_code(right).right_hand_tool() { right } else { 0 }
    }

    /// Cycles the right hand through owned belt tools (`CoreDrill` -> `WeldTorch` -> `CoatGun` -> `EmptyPalm`).
    pub fn cycle_belt_tool(self) -> (SatchelManifest, bool) {
        let (right, _) = self.manifest.held_codes();
        let current = HeldRelic::from_code(right);
        let clean_left = self.preserved_left();
        let start_idx = Self::BELT_ORDER.iter().position(|&tool| tool == current);
        let next_code = match start_idx {
            Some(idx) => Self::BELT_ORDER[(idx + 1)..]
                .iter()
                .find(|&&tool| self.manifest.count_of(tool.code()) > 0)
                .map_or(0, |tool| tool.code()),
            None => Self::BELT_ORDER
                .iter()
                .find(|&&tool| self.manifest.count_of(tool.code()) > 0)
                .map_or(0, |tool| tool.code()),
        };
        if right == next_code {
            return (self.manifest, false);
        }
        let mut updated = self.manifest;
        updated.reconcile_hands(next_code, clean_left);
        (updated, true)
    }

    /// Draws `tool_code` into the right hand if owned and not already drawn, preserving left-hand gear/block.
    pub fn draw_right_tool(self, tool_code: u8) -> (SatchelManifest, bool) {
        let (right, left) = self.manifest.held_codes();
        let clean_left = self.preserved_left();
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

    /// Equips a placeable block into the left hand while preserving any right-hand belt tool.
    pub fn equip_placeable_block(self, block_code: u8) -> (SatchelManifest, bool) {
        if self.manifest.count_of(block_code) == 0 {
            return (self.manifest, false);
        }
        let (_, left) = self.manifest.held_codes();
        if left == block_code {
            return (self.manifest, false);
        }
        let clean_right = self.clean_right();
        let mut updated = self.manifest;
        updated.reconcile_hands(clean_right, block_code);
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
