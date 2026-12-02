use std::collections::VecDeque;
use crate::envelope::SanctuaryEnvelope;

/// Focused bidirectional message-stream contract shared by local zero-copy loopback and P2P channels.
pub trait KernelBus: Send {
    fn push_inbound(&mut self, envelope: SanctuaryEnvelope);
    fn drain_inbound(&mut self, out: &mut Vec<SanctuaryEnvelope>);
    fn push_outbound(&mut self, envelope: SanctuaryEnvelope);
    fn drain_outbound(&mut self, out: &mut Vec<SanctuaryEnvelope>);
    fn pending_inbound(&self) -> usize;
    fn pending_outbound(&self) -> usize;
    fn advance_tick(&mut self, _tick: u64) {}
}

/// Bounded local zero-copy ringbuffer carrying `SanctuaryEnvelope`s between client and `SimKernel` (`3` fields).
pub struct RingBus {
    inbound: VecDeque<SanctuaryEnvelope>,
    outbound: VecDeque<SanctuaryEnvelope>,
    capacity: usize,
}

impl RingBus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        inbound: VecDeque<SanctuaryEnvelope>,
        outbound: VecDeque<SanctuaryEnvelope>,
        capacity: usize,
    ) -> Self {
        Self { inbound, outbound, capacity }
    }

    /// Secondary constructor allocating a bounded local ringbuffer with `capacity` slots per direction.
    pub fn with_capacity(capacity: usize) -> Self {
        let cap = capacity.max(16);
        Self::new(VecDeque::with_capacity(cap), VecDeque::with_capacity(cap), cap)
    }

    pub fn local_loopback() -> Self {
        Self::with_capacity(256)
    }
}

impl KernelBus for RingBus {
    fn push_inbound(&mut self, envelope: SanctuaryEnvelope) {
        if self.inbound.len() >= self.capacity {
            let _ = self.inbound.pop_front();
        }
        self.inbound.push_back(envelope);
    }

    fn drain_inbound(&mut self, out: &mut Vec<SanctuaryEnvelope>) {
        while let Some(env) = self.inbound.pop_front() {
            out.push(env);
        }
    }

    fn push_outbound(&mut self, envelope: SanctuaryEnvelope) {
        if self.outbound.len() >= self.capacity {
            let _ = self.outbound.pop_front();
        }
        self.outbound.push_back(envelope);
    }

    fn drain_outbound(&mut self, out: &mut Vec<SanctuaryEnvelope>) {
        while let Some(env) = self.outbound.pop_front() {
            out.push(env);
        }
    }

    fn pending_inbound(&self) -> usize {
        self.inbound.len()
    }

    fn pending_outbound(&self) -> usize {
        self.outbound.len()
    }
}
