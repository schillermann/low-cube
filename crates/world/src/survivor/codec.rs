use super::catalog::{RelicCatalog, RELIC_SLOT_COUNT};
use super::{SatchelManifest, SuitRig, SuitSlot};

impl SatchelManifest {
    /// Equips an EVA suit gear item (`code`) from stowed inventory into its hardpoint, returning any prior item to inventory.
    pub fn equip_suit_code(&mut self, code: u8) -> bool {
        let Some(slot) = SuitSlot::for_relic_code(code) else {
            return false;
        };
        if self.count_of(code) == 0 || self.rig.code_in(slot) == code {
            return false;
        }
        let previous = self.rig.code_in(slot);
        self.deduct_code_if_present(code, 1);
        if previous > 0 {
            self.credit_code(previous, 1);
        }
        self.rig = self.rig.with_slot(slot, code);
        true
    }

    /// Unequips an EVA hardpoint `slot`, returning the worn gear item back into the survivor's stowed inventory.
    pub fn unequip_suit_slot(&mut self, slot: SuitSlot) -> bool {
        let previous = self.rig.code_in(slot);
        if previous == 0 {
            return false;
        }
        self.rig = self.rig.with_slot(slot, 0);
        self.credit_code(previous, 1);
        true
    }

    pub fn inscribe_sparse(&self, out: &mut Vec<u8>) {
        out.push(self.hands.0);
        out.push(self.hands.1);
        let non_zero = (1..RELIC_SLOT_COUNT)
            .filter(|&i| RelicCatalog::new(i as u8).guest_permitted() && self.totals[i] > 0)
            .count() as u8;
        let rig_flag = if self.rig.any_equipped() { 0x80 } else { 0x00 };
        out.push(non_zero | rig_flag);
        for code in 1..RELIC_SLOT_COUNT {
            if !RelicCatalog::new(code as u8).guest_permitted() {
                continue;
            }
            let qty = self.totals[code];
            if qty > 0 {
                out.push(code as u8);
                out.extend_from_slice(&qty.to_le_bytes());
            }
        }
        if self.rig.any_equipped() {
            self.rig.inscribe(out);
        }
    }

    pub fn decode_sparse(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 3 {
            return None;
        }
        let (r, l, raw_count) = (bytes[0], bytes[1], bytes[2]);
        let has_rig = (raw_count & 0x80) != 0;
        let count = (raw_count & 0x7F) as usize;
        let rig_bytes = if has_rig { 4 } else { 0 };
        if count >= RELIC_SLOT_COUNT || bytes.len() < 3 + count * 5 + rig_bytes {
            return None;
        }
        let mut totals = [0u32; RELIC_SLOT_COUNT];
        let mut cursor = 3;
        for _ in 0..count {
            let code = bytes[cursor];
            let qty = u32::from_le_bytes(bytes[cursor + 1..cursor + 5].try_into().ok()?);
            if RelicCatalog::new(code).guest_permitted() {
                totals[code as usize] = totals[code as usize].saturating_add(qty);
            }
            cursor += 5;
        }
        let rig = if has_rig {
            let parsed = SuitRig::decode(&bytes[cursor..cursor + 4])?;
            cursor += 4;
            parsed
        } else {
            SuitRig::empty()
        };
        Some((Self::with_rig(totals, (r, l), rig).sanitized(), cursor))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{SatchelManifest, SuitSlot, EVA_JETPACK_CODE, G_VEST_CODE, MAG_BOOTS_CODE};

    #[test]
    fn manifest_equips_unequips_and_roundtrips_suit_rig_sparse() {
        let mut manifest = SatchelManifest::empty();
        manifest.credit_code(17, 2);
        manifest.credit_code(16, 2);
        assert!(manifest.apply_recipe(48), "SuitFoundry recipe 48 must craft MagBoots");
        assert_eq!(manifest.count_of(MAG_BOOTS_CODE), 1);
        assert!(!manifest.suit_rig().mag_boots_equipped());

        assert!(manifest.equip_suit_code(MAG_BOOTS_CODE));
        assert_eq!(manifest.count_of(MAG_BOOTS_CODE), 0, "Equipped boots must move out of stowed inventory");
        assert!(manifest.suit_rig().mag_boots_equipped());

        manifest.credit_code(24, 4);
        manifest.credit_code(18, 2);
        manifest.credit_code(25, 2);
        assert!(manifest.apply_recipe(49), "SuitFoundry recipe 49 must craft EvaJetpack");
        assert!(manifest.equip_suit_code(EVA_JETPACK_CODE));
        assert!(manifest.suit_rig().jetpack_equipped());
        assert!(manifest.apply_recipe(50), "SuitFoundry recipe 50 must craft GCompressionVest");
        assert!(manifest.equip_suit_code(G_VEST_CODE));
        assert!(manifest.suit_rig().g_vest_equipped());

        let mut bytes = Vec::new();
        manifest.inscribe_sparse(&mut bytes);
        let (decoded, used) = SatchelManifest::decode_sparse(&bytes).expect("decode sparse with rig");
        assert_eq!(used, bytes.len());
        assert_eq!(decoded, manifest);

        assert!(manifest.unequip_suit_slot(SuitSlot::Boots));
        assert!(!manifest.suit_rig().mag_boots_equipped());
        assert_eq!(manifest.count_of(MAG_BOOTS_CODE), 1, "Unequipped boots must return to inventory");
    }

    #[test]
    fn earth_alloy_hull_crafts_from_iron_and_copper_and_roundtrips_sparse() {
        let mut manifest = SatchelManifest::empty();
        manifest.credit_code(17, 2);
        manifest.credit_code(16, 1);
        assert!(manifest.apply_recipe(51), "Recipe 51 must forge 4 AlloyHull from IronOre + CopperOre");
        assert_eq!(manifest.count_of(34), 4);
        let mut bytes = Vec::new();
        manifest.inscribe_sparse(&mut bytes);
        let (decoded, used) = SatchelManifest::decode_sparse(&bytes).expect("decode sparse with AlloyHull");
        assert_eq!(used, bytes.len());
        assert_eq!(decoded.count_of(34), 4);
    }
}
