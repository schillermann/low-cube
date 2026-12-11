use world::{SatchelManifest, SurfaceCoat};

/// Read-only pigment canister view over a survivor's `SatchelManifest` (`1` field).
#[derive(Clone, Copy)]
struct PigmentSatchel<'a> {
    manifest: &'a SatchelManifest,
}

impl<'a> PigmentSatchel<'a> {
    const fn new(manifest: &'a SatchelManifest) -> Self {
        Self { manifest }
    }

    fn owns(self, coat: SurfaceCoat) -> bool {
        coat.canister_code().is_some_and(|code| self.manifest.count_of(code) > 0)
    }

    fn first_owned(self) -> Option<SurfaceCoat> {
        SurfaceCoat::PIGMENTS.into_iter().find(|&c| self.owns(c))
    }

    fn next_owned(self, current: SurfaceCoat, delta: i32) -> Option<SurfaceCoat> {
        let owned: Vec<SurfaceCoat> = SurfaceCoat::PIGMENTS.into_iter().filter(|&c| self.owns(c)).collect();
        if owned.is_empty() {
            return None;
        }
        let pos = owned.iter().position(|&c| c == current).unwrap_or(0) as i32;
        Some(owned[(pos + delta).rem_euclid(owned.len() as i32) as usize])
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
        if coat.painted() { Self::Apply(coat) } else { Self::Apply(SurfaceCoat::Charcoal) }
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
            Self::Apply(coat) if satchel.owns(coat) => Self::Apply(coat),
            Self::Apply(coat) => satchel.first_owned().map_or(Self::Apply(coat), Self::Apply),
        }
    }

    pub fn cycled_owned(self, delta: i32, manifest: &SatchelManifest) -> Self {
        let current = match self { Self::Apply(c) | Self::Strip(c) => c };
        PigmentSatchel::new(manifest).next_owned(current, delta).map_or(self, Self::Apply)
    }

    pub fn picked(self, sampled: SurfaceCoat, manifest: &SatchelManifest) -> Option<Self> {
        let remembered = match self { Self::Apply(c) | Self::Strip(c) => c };
        if !sampled.painted() {
            return Some(Self::Strip(remembered));
        }
        PigmentSatchel::new(manifest).owns(sampled).then_some(Self::Apply(sampled))
    }
}
