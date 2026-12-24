use super::catalog::RelicCatalog;

/// Authoritative relic code for craftable magnetic-lock EVA boots.
pub const MAG_BOOTS_CODE: u8 = 61;
/// Authoritative relic code for craftable cold-gas EVA jetpack.
pub const EVA_JETPACK_CODE: u8 = 62;
/// Authoritative relic code for craftable high-G torso compression vest.
pub const G_VEST_CODE: u8 = 63;

/// Body hardpoint slot on an astronaut's EVA pressure suit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SuitSlot {
    Head,
    Back,
    Torso,
    Boots,
}

impl SuitSlot {
    pub const ALL: [Self; 4] = [Self::Head, Self::Back, Self::Torso, Self::Boots];

    pub const fn index(self) -> usize {
        match self {
            Self::Head => 0,
            Self::Back => 1,
            Self::Torso => 2,
            Self::Boots => 3,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        Self::ALL[index % 4]
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Head => "HEAD",
            Self::Back => "BACK",
            Self::Torso => "TORSO",
            Self::Boots => "BOOTS",
        }
    }

    pub const fn baseline_caption(self) -> &'static str {
        match self {
            Self::Head => "STANDARD VISOR",
            Self::Back => "PLSS PACK",
            Self::Torso => "FLIGHT HARNESS",
            Self::Boots => "DECK SLIP-ONS",
        }
    }

    /// Resolves which EVA hardpoint slot accepts `relic_code`, if any.
    pub const fn for_relic_code(code: u8) -> Option<Self> {
        match code {
            MAG_BOOTS_CODE => Some(Self::Boots),
            EVA_JETPACK_CODE => Some(Self::Back),
            G_VEST_CODE => Some(Self::Torso),
            _ => None,
        }
    }
}

/// Immutable per-survivor worn EVA equipment hardpoints persisted across sessions (`4` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuitRig {
    head: u8,
    back: u8,
    torso: u8,
    boots: u8,
}

impl SuitRig {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(head: u8, back: u8, torso: u8, boots: u8) -> Self {
        Self { head, back, torso, boots }
    }

    /// Baseline un-upgraded pressure suit with zero extra equipment worn.
    pub const fn empty() -> Self {
        Self::new(0, 0, 0, 0)
    }

    pub const fn code_in(self, slot: SuitSlot) -> u8 {
        match slot {
            SuitSlot::Head => self.head,
            SuitSlot::Back => self.back,
            SuitSlot::Torso => self.torso,
            SuitSlot::Boots => self.boots,
        }
    }

    pub const fn with_slot(self, slot: SuitSlot, code: u8) -> Self {
        match slot {
            SuitSlot::Head => Self::new(code, self.back, self.torso, self.boots),
            SuitSlot::Back => Self::new(self.head, code, self.torso, self.boots),
            SuitSlot::Torso => Self::new(self.head, self.back, code, self.boots),
            SuitSlot::Boots => Self::new(self.head, self.back, self.torso, code),
        }
    }

    pub const fn any_equipped(self) -> bool {
        self.head != 0 || self.back != 0 || self.torso != 0 || self.boots != 0
    }

    pub const fn mag_boots_equipped(self) -> bool {
        self.boots == MAG_BOOTS_CODE
    }

    pub const fn jetpack_equipped(self) -> bool {
        self.back == EVA_JETPACK_CODE
    }

    pub const fn g_vest_equipped(self) -> bool {
        self.torso == G_VEST_CODE
    }

    pub const fn sanitized(self) -> Self {
        let head = if matches!(SuitSlot::for_relic_code(self.head), Some(SuitSlot::Head)) { self.head } else { 0 };
        let back = if matches!(SuitSlot::for_relic_code(self.back), Some(SuitSlot::Back)) { self.back } else { 0 };
        let torso = if matches!(SuitSlot::for_relic_code(self.torso), Some(SuitSlot::Torso)) { self.torso } else { 0 };
        let boots = if matches!(SuitSlot::for_relic_code(self.boots), Some(SuitSlot::Boots)) { self.boots } else { 0 };
        Self::new(head, back, torso, boots)
    }

    pub fn inscribe(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&[self.head, self.back, self.torso, self.boots]);
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 4 {
            return None;
        }
        Some(Self::new(bytes[0], bytes[1], bytes[2], bytes[3]).sanitized())
    }

    pub fn roster_summary(self) -> String {
        let mut parts = Vec::with_capacity(4);
        for slot in SuitSlot::ALL {
            let code = self.code_in(slot);
            if code > 0 {
                parts.push(format!("{}:{}", slot.label().to_ascii_lowercase(), RelicCatalog::new(code).slug()));
            }
        }
        parts.join(", ")
    }
}
