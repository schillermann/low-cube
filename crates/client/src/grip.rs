const RIGHT_HELD: u8 = 1;
const LEFT_HELD: u8 = 2;
const BOTH_HELD: u8 = RIGHT_HELD | LEFT_HELD;
const RIGHT_PLACE: u8 = 4;
const LEFT_PLACE: u8 = 8;
const ANY_PLACE: u8 = RIGHT_PLACE | LEFT_PLACE;
const RIGHT_DIG: u8 = 16;
const LEFT_DIG: u8 = 32;

/// Encapsulates dual-hand button press, deferred block placement, and Multi-Tool beam state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigGrip {
    mask: u8,
}

impl DigGrip {
    pub const fn idle() -> Self {
        Self { mask: 0 }
    }

    const fn hand_bit(side: f32) -> u8 {
        if side > 0.0 { RIGHT_HELD } else { LEFT_HELD }
    }

    pub const fn any_held(self) -> bool {
        (self.mask & BOTH_HELD) != 0
    }

    pub const fn held_on(self, side: f32) -> bool {
        (self.mask & Self::hand_bit(side)) != 0
    }

    pub const fn active_side(self) -> f32 {
        if (self.mask & RIGHT_HELD) != 0 { 1.0 } else { -1.0 }
    }

    pub const fn pending_place_any(self) -> bool {
        (self.mask & ANY_PLACE) != 0
    }

    pub const fn pending_place_side(self) -> f32 {
        if (self.mask & RIGHT_PLACE) != 0 { 1.0 } else { -1.0 }
    }

    pub const fn pending_place_on(self, side: f32) -> bool {
        (self.mask & (Self::hand_bit(side) << 2)) != 0
    }

    pub const fn with_pending_place(side: f32) -> Self {
        let b = Self::hand_bit(side);
        Self { mask: b | (b << 2) }
    }

    pub const fn with_dig_on(side: f32) -> Self {
        let b = Self::hand_bit(side);
        let dig_bit = if side > 0.0 { RIGHT_DIG } else { LEFT_DIG };
        Self {
            mask: b | dig_bit,
        }
    }
}
