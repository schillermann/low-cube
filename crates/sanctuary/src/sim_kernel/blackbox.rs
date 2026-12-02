use std::collections::VecDeque;
use crate::envelope::SanctuaryEnvelope;
use super::bus::KernelBus;

/// 60-second rolling deterministic replay tape (`7,200` ticks @ `120 Hz`, `3` fields).
#[derive(Clone, Debug)]
pub struct BlackboxTape {
    entries: VecDeque<(u64, SanctuaryEnvelope)>,
    capacity: usize,
    current_tick: u64,
}

impl BlackboxTape {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        entries: VecDeque<(u64, SanctuaryEnvelope)>,
        capacity: usize,
        current_tick: u64,
    ) -> Self {
        Self { entries, capacity, current_tick }
    }

    /// Secondary constructor allocating a rolling 60-second (`7,200`-event) replay tape.
    pub fn sixty_seconds() -> Self {
        Self::new(VecDeque::with_capacity(256), 7_200, 0)
    }

    pub fn record(&mut self, envelope: SanctuaryEnvelope) {
        if self.entries.len() >= self.capacity {
            let _ = self.entries.pop_front();
        }
        self.entries.push_back((self.current_tick, envelope));
    }

    pub fn stamp_tick(&mut self, tick: u64) {
        self.current_tick = tick;
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn snapshot(&self) -> Vec<(u64, SanctuaryEnvelope)> {
        self.entries.iter().cloned().collect()
    }
}

/// Decorator over any `KernelBus` recording inbound envelopes into a rolling `BlackboxTape` (`2` fields).
pub struct BlackboxBus<B> {
    inner: B,
    tape: BlackboxTape,
}

impl<B> BlackboxBus<B> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(inner: B, tape: BlackboxTape) -> Self {
        Self { inner, tape }
    }

    /// Secondary constructor wrapping `inner` with a 60-second `BlackboxTape`.
    pub fn wrapping(inner: B) -> Self {
        Self::new(inner, BlackboxTape::sixty_seconds())
    }

    pub fn tape_snapshot(&self) -> Vec<(u64, SanctuaryEnvelope)> {
        self.tape.snapshot()
    }

    pub fn recorded_count(&self) -> usize {
        self.tape.len()
    }
}

impl<B: KernelBus> KernelBus for BlackboxBus<B> {
    fn push_inbound(&mut self, envelope: SanctuaryEnvelope) {
        self.tape.record(envelope.clone());
        self.inner.push_inbound(envelope);
    }

    fn drain_inbound(&mut self, out: &mut Vec<SanctuaryEnvelope>) {
        self.inner.drain_inbound(out);
    }

    fn push_outbound(&mut self, envelope: SanctuaryEnvelope) {
        self.inner.push_outbound(envelope);
    }

    fn drain_outbound(&mut self, out: &mut Vec<SanctuaryEnvelope>) {
        self.inner.drain_outbound(out);
    }

    fn pending_inbound(&self) -> usize {
        self.inner.pending_inbound()
    }

    fn pending_outbound(&self) -> usize {
        self.inner.pending_outbound()
    }

    fn advance_tick(&mut self, tick: u64) {
        self.tape.stamp_tick(tick);
        self.inner.advance_tick(tick);
    }
}
