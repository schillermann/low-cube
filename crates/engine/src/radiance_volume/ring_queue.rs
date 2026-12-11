const RING_CAPACITY: usize = 8_192;
const RING_MASK: usize = RING_CAPACITY - 1;

/// Fixed-capacity stack ring queue for zero-allocation `32³` voxel BFS propagation (`3` fields).
pub(super) struct VoxelRingQueue {
    items: [(u8, u8, u8); RING_CAPACITY],
    head: usize,
    tail: usize,
}

impl VoxelRingQueue {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(items: [(u8, u8, u8); RING_CAPACITY], head: usize, tail: usize) -> Self {
        Self { items, head, tail }
    }

    pub(super) const fn empty() -> Self {
        Self::new([(0, 0, 0); RING_CAPACITY], 0, 0)
    }

    pub(super) fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }

    pub(super) fn push(&mut self, coord: (u8, u8, u8)) -> bool {
        let next_tail = (self.tail + 1) & RING_MASK;
        if next_tail == self.head {
            return false;
        }
        self.items[self.tail] = coord;
        self.tail = next_tail;
        true
    }

    pub(super) fn pop(&mut self) -> Option<(u8, u8, u8)> {
        if self.head == self.tail {
            return None;
        }
        let item = self.items[self.head];
        self.head = (self.head + 1) & RING_MASK;
        Some(item)
    }
}
