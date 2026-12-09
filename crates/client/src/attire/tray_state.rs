use super::pose::TabletPresentation;

/// Visibility and two-phase tablet presentation state of the waist satchel inspection tray.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrayState {
    Closed { satchel: TabletPresentation, external: TabletPresentation },
    Open { satchel: TabletPresentation, external: TabletPresentation },
}

impl TrayState {
    pub const fn stowed() -> Self {
        Self::Closed {
            satchel: TabletPresentation::stowed(),
            external: TabletPresentation::stowed(),
        }
    }

    pub const fn open(self) -> bool {
        matches!(self, Self::Open { .. })
    }

    pub const fn satchel_presentation(self) -> TabletPresentation {
        match self {
            Self::Closed { satchel, .. } | Self::Open { satchel, .. } => satchel,
        }
    }

    pub const fn arm_presentation(self) -> TabletPresentation {
        match self {
            Self::Closed { satchel, external } | Self::Open { satchel, external } => {
                satchel.dominant(external)
            }
        }
    }

    pub const fn tablet_visible(self) -> bool {
        self.satchel_presentation().tablet_visible(self.open())
    }

    pub const fn with_open(self, open: bool) -> Self {
        let (satchel, external) = match self {
            Self::Closed { satchel, external } | Self::Open { satchel, external } => {
                (satchel, external)
            }
        };
        if open {
            Self::Open { satchel, external }
        } else {
            Self::Closed { satchel, external }
        }
    }

    pub fn step(self, dt: f32) -> Self {
        match self {
            Self::Closed { satchel, external } => Self::Closed {
                satchel: satchel.step_toward(false, dt),
                external,
            },
            Self::Open { satchel, external } => Self::Open {
                satchel: satchel.step_toward(true, dt),
                external,
            },
        }
    }

    pub const fn with_external(self, external: TabletPresentation) -> Self {
        match self {
            Self::Closed { satchel, .. } => {
                let next_satchel = if external.active() {
                    TabletPresentation::stowed()
                } else {
                    satchel
                };
                Self::Closed { satchel: next_satchel, external }
            }
            Self::Open { satchel, .. } => Self::Open { satchel, external },
        }
    }
}
