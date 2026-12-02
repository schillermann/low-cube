use crate::brick_arena::{
    AnchorOffset, Brick8, BrickCell, BrickCoord, LocalSlot, ModuleSpec, RawAtom,
};
use super::lz4::{ByteCodec, Lz4Codec};

/// LZ4-compressed sparse `Brick8` (`8×8×8`) voxel delta for chronicle persistence & horizon streaming (`3` fields).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrickDelta {
    body_id: u64,
    brick_coord: [i32; 3],
    compressed: Vec<u8>,
}

impl BrickDelta {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(body_id: u64, brick_coord: [i32; 3], compressed: Vec<u8>) -> Self {
        Self { body_id, brick_coord, compressed }
    }

    /// Captures all occupied cells of `brick` and compresses them with `Lz4Codec`.
    pub fn from_brick(body_id: u64, coord: BrickCoord, brick: &Brick8) -> Self {
        let mut raw = Vec::with_capacity(brick.occupied_count() as usize * 8 + 2);
        let count = brick.occupied_count().min(512) as u16;
        raw.extend_from_slice(&count.to_le_bytes());
        brick.visit_occupied(|slot, cell| {
            raw.extend_from_slice(&(slot.index() as u16).to_le_bytes());
            match cell {
                BrickCell::Empty => raw.push(0),
                BrickCell::RawAtom(atom) => {
                    let stamp = atom.stamp();
                    raw.push(1);
                    raw.extend_from_slice(&stamp);
                    raw.push(u8::from(atom.verdant_turf()));
                }
                BrickCell::ModuleAnchor(spec) => {
                    raw.push(2);
                    raw.extend_from_slice(&spec.wire_bytes());
                }
                BrickCell::ModuleProxy(offset) => {
                    let (du, dv, dw) = offset.deltas();
                    raw.push(3);
                    raw.extend_from_slice(&[du, dv, dw]);
                }
            }
        });
        let mut compressed = Vec::with_capacity(raw.len() + 8);
        Lz4Codec::new().compress(&raw, &mut compressed);
        let origin = coord.origin_cell().components();
        Self::new(body_id, [origin.0 / 8, origin.1 / 8, origin.2 / 8], compressed)
    }

    pub const fn body_id(&self) -> u64 {
        self.body_id
    }

    pub const fn brick_coord(&self) -> BrickCoord {
        BrickCoord::new(self.brick_coord[0], self.brick_coord[1], self.brick_coord[2])
    }

    pub fn compressed_len(&self) -> usize {
        self.compressed.len()
    }

    /// Decompresses the LZ4 payload and restores all cells into `brick`, clearing prior contents.
    pub fn apply_to(&self, brick: &mut Brick8) -> bool {
        let mut raw = Vec::new();
        if Lz4Codec::new().decompress(&self.compressed, &mut raw).is_none() || raw.len() < 2 {
            return false;
        }
        let count = u16::from_le_bytes([raw[0], raw[1]]) as usize;
        if count > 512 {
            return false;
        }
        *brick = Brick8::empty();
        let mut cursor = 2usize;
        for _ in 0..count {
            if cursor + 3 > raw.len() {
                return false;
            }
            let slot_idx = u16::from_le_bytes([raw[cursor], raw[cursor + 1]]);
            let tag = raw[cursor + 2];
            cursor += 3;
            let slot = LocalSlot::new(slot_idx);
            let cell = match tag {
                0 => BrickCell::Empty,
                1 if cursor + 4 <= raw.len() => {
                    let stamp = [raw[cursor], raw[cursor + 1], raw[cursor + 2]];
                    let verdant = raw[cursor + 3] != 0;
                    cursor += 4;
                    BrickCell::RawAtom(RawAtom::from_stamp(stamp, verdant))
                }
                2 if cursor + 5 <= raw.len() => {
                    let spec = ModuleSpec::from_wire_bytes([
                        raw[cursor],
                        raw[cursor + 1],
                        raw[cursor + 2],
                        raw[cursor + 3],
                        raw[cursor + 4],
                    ]);
                    cursor += 5;
                    match spec {
                        Some(s) => BrickCell::ModuleAnchor(s),
                        None => return false,
                    }
                }
                3 if cursor + 3 <= raw.len() => {
                    let off = AnchorOffset::new(raw[cursor], raw[cursor + 1], raw[cursor + 2]);
                    cursor += 3;
                    BrickCell::ModuleProxy(off)
                }
                _ => return false,
            };
            brick.write_slot(slot, cell);
        }
        cursor == raw.len()
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.body_id.to_le_bytes());
        for c in self.brick_coord {
            out.extend_from_slice(&c.to_le_bytes());
        }
        out.extend_from_slice(&(self.compressed.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.compressed);
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 24 {
            return None;
        }
        let body_id = u64::from_le_bytes(bytes[0..8].try_into().ok()?);
        let bx = i32::from_le_bytes(bytes[8..12].try_into().ok()?);
        let by = i32::from_le_bytes(bytes[12..16].try_into().ok()?);
        let bz = i32::from_le_bytes(bytes[16..20].try_into().ok()?);
        let len = u32::from_le_bytes(bytes[20..24].try_into().ok()?) as usize;
        if len > 65_536 || bytes.len() < 24 + len {
            return None;
        }
        let compressed = bytes[24..24 + len].to_vec();
        Some((Self::new(body_id, [bx, by, bz], compressed), 24 + len))
    }
}
