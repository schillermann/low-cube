mod strokes;
#[cfg(test)]
mod tests;

use self::strokes::StrokeCatalog;

pub const ATLAS_COLS: u32 = 16;
pub const ATLAS_ROWS: u32 = 8;
pub const CELL_DIM: u32 = 64;
pub const ATLAS_WIDTH: u32 = ATLAS_COLS * CELL_DIM;
pub const ATLAS_HEIGHT: u32 = ATLAS_ROWS * CELL_DIM;
pub const ATLAS_BYTES: usize = (ATLAS_WIDTH * ATLAS_HEIGHT) as usize;
pub const SDF_GLOW_BASE: f32 = -16.0;

const FIRST_ASCII: u8 = 32;
const LAST_ASCII: u8 = 126;

/// Focused contract for an analytical Signed-Distance-Field typography atlas and kerning metrics.
pub trait GlyphAtlas {
    fn bake_sdf(&self, out: &mut [u8]);
    fn slot_of(&self, ch: char) -> Option<u8>;
    fn advance_of(&self, ch: char) -> f32;
    fn kerning_between(&self, prev: char, next: char) -> f32;
}

/// Core pure-Rust vector Signed-Distance-Field atlas (`2` private fields, zero I/O in constructor).
#[derive(Clone, Copy, Debug)]
pub struct VectorSdfAtlas {
    stroke_radius: f32,
    spread: f32,
}

impl VectorSdfAtlas {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(stroke_radius: f32, spread: f32) -> Self {
        Self { stroke_radius, spread }
    }

    /// Crisp geometric Expanse-style technical typography profile.
    pub const fn expanse() -> Self {
        Self::new(0.062, 0.16)
    }

    fn normalized_ascii(&self, ch: char) -> Option<u8> {
        let _ = self;
        let upper = ch.to_ascii_uppercase();
        if upper.is_ascii() {
            let code = upper as u8;
            if (FIRST_ASCII..=LAST_ASCII).contains(&code) {
                return Some(code);
            }
        }
        None
    }
}

impl GlyphAtlas for VectorSdfAtlas {
    fn bake_sdf(&self, out: &mut [u8]) {
        assert_eq!(out.len(), ATLAS_BYTES, "SDF atlas buffer must match 1024x512 R8Unorm footprint");
        out.fill(0);
        let catalog = StrokeCatalog;
        let inv_cell = 1.0 / (CELL_DIM as f32);
        for code in FIRST_ASCII..=LAST_ASCII {
            let Some(glyph) = catalog.glyph_for(code as char) else {
                continue;
            };
            let slot = (code - FIRST_ASCII) as u32;
            let col = slot % ATLAS_COLS;
            let row = slot / ATLAS_COLS;
            let ox = col * CELL_DIM;
            let oy = row * CELL_DIM;
            for py in 0..CELL_DIM {
                let ny = ((py as f32) + 0.5) * inv_cell;
                let dst_row = ((oy + py) * ATLAS_WIDTH + ox) as usize;
                for px in 0..CELL_DIM {
                    let nx = ((px as f32) + 0.5) * inv_cell;
                    let sd = glyph.signed_distance(nx, ny, self.stroke_radius);
                    let encoded = (0.5 + sd / self.spread).clamp(0.0, 1.0);
                    out[dst_row + (px as usize)] = (encoded * 255.0).round() as u8;
                }
            }
        }
    }

    fn slot_of(&self, ch: char) -> Option<u8> {
        let code = self.normalized_ascii(ch)?;
        StrokeCatalog.glyph_for(code as char)?;
        Some(code - FIRST_ASCII)
    }

    fn advance_of(&self, ch: char) -> f32 {
        if ch == ' ' {
            return 0.54;
        }
        self.normalized_ascii(ch)
            .and_then(|code| StrokeCatalog.glyph_for(code as char))
            .map_or(0.60, |glyph| glyph.advance())
    }

    fn kerning_between(&self, _prev: char, _next: char) -> f32 {
        0.0
    }
}

/// Pure-OOP `GlyphAtlas` decorator applying optical kerning pairs for crisp legibility (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct KerningAtlas<A> {
    origin: A,
    scale: f32,
}

impl<A> KerningAtlas<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: A, scale: f32) -> Self {
        Self { origin, scale }
    }
}

impl KerningAtlas<VectorSdfAtlas> {
    /// Expanse-tuned optical kerning over `VectorSdfAtlas`.
    pub const fn expanse() -> Self {
        Self::new(VectorSdfAtlas::expanse(), 1.0)
    }
}

impl<A: GlyphAtlas> GlyphAtlas for KerningAtlas<A> {
    fn bake_sdf(&self, out: &mut [u8]) {
        self.origin.bake_sdf(out);
    }

    fn slot_of(&self, ch: char) -> Option<u8> {
        self.origin.slot_of(ch)
    }

    fn advance_of(&self, ch: char) -> f32 {
        self.origin.advance_of(ch)
    }

    fn kerning_between(&self, prev: char, next: char) -> f32 {
        let base = self.origin.kerning_between(prev, next);
        let pair = (prev.to_ascii_uppercase(), next.to_ascii_uppercase());
        let delta = match pair {
            ('A', 'V') | ('V', 'A') | ('A', 'W') | ('W', 'A') => -0.08,
            ('T', 'A') | ('A', 'T') | ('L', 'T') | ('L', 'V') | ('L', 'Y') => -0.07,
            ('T', 'O') | ('T', 'Y') | ('Y', 'A') | ('F', 'A') | ('P', 'A') => -0.05,
            ('C', 'A') | ('G', 'A') | ('A', 'C') | ('A', 'G') => 0.04,
            _ => 0.0,
        };
        base + delta * self.scale
    }
}
