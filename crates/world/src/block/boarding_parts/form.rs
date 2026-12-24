use super::super::mold::MoldArchetype;

/// Opening mechanism variant encoded as a `CockpitHatch` block form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HatchForm {
    /// Single-leaf Expanse plug-pocket hatch sliding sideways into an adjacent bulkhead bay.
    LateralPocket,
    /// Single-leaf rigid pressure hatch retracting inward and sinking into the floor pocket without hull protrusion.
    FloorPocket,
}

impl HatchForm {
    pub const fn from_code(code: u8) -> Self {
        match code {
            9..=17 => Self::FloorPocket,
            _ => Self::LateralPocket,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::LateralPocket => Self::FloorPocket,
            Self::FloorPocket => Self::LateralPocket,
        }
    }

    pub const fn prev(self) -> Self {
        self.next()
    }

    pub const fn sealed_archetype(self) -> MoldArchetype {
        match self {
            Self::LateralPocket => MoldArchetype::FullCube,
            Self::FloorPocket => MoldArchetype::GentleUpperWedge,
        }
    }
}

/// Immutable `CockpitHatch` form and discrete `0..=8` actuation stage (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HatchPose {
    form: HatchForm,
    stage: u8,
}

impl HatchPose {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(form: HatchForm, stage: u8) -> Self {
        Self { form, stage }
    }

    /// Secondary constructor for a sealed hatch of the given `HatchForm`.
    pub const fn sealed(form: HatchForm) -> Self {
        Self::new(form, 0)
    }

    /// Secondary constructor decoding a `MoldArchetype` code into its `HatchForm` and `0..=8` stage.
    pub const fn from_code(code: u8) -> Self {
        let form = HatchForm::from_code(code);
        let stage = match form {
            HatchForm::LateralPocket => match code {
                0 => 0,
                1 | 8 => 8,
                2..=7 => code - 1,
                _ => if code % 2 == 1 { 8 } else { 0 },
            },
            HatchForm::FloorPocket => code - 9,
        };
        Self::new(form, stage)
    }

    pub const fn form(self) -> HatchForm {
        self.form
    }

    pub const fn passable(self) -> bool {
        self.stage >= 5
    }

    /// Returns whether the hatch has been commanded open (`stage >= 1`), even while the leaf is still retracting.
    pub const fn unsealed(self) -> bool {
        self.stage >= 1
    }

    pub fn progress(self) -> f32 {
        match self.form {
            HatchForm::LateralPocket => match self.stage {
                0 => 0.0,
                1..=6 => (self.stage as f32) / 7.0,
                _ => 1.0,
            },
            HatchForm::FloorPocket => (self.stage.min(8) as f32) / 8.0,
        }
    }

    pub const fn at_stage(self, stage: u8) -> Self {
        let clamped = if stage > 8 { 8 } else { stage };
        Self::new(self.form, clamped)
    }

    pub const fn with_open(self, open: bool) -> Self {
        Self::new(self.form, if open { 8 } else { 0 })
    }

    pub const fn toggled(self) -> Self {
        self.with_open(!self.passable())
    }

    pub const fn step_toggle(archetype: MoldArchetype, delta: i32) -> MoldArchetype {
        if delta.rem_euclid(2) == 1 {
            Self::from_code(archetype.code()).toggled().archetype()
        } else {
            archetype
        }
    }

    pub const fn archetype(self) -> MoldArchetype {
        let code = match self.form {
            HatchForm::LateralPocket => match self.stage {
                0 => 0,
                1..=6 => self.stage + 1,
                _ => 8,
            },
            HatchForm::FloorPocket => 9 + if self.stage > 8 { 8 } else { self.stage },
        };
        MoldArchetype::from_code(code)
    }
}
