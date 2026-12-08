thread_local! {
    static TRACE_RECORDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TRACE_VARIANTS: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Acoustic trace capturing emitted digging stroke variations when recording (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct DigWaveTrace {
    expected_min: usize,
}

impl DigWaveTrace {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(expected_min: usize) -> Self {
        Self { expected_min }
    }

    pub fn record_variants<F: FnOnce()>(self, action: F) -> Vec<u8> {
        TRACE_VARIANTS.with(|v| v.borrow_mut().clear());
        TRACE_RECORDING.with(|r| r.set(true));
        action();
        TRACE_RECORDING.with(|r| r.set(false));
        let out = TRACE_VARIANTS.with(|v| v.borrow().clone());
        assert!(out.len() >= self.expected_min, "expected at least {} dig waves, got {}", self.expected_min, out.len());
        out
    }

    pub(crate) fn note_variant(self, tag: u8) {
        let _ = self.expected_min;
        TRACE_RECORDING.with(|r| {
            if r.get() {
                TRACE_VARIANTS.with(|v| v.borrow_mut().push(tag));
            }
        });
    }
}
