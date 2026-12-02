/// Authoritative fixed simulation frequency (`120 Hz`) shared by singleplayer and multiplayer.
pub const SIM_KERNEL_HZ: u32 = 120;

/// Exact fixed simulation step duration (`1 / 120 s`).
pub const SIM_KERNEL_DT: f32 = 1.0 / (SIM_KERNEL_HZ as f32);

/// Deterministic `120 Hz` fixed-step simulation clock with spiral-of-death cap (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct SimClock {
    accum: f32,
    ticks: u64,
    max_substeps: u32,
}

impl SimClock {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(accum: f32, ticks: u64, max_substeps: u32) -> Self {
        Self { accum, ticks, max_substeps }
    }

    /// Secondary constructor initializing a fresh `120 Hz` clock (max 8 substeps per frame).
    pub const fn fixed_120hz() -> Self {
        Self::new(0.0, 0, 8)
    }

    pub const fn ticks_elapsed(self) -> u64 {
        self.ticks
    }

    /// Accumulates `dt` and invokes `step(SIM_KERNEL_DT)` for each due `120 Hz` tick, returning executed count.
    pub fn advance(&mut self, dt: f32, mut step: impl FnMut(f32)) -> u32 {
        if !dt.is_finite() || dt <= 0.0 {
            return 0;
        }
        let max_dt = (self.max_substeps as f32) * SIM_KERNEL_DT;
        self.accum = (self.accum + dt).min(max_dt);
        let mut ran = 0u32;
        while self.accum + 1e-6 >= SIM_KERNEL_DT && ran < self.max_substeps {
            self.accum = (self.accum - SIM_KERNEL_DT).max(0.0);
            self.ticks = self.ticks.wrapping_add(1);
            step(SIM_KERNEL_DT);
            ran += 1;
        }
        ran
    }
}
