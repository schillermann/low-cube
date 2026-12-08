mod slot;

pub use self::slot::SlotBurden;

/// Interface for any held item, slot stack, or stowed collection contributing physical mass to encumbrance.
pub trait CarryLoad {
    fn fold_burden(&self, acc: SatchelBurden) -> SatchelBurden;
}

/// Decorator combining two `CarryLoad` sources into a single composite burden load.
#[derive(Clone, Copy, Debug)]
pub struct JoinedLoad<A, B> {
    first: A,
    second: B,
}

impl<A, B> JoinedLoad<A, B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(first: A, second: B) -> Self {
        Self { first, second }
    }
}

impl<A: CarryLoad, B: CarryLoad> CarryLoad for JoinedLoad<A, B> {
    fn fold_burden(&self, acc: SatchelBurden) -> SatchelBurden {
        self.second.fold_burden(self.first.fold_burden(acc))
    }
}

/// Total carried mass across hands and stowed satchel compartments governing movement pace and hanging sack size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SatchelBurden {
    mass: u32,
}

impl SatchelBurden {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(mass: u32) -> Self {
        Self { mass }
    }

    pub const fn weightless() -> Self {
        Self::new(0)
    }

    pub(super) const fn added_mass(self, extra: u32) -> Self {
        Self::new(self.mass.saturating_add(extra))
    }

    /// Physical spacecraft ballast tonnage (`a = F / m`) contributed by carried satchel payload.
    pub fn ballast_tonnage(self) -> f32 {
        (self.mass as f32) * 0.16
    }

    pub fn scale_pace(self, unencumbered_pace: f32) -> f32 {
        if self.mass == 0 {
            unencumbered_pace
        } else {
            unencumbered_pace * (0.34 + 0.66 / (1.0 + (self.mass as f32) * 0.026))
        }
    }
}
