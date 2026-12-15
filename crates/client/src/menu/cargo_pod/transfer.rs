use world::{SatchelManifest, RELIC_SLOT_COUNT};
use crate::attire::HeldRelic;

/// User transfer action resolved from keyboard or pointer input on the Expanse `CargoPodPanel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CargoTransferAction {
    Idle,
    DepositStack(u8),
    WithdrawStack(u8),
    StowCargo,
    StowAll,
    TakeAll,
    Close,
}

/// Active column and row focus inside the Expanse `CargoPodPanel` (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabletFocus {
    pod_column: bool,
    row: usize,
}

impl TabletFocus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(pod_column: bool, row: usize) -> Self {
        Self { pod_column, row }
    }

    pub const fn initial() -> Self {
        Self::new(false, 0)
    }

    pub const fn on_column(self, pod_column: bool) -> bool {
        self.pod_column == pod_column
    }

    pub const fn highlights(self, pod_column: bool, idx: usize) -> bool {
        self.pod_column == pod_column && self.row == idx
    }

    pub const fn switched_column(self, pod_column: bool) -> Self {
        Self::new(pod_column, 0)
    }

    pub fn stepped_row(self, delta: isize, len: usize) -> Self {
        if len == 0 {
            return Self::new(self.pod_column, 0);
        }
        let next = ((self.row as isize) + delta).rem_euclid(len as isize) as usize;
        Self::new(self.pod_column, next)
    }

    pub(super) fn select_action(self, satchel: &[(HeldRelic, u32)], pod: &[(HeldRelic, u32)]) -> CargoTransferAction {
        let items = if self.pod_column { pod } else { satchel };
        let Some(&(relic, _)) = items.get(self.row.min(items.len().saturating_sub(1))) else {
            return CargoTransferAction::Idle;
        };
        if self.pod_column {
            CargoTransferAction::WithdrawStack(relic.code())
        } else {
            CargoTransferAction::DepositStack(relic.code())
        }
    }
}

/// Pure immutable satchel ↔ cargo-pod stack exchange (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CargoExchange {
    satchel: SatchelManifest,
    pod: SatchelManifest,
}

impl CargoExchange {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(satchel: SatchelManifest, pod: SatchelManifest) -> Self {
        Self { satchel, pod }
    }

    fn stowable(&self, code: u8) -> bool {
        !matches!(
            HeldRelic::from_code(code),
            HeldRelic::RigWrench
                | HeldRelic::SuitRadio
                | HeldRelic::VehicleBlueprint
                | HeldRelic::CarbideBore
                | HeldRelic::PlasmaCutter
                | HeldRelic::PigmentNozzle
                | HeldRelic::FieldCamera
        )
    }

    pub(super) fn applied(self, action: CargoTransferAction) -> (SatchelManifest, SatchelManifest, bool) {
        let (mut sat, mut pod) = (self.satchel, self.pod);
        match action {
            CargoTransferAction::Idle => return (sat, pod, false),
            CargoTransferAction::Close => return (sat, pod, true),
            CargoTransferAction::DepositStack(code) => {
                let qty = sat.count_of(code);
                if qty > 0 {
                    sat.deduct_code_if_present(code, qty);
                    pod.credit_code(code, qty);
                }
            }
            CargoTransferAction::WithdrawStack(code) => {
                let qty = pod.count_of(code);
                if qty > 0 {
                    pod.deduct_code_if_present(code, qty);
                    sat.credit_code(code, qty);
                }
            }
            CargoTransferAction::StowCargo => {
                for c in 1..RELIC_SLOT_COUNT {
                    let code = c as u8;
                    let qty = sat.count_of(code);
                    if qty > 0 && self.stowable(code) {
                        sat.deduct_code_if_present(code, qty);
                        pod.credit_code(code, qty);
                    }
                }
            }
            CargoTransferAction::StowAll => {
                for c in 1..RELIC_SLOT_COUNT {
                    let code = c as u8;
                    let qty = sat.count_of(code);
                    if qty > 0 {
                        sat.deduct_code_if_present(code, qty);
                        pod.credit_code(code, qty);
                    }
                }
            }
            CargoTransferAction::TakeAll => {
                for c in 1..RELIC_SLOT_COUNT {
                    let code = c as u8;
                    let qty = pod.count_of(code);
                    if qty > 0 {
                        pod.deduct_code_if_present(code, qty);
                        sat.credit_code(code, qty);
                    }
                }
            }
        }
        (sat, pod, false)
    }
}
