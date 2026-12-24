use world::{SuitRig, SuitSlot};
use super::pose::TabletPresentation;

/// Active view tab inside the Expanse handheld inventory tablet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryTab {
    Cargo,
    EvaSuit,
}

impl InventoryTab {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Cargo => Self::EvaSuit,
            Self::EvaSuit => Self::Cargo,
        }
    }

    pub const fn eva_suit(self) -> bool {
        matches!(self, Self::EvaSuit)
    }
}

/// Immutable EVA suit equipment state, active tab, slot cursor, and 3D avatar turntable yaw (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigView {
    tab: InventoryTab,
    rig: SuitRig,
    slot_cursor: usize,
    avatar_yaw: f32,
}

impl RigView {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(tab: InventoryTab, rig: SuitRig, slot_cursor: usize, avatar_yaw: f32) -> Self {
        Self { tab, rig, slot_cursor, avatar_yaw }
    }

    pub const fn initial() -> Self {
        Self::new(InventoryTab::Cargo, SuitRig::empty(), 3, 0.35)
    }

    pub const fn tab(self) -> InventoryTab { self.tab }
    pub const fn rig(self) -> SuitRig { self.rig }
    pub const fn slot_cursor(self) -> usize { self.slot_cursor }
    pub const fn selected_slot(self) -> SuitSlot { SuitSlot::from_index(self.slot_cursor) }
    pub const fn avatar_yaw(self) -> f32 { self.avatar_yaw }

    pub const fn with_tab(self, tab: InventoryTab) -> Self {
        Self::new(tab, self.rig, self.slot_cursor, self.avatar_yaw)
    }

    pub const fn toggled_tab(self) -> Self {
        self.with_tab(self.tab.toggled())
    }

    pub const fn with_rig(self, rig: SuitRig) -> Self {
        Self::new(self.tab, rig.sanitized(), self.slot_cursor, self.avatar_yaw)
    }

    pub const fn stepped_slot(self, dy: i32) -> Self {
        let next = ((self.slot_cursor as i32) + dy).rem_euclid(4) as usize;
        Self::new(self.tab, self.rig, next, self.avatar_yaw)
    }

    pub fn turned_avatar(self, dx: i32) -> Self {
        let yaw = (self.avatar_yaw + (dx as f32) * 0.48).rem_euclid(core::f32::consts::TAU);
        Self::new(self.tab, self.rig, self.slot_cursor, yaw)
    }

    pub fn advance_spin(self, dt: f32) -> Self {
        if !self.tab.eva_suit() {
            return self;
        }
        let yaw = (self.avatar_yaw + dt * 0.42).rem_euclid(core::f32::consts::TAU);
        Self::new(self.tab, self.rig, self.slot_cursor, yaw)
    }
}

/// Visibility, active `RigView`, and two-phase tablet presentation state of the waist satchel tray.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrayState {
    Closed { satchel: TabletPresentation, external: TabletPresentation, rig: RigView },
    Open { satchel: TabletPresentation, external: TabletPresentation, rig: RigView },
}

impl TrayState {
    pub const fn stowed() -> Self {
        Self::Closed {
            satchel: TabletPresentation::stowed(),
            external: TabletPresentation::stowed(),
            rig: RigView::initial(),
        }
    }

    pub const fn open(self) -> bool {
        matches!(self, Self::Open { .. })
    }

    pub const fn rig_view(self) -> RigView {
        match self {
            Self::Closed { rig, .. } | Self::Open { rig, .. } => rig,
        }
    }

    pub const fn with_rig_view(self, next: RigView) -> Self {
        match self {
            Self::Closed { satchel, external, .. } => Self::Closed { satchel, external, rig: next },
            Self::Open { satchel, external, .. } => Self::Open { satchel, external, rig: next },
        }
    }

    pub const fn satchel_presentation(self) -> TabletPresentation {
        match self {
            Self::Closed { satchel, .. } | Self::Open { satchel, .. } => satchel,
        }
    }

    pub const fn arm_presentation(self) -> TabletPresentation {
        match self {
            Self::Closed { satchel, external, .. } | Self::Open { satchel, external, .. } => {
                satchel.dominant(external)
            }
        }
    }

    pub const fn tablet_visible(self) -> bool {
        self.satchel_presentation().tablet_visible(self.open())
    }

    pub const fn with_open(self, open: bool) -> Self {
        let (satchel, external, rig) = match self {
            Self::Closed { satchel, external, rig } | Self::Open { satchel, external, rig } => {
                (satchel, external, rig)
            }
        };
        if open {
            Self::Open { satchel, external, rig }
        } else {
            Self::Closed { satchel, external, rig }
        }
    }

    pub fn step(self, dt: f32) -> Self {
        match self {
            Self::Closed { satchel, external, rig } => Self::Closed {
                satchel: satchel.step_toward(false, dt),
                external,
                rig,
            },
            Self::Open { satchel, external, rig } => Self::Open {
                satchel: satchel.step_toward(true, dt),
                external,
                rig: rig.advance_spin(dt),
            },
        }
    }

    pub const fn with_external(self, external: TabletPresentation) -> Self {
        match self {
            Self::Closed { satchel, rig, .. } => {
                let next_satchel = if external.active() {
                    TabletPresentation::stowed()
                } else {
                    satchel
                };
                Self::Closed { satchel: next_satchel, external, rig }
            }
            Self::Open { satchel, rig, .. } => Self::Open { satchel, external, rig },
        }
    }
}
