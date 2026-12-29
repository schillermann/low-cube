mod catalog;
mod codec;
mod record;
mod rig;
mod stance;

use crate::{BlockMedium, CompanionPresence, CraftBlueprint, SurfaceFind};
pub use self::catalog::{RelicCatalog, RELIC_SLOT_COUNT};
pub use self::record::{SurvivorRecord, SurvivorWelcome};
pub use self::rig::{SuitRig, SuitSlot, EVA_JETPACK_CODE, G_VEST_CODE, MAG_BOOTS_CODE};
pub use self::stance::{StancePort, SurvivorLocus, SurvivorStance};

/// Authoritative per-survivor Space-Age inventory totals, equipped `(right, left)` palms, and worn `SuitRig` (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SatchelManifest {
    totals: [u32; RELIC_SLOT_COUNT],
    hands: (u8, u8),
    rig: SuitRig,
}

impl SatchelManifest {
    const CRANE_REPLENISH: [(u8, u32); 10] = [
        (14, 1), (21, 1), (11, 1), (19, 6), (20, 4), (10, 1), (9, 1), (13, 8), (12, 2), (15, 2),
    ];

    /// Space-Age rocket parts: `PhosphorConsole`, `DockingRing`, `PropulsionBell`, `PropellantTank`, `ThermalFin`.
    const ROCKET_PARTS: [(u8, u32); 5] = [(35, 1), (36, 2), (38, 1), (39, 2), (40, 4)];

    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_rig(totals: [u32; RELIC_SLOT_COUNT], hands: (u8, u8), rig: SuitRig) -> Self {
        Self { totals, hands, rig }
    }

    /// Secondary constructor initializing a baseline un-upgraded `SuitRig::empty()`.
    pub const fn new(totals: [u32; RELIC_SLOT_COUNT], hands: (u8, u8)) -> Self {
        Self::with_rig(totals, hands, SuitRig::empty())
    }

    pub const fn empty() -> Self {
        Self::new([0; RELIC_SLOT_COUNT], (0, 0))
    }

    /// Space-Age starter kit equipping `CoreDrill` (`2`) in the right hand with `WeldTorch` (`66`) on the belt.
    pub fn starter_kit() -> Self {
        let mut totals = [0u32; RELIC_SLOT_COUNT];
        totals[2] = 1;
        totals[3] = 1;
        totals[8] = 1;
        totals[66] = 1;
        for (code, qty) in Self::CRANE_REPLENISH.into_iter().chain(Self::ROCKET_PARTS) {
            totals[code as usize] = qty;
        }
        Self::new(totals, (2, 0))
    }

