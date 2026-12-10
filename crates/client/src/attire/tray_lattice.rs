use super::limb::LimbFrame;

/// Landscape slot lattice of the waist inventory glass tablet (`4` private fields).
///
/// Encapsulates column/row topology, WASD wrap-around stepping, and slot placement on the tablet frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrayLattice {
    columns: usize,
    rows: usize,
    pitch: f32,
    crown: f32,
}

impl TrayLattice {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(columns: usize, rows: usize, pitch: f32, crown: f32) -> Self {
        Self { columns, rows, pitch, crown }
    }

    /// Wide `5 × 3` Expanse inventory lattice sized for the unified handheld glass slab.
    pub const fn landscape() -> Self {
        Self::new(5, 3, 0.066, 0.115)
    }

    pub const fn capacity(&self) -> usize {
        self.columns * self.rows
    }

    /// Wrap-around WASD step from `cursor` (`dy > 0` moves one row down, `dx > 0` one slot forward).
    pub const fn stepped(&self, cursor: usize, dx: i32, dy: i32) -> usize {
        let total = self.capacity();
        let cur = if cursor < total { cursor } else { total - 1 };
        let (col, row) = (cur % self.columns, cur / self.columns);
        if dy > 0 {
            ((row + 1) % self.rows) * self.columns + col
        } else if dy < 0 {
            ((row + self.rows - 1) % self.rows) * self.columns + col
        } else if dx > 0 {
            (cur + 1) % total
        } else if dx < 0 {
            (cur + total - 1) % total
        } else {
            cur
        }
    }

    /// Frame of slot `index` on the tablet, lifted toward the eye by `lift` (negative `z`) and scaled to `pitch`.
    pub fn slot_on(&self, tablet: &LimbFrame, index: usize, lift: f32) -> LimbFrame {
        let (col, row) = (index % self.columns, index / self.columns);
        let centre = (self.columns as f32 - 1.0) * 0.5;
        let sx = (col as f32 - centre) * self.pitch;
        let sy = self.crown - (row as f32) * self.pitch;
        tablet.shifted(sx, sy, lift).scaled(self.pitch / 0.096)
    }
}
