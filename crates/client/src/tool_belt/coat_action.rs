use world::{CoatBlend, SatchelManifest, SurfaceCoat};

const PRIMARY_COAT_DOSE: u32 = 2;
const MIXED_HALF_DOSE: u32 = 1;

/// Pigment canister & live primary-color mixing view over a survivor's `SatchelManifest` (`1` private field).
#[derive(Clone, Copy)]
pub(super) struct PigmentSatchel<'a> {
    manifest: &'a SatchelManifest,
}

impl<'a> PigmentSatchel<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(manifest: &'a SatchelManifest) -> Self {
        Self { manifest }
    }

    fn owns_dose(self, coat: SurfaceCoat, dose: u32) -> bool {
        coat.canister_code().is_some_and(|code| self.manifest.count_of(code) >= dose)
    }

    pub(super) fn available(self, coat: SurfaceCoat) -> bool {
        match coat.blend() {
            CoatBlend::Strip => true,
            CoatBlend::Primary(base) => self.owns_dose(base, PRIMARY_COAT_DOSE),
            CoatBlend::Mixed(a, b) => {
                self.owns_dose(coat, PRIMARY_COAT_DOSE)
                    || (self.owns_dose(a, MIXED_HALF_DOSE) && self.owns_dose(b, MIXED_HALF_DOSE))
            }
        }
    }

    pub(super) fn spend(self, coat: SurfaceCoat) -> Option<SatchelManifest> {
        let mut updated = *self.manifest;
        match coat.blend() {
            CoatBlend::Strip => Some(updated),
            CoatBlend::Primary(base) => {
                let code = base.canister_code().filter(|_| self.owns_dose(base, PRIMARY_COAT_DOSE))?;
                updated.deduct_code_if_present(code, PRIMARY_COAT_DOSE);
                Some(updated)
            }
            CoatBlend::Mixed(a, b) => {
                if self.owns_dose(coat, PRIMARY_COAT_DOSE) {
                    let direct = coat.canister_code()?;
                    updated.deduct_code_if_present(direct, PRIMARY_COAT_DOSE);
                    return Some(updated);
                }
                if !self.owns_dose(a, MIXED_HALF_DOSE) || !self.owns_dose(b, MIXED_HALF_DOSE) {
                    return None;
                }
                updated.deduct_code_if_present(a.canister_code()?, MIXED_HALF_DOSE);
                updated.deduct_code_if_present(b.canister_code()?, MIXED_HALF_DOSE);
                Some(updated)
            }
        }
    }

    fn first_available(self) -> Option<SurfaceCoat> {
        SurfaceCoat::PIGMENTS.into_iter().find(|&c| self.available(c))
    }

    fn next_available(self, current: SurfaceCoat, delta: i32) -> Option<SurfaceCoat> {
        let ready: Vec<SurfaceCoat> = SurfaceCoat::PIGMENTS.into_iter().filter(|&c| self.available(c)).collect();
        if ready.is_empty() {
            return None;
        }
        let pos = ready.iter().position(|&c| c == current).unwrap_or(0) as i32;
        Some(ready[(pos + delta).rem_euclid(ready.len() as i32) as usize])
    }
}

/// Polymorphic pigment operation active when `COAT NOZZLE` is mounted (`Apply` color vs. `Strip` paint).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoatAction {
    Apply(SurfaceCoat),
    Strip(SurfaceCoat),
}

impl CoatAction {
    pub const fn apply(coat: SurfaceCoat) -> Self {
        assert!(coat.painted(), "CoatAction::apply requires a painted SurfaceCoat");
        Self::Apply(coat)
    }

    pub const fn effective_coat(self) -> SurfaceCoat {
        match self {
            Self::Apply(coat) => coat,
            Self::Strip(_) => SurfaceCoat::Bare,
        }
    }

    pub const fn toggled(self) -> Self {
        match self {
            Self::Apply(coat) => Self::Strip(coat),
            Self::Strip(coat) => Self::Apply(coat),
        }
    }

    pub fn reconciled(self, manifest: &SatchelManifest) -> Self {
        let satchel = PigmentSatchel::new(manifest);
        match self {
            Self::Strip(coat) => Self::Strip(coat),
            Self::Apply(coat) if satchel.available(coat) => Self::Apply(coat),
            Self::Apply(coat) => satchel.first_available().map_or(Self::Apply(coat), Self::Apply),
        }
    }

    pub fn cycled_owned(self, delta: i32, manifest: &SatchelManifest) -> Self {
        let current = match self { Self::Apply(c) | Self::Strip(c) => c };
        PigmentSatchel::new(manifest).next_available(current, delta).map_or(self, Self::Apply)
    }

    pub fn picked(self, sampled: SurfaceCoat, manifest: &SatchelManifest) -> Option<Self> {
        let remembered = match self { Self::Apply(c) | Self::Strip(c) => c };
        if !sampled.painted() {
            return Some(Self::Strip(remembered));
        }
        PigmentSatchel::new(manifest).available(sampled).then_some(Self::Apply(sampled))
    }
}