    /// Parses server `[inventory] items`, stripping admin `SpawnStone`s (`code 23`) from guest starter kits.
    pub fn parse_server_kit(raw: &str, source: &str) -> Self {
        let trimmed = raw.trim().trim_start_matches('[').trim_end_matches(']').trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") || trimmed.eq_ignore_ascii_case("empty") {
            return Self::empty();
        }
        let mut totals = [0u32; RELIC_SLOT_COUNT];
        for entry in trimmed.split(',') {
            let token = entry.trim().trim_matches('"').trim_matches('\'').trim();
            if token.is_empty() {
                continue;
            }
            let (name_part, qty_part) = match token.split_once(':') {
                Some((n, q)) => (n.trim(), Some(q.trim())),
                None => (token, None),
            };
            if name_part.eq_ignore_ascii_case("none") || name_part.eq_ignore_ascii_case("empty") {
                continue;
            }
            let code = RelicCatalog::parse_token(name_part).unwrap_or_else(|| {
                panic!("Invalid starting inventory item '{name_part}' in {source}: unknown item identifier.")
            });
            let count = match qty_part {
                Some(raw_qty) => {
                    let n = raw_qty.parse::<i64>().unwrap_or_else(|_| {
                        panic!("Invalid item count '{raw_qty}' for '{name_part}' in {source}: expected integer >= 1.")
                    });
                    assert!(n >= 1, "Invalid item count '{raw_qty}' for '{name_part}' in {source}: minimum count is 1.");
                    n as u32
                }
                None => 1,
            };
            if RelicCatalog::new(code).guest_permitted() {
                totals[code as usize] = totals[code as usize].saturating_add(count);
            }
        }
        totals[2] = totals[2].max(1);
        totals[3] = totals[3].max(1);
        totals[8] = totals[8].max(1);
        Self::new(totals, (2, 0)).sanitized()
    }

    pub const fn count_of(&self, code: u8) -> u32 {
        if (code as usize) < RELIC_SLOT_COUNT { self.totals[code as usize] } else { 0 }
    }

    pub const fn held_codes(&self) -> (u8, u8) {
        self.hands
    }

    pub const fn suit_rig(&self) -> SuitRig {
        self.rig
    }

    pub const fn with_suit_rig(mut self, rig: SuitRig) -> Self {
        self.rig = rig.sanitized();
        self
    }

    pub fn sanitized(mut self) -> Self {
        self.totals[0] = 0;
        self.totals[23] = 0;
        self.rig = self.rig.sanitized();
        let r = if RelicCatalog::new(self.hands.0).guest_permitted() && self.totals[self.hands.0 as usize] >= 1 {
            self.hands.0
        } else {
            0
        };
        let needed_l = 1 + u32::from(r != 0 && r == self.hands.1);
        let l = if RelicCatalog::new(self.hands.1).guest_permitted() && self.totals[self.hands.1 as usize] >= needed_l {
            self.hands.1
        } else {
            0
        };
        self.hands = (r, l);
        self
    }

    pub fn credit_code(&mut self, code: u8, qty: u32) {
        if RelicCatalog::new(code).guest_permitted() && qty > 0 {
            self.totals[code as usize] = self.totals[code as usize].saturating_add(qty);
        }
    }

    pub fn credit_medium(&mut self, medium: BlockMedium) {
        self.credit_code(RelicCatalog::from_medium(medium), 1);
    }

    pub fn credit_timber_felled(&mut self) {
        self.credit_code(5, 3);
    }

    pub fn credit_find(&mut self, find: SurfaceFind) {
        self.credit_code(RelicCatalog::from_find(find), 1);
    }

    pub fn deduct_code_if_present(&mut self, code: u8, qty: u32) {
        if code > 0 && (code as usize) < RELIC_SLOT_COUNT && qty > 0 {
            self.totals[code as usize] = self.totals[code as usize].saturating_sub(qty);
            *self = self.sanitized();
        }
    }

    pub fn deduct_medium_if_present(&mut self, medium: BlockMedium) {
        self.deduct_code_if_present(RelicCatalog::from_medium(medium), 1);
    }

    pub fn deduct_find_if_present(&mut self, find: SurfaceFind) {
        self.deduct_code_if_present(RelicCatalog::from_find(find), 1);
    }

    pub fn deduct_blueprint_if_present(&mut self, blueprint: &CraftBlueprint) {
        let mut counts = [0u32; RELIC_SLOT_COUNT];
        blueprint.tally_media(|m| {
            let c = RelicCatalog::from_medium(m) as usize;
            if c < RELIC_SLOT_COUNT {
                counts[c] = counts[c].saturating_add(1);
            }
        });
        for (c, qty) in counts.into_iter().enumerate() {
            if qty > 0 {
                self.deduct_code_if_present(c as u8, qty);
            }
        }
    }

    pub fn apply_recipe(&mut self, recipe_idx: u8) -> bool {
        let Some((product, batch_yield, ingredients)) = RelicCatalog::recipe_spec(recipe_idx) else {
            return false;
        };
        for (ing, needed) in ingredients {
            if needed > 0 && self.count_of(ing) < needed {
                return false;
            }
        }
        for (ing, needed) in ingredients {
            if needed > 0 {
                self.totals[ing as usize] -= needed;
            }
        }
        self.credit_code(product, batch_yield);
        *self = self.sanitized();
        if self.hands.0 == 0 && self.count_of(product) >= 1 + u32::from(self.hands.1 == product) {
            self.hands.0 = product;
        }
        true
    }

    pub fn consume_edible(&mut self, code: u8) -> bool {
        let idx = code as usize;
        if !RelicCatalog::new(code).expendable() || idx >= RELIC_SLOT_COUNT || self.totals[idx] == 0 {
            return false;
        }
        self.totals[idx] -= 1;
        *self = self.sanitized();
        true
    }

    pub fn reconcile_hands(&mut self, right: u8, left: u8) {
        self.hands = (right, left);
        *self = self.sanitized();
    }

    pub fn inventory_summary(&self) -> String {
        let mut entries = Vec::new();
        for code in 1..(RELIC_SLOT_COUNT as u8) {
            if !RelicCatalog::new(code).guest_permitted() {
                continue;
            }
            let qty = self.count_of(code);
            if qty > 0 {
                entries.push(format!("{}:{qty}", RelicCatalog::new(code).slug()));
            }
        }
        if entries.is_empty() {
            "empty".to_string()
        } else {
            entries.join(", ")
        }
    }

    pub fn reconcile_from_presence(&mut self, presence: CompanionPresence) {
        let (r, l) = presence.transfer(|_, _, _, attire| attire.held_codes());
        self.reconcile_hands(r, l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crediting_cantilever_rig_never_grants_free_vehicle_parts() {
        let mut manifest = SatchelManifest::empty();
        manifest.credit_medium(BlockMedium::CantileverRig);
        assert_eq!(manifest.count_of(RelicCatalog::from_medium(BlockMedium::CantileverRig)), 1);
        for (part, _) in SatchelManifest::CRANE_REPLENISH {
            assert_eq!(
                manifest.count_of(part),
                0,
                "Picking up a CantileverRig must never grant free part code {part}"
            );
        }
    }
}
