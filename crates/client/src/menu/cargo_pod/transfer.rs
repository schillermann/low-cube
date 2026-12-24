use world::{SatchelManifest, RELIC_SLOT_COUNT};
use crate::attire::HeldRelic;
use super::bay::StorageKind;

/// User transfer action resolved from keyboard or pointer input on the Expanse storage panel.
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

/// Active column and row focus inside the Expanse storage panel (`2` fields).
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

/// Pure immutable satchel ↔ container stack exchange enforcing per-container slot capacity (`3` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct CargoExchange {
    satchel: SatchelManifest,
    pod: SatchelManifest,
    kind: StorageKind,
}

impl CargoExchange {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(satchel: SatchelManifest, pod: SatchelManifest, kind: StorageKind) -> Self {
        Self { satchel, pod, kind }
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

    fn accepts_code(pod: &SatchelManifest, code: u8, limit: usize) -> bool {
        pod.count_of(code) > 0 || StorageKind::occupied_slots(pod) < limit
    }

    fn stow_filtered(&self, sat: &mut SatchelManifest, pod: &mut SatchelManifest, keep_tools: bool) {
        let limit = self.kind.slot_limit();
        // First pass: top up existing stacks so occupied slots absorb matching items before consuming new slots
        for existing_only in [true, false] {
            for c in 1..RELIC_SLOT_COUNT {
                let code = c as u8;
                let qty = sat.count_of(code);
                if qty == 0 || (keep_tools && !self.stowable(code)) {
                    continue;
                }
                let matches_pass = if existing_only {
                    pod.count_of(code) > 0
                } else {
                    Self::accepts_code(pod, code, limit)
                };
                if matches_pass {
                    sat.deduct_code_if_present(code, qty);
                    pod.credit_code(code, qty);
                }
            }
        }
    }

    pub(super) fn applied(self, action: CargoTransferAction) -> (SatchelManifest, SatchelManifest, bool) {
        let (mut sat, mut pod) = (self.satchel, self.pod);
        let limit = self.kind.slot_limit();
        match action {
            CargoTransferAction::Idle => return (sat, pod, false),
            CargoTransferAction::Close => return (sat, pod, true),
            CargoTransferAction::DepositStack(code) => {
                let qty = sat.count_of(code);
                if qty > 0 && Self::accepts_code(&pod, code, limit) {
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
            CargoTransferAction::StowCargo => self.stow_filtered(&mut sat, &mut pod, true),
            CargoTransferAction::StowAll => self.stow_filtered(&mut sat, &mut pod, false),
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

#[cfg(test)]
mod tests {
    use world::SatchelManifest;
    use super::{CargoExchange, CargoTransferAction, StorageKind};

    #[test]
    fn cabin_cabinet_caps_storage_at_four_slots_while_cargo_pod_holds_eight() {
        assert!(StorageKind::CabinCabinet.slot_limit() < StorageKind::CargoPod.slot_limit());
        let mut sat = SatchelManifest::empty();
        for code in [1u8, 4, 5, 6, 16, 17, 18, 24] {
            sat.credit_code(code, 3);
        }
        let (rem_cab, cab, _) = CargoExchange::new(sat, SatchelManifest::empty(), StorageKind::CabinCabinet)
            .applied(CargoTransferAction::StowAll);
        assert_eq!(StorageKind::occupied_slots(&cab), 4, "CabinCabinet must cap distinct stored stacks at 4");
        assert_eq!(StorageKind::occupied_slots(&rem_cab), 4, "Overflow stacks must remain safely in satchel");

        // Trying to deposit a 5th distinct stack is rejected; topping up an existing stack succeeds
        let extra_code = (1u8..30).find(|&c| rem_cab.count_of(c) > 0).unwrap();
        let existing_code = (1u8..30).find(|&c| cab.count_of(c) > 0).unwrap();
        let (rem2, cab2, _) = CargoExchange::new(rem_cab, cab, StorageKind::CabinCabinet)
            .applied(CargoTransferAction::DepositStack(extra_code));
        assert_eq!(cab2.count_of(extra_code), 0, "Full 4-slot CabinCabinet must reject a 5th stack type");
        assert_eq!(rem2.count_of(extra_code), 3);

        let mut top_up_sat = SatchelManifest::empty();
        top_up_sat.credit_code(existing_code, 2);
        let (_, cab3, _) = CargoExchange::new(top_up_sat, cab2, StorageKind::CabinCabinet)
            .applied(CargoTransferAction::DepositStack(existing_code));
        assert_eq!(cab3.count_of(existing_code), 5, "Full CabinCabinet must still stack into occupied slots");

        let (rem_pod, pod, _) = CargoExchange::new(sat, SatchelManifest::empty(), StorageKind::CargoPod)
            .applied(CargoTransferAction::StowAll);
        assert_eq!(StorageKind::occupied_slots(&pod), 8, "CargoPod must accommodate all 8 distinct stacks");
        assert_eq!(StorageKind::occupied_slots(&rem_pod), 0);
    }
}
