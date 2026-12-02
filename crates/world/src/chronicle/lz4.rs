/// Focused byte-compression contract enabling swappable lossless codecs (`Lz4Codec`, `RawByteCodec`).
pub trait ByteCodec {
    fn compress(&self, raw: &[u8], out: &mut Vec<u8>);
    fn decompress(&self, encoded: &[u8], out: &mut Vec<u8>) -> Option<()>;
}

/// Pass-through `ByteCodec` leaving byte slices unmodified for tests or tiny payloads (`0` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawByteCodec;

impl RawByteCodec {
    /// Primary constructor initializing the pass-through codec.
    pub const fn new() -> Self {
        Self
    }
}

impl ByteCodec for RawByteCodec {
    fn compress(&self, raw: &[u8], out: &mut Vec<u8>) {
        out.extend_from_slice(raw);
    }

    fn decompress(&self, encoded: &[u8], out: &mut Vec<u8>) -> Option<()> {
        out.extend_from_slice(encoded);
        Some(())
    }
}

const MIN_MATCH: usize = 4;
const HASH_BITS: usize = 12;
const HASH_SIZE: usize = 1 << HASH_BITS;
const MAX_OFFSET: usize = 65_535;
const MAX_DECOMPRESSED_BYTES: usize = 256 * 1024;

/// Pure-Rust deterministic LZ4 block codec (`u32` uncompressed length prefix + standard LZ4 token stream, `0` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lz4Codec;

impl Lz4Codec {
    /// Primary constructor initializing the pure-Rust LZ4 block codec.
    pub const fn new() -> Self {
        Self
    }

    fn hash4(&self, src: &[u8], pos: usize) -> usize {
        let v = u32::from_le_bytes([src[pos], src[pos + 1], src[pos + 2], src[pos + 3]]);
        ((v.wrapping_mul(2_654_435_761)) >> (32 - HASH_BITS)) as usize
    }

    fn write_extra_len(&self, mut rem: usize, out: &mut Vec<u8>) {
        while rem >= 255 {
            out.push(255);
            rem -= 255;
        }
        out.push(rem as u8);
    }

    fn read_extra_len(&self, src: &[u8], cursor: &mut usize, base: usize) -> Option<usize> {
        let mut total = base;
        loop {
            let b = *src.get(*cursor)?;
            *cursor += 1;
            total = total.checked_add(usize::from(b))?;
            if total > MAX_DECOMPRESSED_BYTES {
                return None;
            }
            if b != 255 {
                return Some(total);
            }
        }
    }
}

impl ByteCodec for Lz4Codec {
    fn compress(&self, raw: &[u8], out: &mut Vec<u8>) {
        out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        if raw.is_empty() {
            return;
        }
        let mut table = [usize::MAX; HASH_SIZE];
        let mut anchor = 0usize;
        let mut ip = 0usize;
        let mflimit = raw.len().saturating_sub(12);
        let match_limit = raw.len().saturating_sub(5);

        while ip < mflimit {
            let h = self.hash4(raw, ip);
            let candidate = table[h];
            table[h] = ip;
            let valid_match = candidate != usize::MAX
                && ip > candidate
                && ip - candidate <= MAX_OFFSET
                && raw[candidate..candidate + MIN_MATCH] == raw[ip..ip + MIN_MATCH];
            if !valid_match {
                ip += 1;
                continue;
            }
            let lit_len = ip - anchor;
            let mut match_len = MIN_MATCH;
            while ip + match_len < match_limit && raw[candidate + match_len] == raw[ip + match_len] {
                match_len += 1;
            }
            let lit_tok = lit_len.min(15) as u8;
            let ml_tok = (match_len - MIN_MATCH).min(15) as u8;
            out.push((lit_tok << 4) | ml_tok);
            if lit_len >= 15 {
                self.write_extra_len(lit_len - 15, out);
            }
            out.extend_from_slice(&raw[anchor..ip]);
            let offset = (ip - candidate) as u16;
            out.extend_from_slice(&offset.to_le_bytes());
            if match_len - MIN_MATCH >= 15 {
                self.write_extra_len(match_len - MIN_MATCH - 15, out);
            }
            ip += match_len;
            anchor = ip;
        }

        let last_lits = raw.len() - anchor;
        let lit_tok = last_lits.min(15) as u8;
        out.push(lit_tok << 4);
        if last_lits >= 15 {
            self.write_extra_len(last_lits - 15, out);
        }
        out.extend_from_slice(&raw[anchor..]);
    }

    fn decompress(&self, encoded: &[u8], out: &mut Vec<u8>) -> Option<()> {
        if encoded.len() < 4 {
            return None;
        }
        let expected = u32::from_le_bytes(encoded[0..4].try_into().ok()?) as usize;
        if expected > MAX_DECOMPRESSED_BYTES {
            return None;
        }
        if expected == 0 {
            return (encoded.len() == 4).then_some(());
        }
        let start_out = out.len();
        out.reserve(expected);
        let mut cursor = 4usize;

        while cursor < encoded.len() {
            let token = encoded[cursor];
            cursor += 1;
            let mut lit_len = usize::from(token >> 4);
            if lit_len == 15 {
                lit_len = self.read_extra_len(encoded, &mut cursor, 15)?;
            }
            if cursor.checked_add(lit_len)? > encoded.len() {
                return None;
            }
            out.extend_from_slice(&encoded[cursor..cursor + lit_len]);
            cursor += lit_len;
            if cursor == encoded.len() {
                break;
            }
            if cursor + 2 > encoded.len() {
                return None;
            }
            let offset = usize::from(u16::from_le_bytes([encoded[cursor], encoded[cursor + 1]]));
            cursor += 2;
            let written = out.len() - start_out;
            if offset == 0 || offset > written {
                return None;
            }
            let mut match_len = usize::from(token & 0x0F) + MIN_MATCH;
            if (token & 0x0F) == 15 {
                match_len = self.read_extra_len(encoded, &mut cursor, match_len)?;
            }
            if written.checked_add(match_len)? > expected {
                return None;
            }
            for _ in 0..match_len {
                let b = out[out.len() - offset];
                out.push(b);
            }
        }
        (out.len() - start_out == expected).then_some(())
    }
}
