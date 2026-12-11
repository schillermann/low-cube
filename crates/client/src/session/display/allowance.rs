use std::time::{Duration, Instant};

/// Immutable per-frame wall-clock time allowance bounding incremental background work (`2` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct FrameAllowance {
    started: Instant,
    budget: Duration,
}

impl FrameAllowance {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(started: Instant, budget: Duration) -> Self {
        Self { started, budget }
    }

    /// Secondary constructor starting a new microsecond budget from `Instant::now()`.
    pub(super) fn micros(budget_us: u64) -> Self {
        Self::new(Instant::now(), Duration::from_micros(budget_us))
    }

    pub(super) fn remaining(&self) -> bool {
        self.started.elapsed() < self.budget
    }
}
