mod contour;
#[cfg(test)]
mod tests;

use ttf_parser::Face;
use self::contour::GlyphContour;

pub const ATLAS_COLS: u32 = 16;
pub const ATLAS_ROWS: u32 = 8;
pub const CELL_DIM: u32 = 128;
pub const ATLAS_WIDTH: u32 = ATLAS_COLS * CELL_DIM;
pub const ATLAS_HEIGHT: u32 = ATLAS_ROWS * CELL_DIM;
pub const ATLAS_BYTES: usize = (ATLAS_WIDTH * ATLAS_HEIGHT) as usize;
pub const SDF_GLOW_BASE: f32 = -16.0;
pub const SDF_BOX_EM_SPAN: f32 = 1.05;
pub const SDF_SPREAD: f32 = 0.06;

const FIRST_ASCII: u8 = 32;
const LAST_ASCII: u8 = 126;
const RAJDHANI_SEMIBOLD_TTF: &[u8] = include_bytes!("../../assets/rajdhani_semibold.ttf");

/// Focused contract for an analytical Signed-Distance-Field typography atlas and kerning metrics.
pub trait GlyphAtlas {
    fn bake_sdf(&self, out: &mut [u8]);
    fn slot_of(&self, ch: char) -> Option<u8>;
    fn advance_of(&self, ch: char) -> f32;
    fn kerning_between(&self, prev: char, next: char) -> f32;
}

/// Core TrueType Signed-Distance-Field atlas backed by an embedded Open-Source TTF (`2` private fields, clean constructor).
#[derive(Clone, Copy, Debug)]
pub struct TrueTypeSdfAtlas {
    font_bytes: &'static [u8],
    spread: f32,
}

impl TrueTypeSdfAtlas {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(font_bytes: &'static [u8], spread: f32) -> Self {
        Self { font_bytes, spread }
    }

    /// Geometric Expanse-style Rajdhani SemiBold (SIL OFL) TrueType SDF profile.
    pub const fn expanse() -> Self {
        Self::new(RAJDHANI_SEMIBOLD_TTF, SDF_SPREAD)
    }

    fn parsed_face(&self) -> Face<'static> {
        Face::parse(self.font_bytes, 0).expect("Embedded Rajdhani TTF font must parse cleanly")
    }

    fn normalized_ascii(&self, ch: char) -> Option<u8> {
        let _ = self;
        if ch.is_ascii() {
            let code = ch as u8;
            if (FIRST_ASCII..=LAST_ASCII).contains(&code) {
                return Some(code);
            }
        }
        None
    }
}

impl GlyphAtlas for TrueTypeSdfAtlas {
    fn bake_sdf(&self, out: &mut [u8]) {
        assert_eq!(out.len(), ATLAS_BYTES, "SDF atlas buffer must match 2048x1024 R8Unorm footprint");
        out.fill(0);
        let face = self.parsed_face();
        let units_per_em = face.units_per_em() as f32;
        let box_span = SDF_BOX_EM_SPAN * units_per_em;
        let inv_cell = 1.0 / (CELL_DIM as f32);

        for code in (FIRST_ASCII + 1)..=LAST_ASCII {
            let Some(glyph_id) = face.glyph_index(code as char) else {
                continue;
            };
            let mut outline = GlyphContour::empty();
            if face.outline_glyph(glyph_id, &mut outline).is_none() || outline.empty_outline() {
                continue;
            }
            let adv_w = face.glyph_hor_advance(glyph_id).unwrap_or(units_per_em as u16) as f32;
            let (min_p, max_p) = outline.normalize_into_cell(adv_w, units_per_em, box_span);
            let slot = (code - FIRST_ASCII) as u32;
            let ox = (slot % ATLAS_COLS) * CELL_DIM;
            let oy = (slot / ATLAS_COLS) * CELL_DIM;
            let x_lo = ((min_p[0] - self.spread) * (CELL_DIM as f32)).floor().clamp(0.0, (CELL_DIM - 1) as f32) as u32;
            let x_hi = ((max_p[0] + self.spread) * (CELL_DIM as f32)).ceil().clamp(0.0, (CELL_DIM - 1) as f32) as u32;
            let y_lo = ((min_p[1] - self.spread) * (CELL_DIM as f32)).floor().clamp(0.0, (CELL_DIM - 1) as f32) as u32;
            let y_hi = ((max_p[1] + self.spread) * (CELL_DIM as f32)).ceil().clamp(0.0, (CELL_DIM - 1) as f32) as u32;

            for py in y_lo..=y_hi {
                let ny = ((py as f32) + 0.5) * inv_cell;
                let dst_row = ((oy + py) * ATLAS_WIDTH + ox) as usize;
                for px in x_lo..=x_hi {
                    let nx = ((px as f32) + 0.5) * inv_cell;
                    let sd = outline.signed_distance(nx, ny);
                    let encoded = (0.5 + sd / self.spread).clamp(0.0, 1.0);
                    out[dst_row + (px as usize)] = (encoded * 255.0).round() as u8;
                }
            }
        }
    }

    fn slot_of(&self, ch: char) -> Option<u8> {
        let code = self.normalized_ascii(ch)?;
        if code == FIRST_ASCII {
            return None;
        }
        self.parsed_face().glyph_index(code as char)?;
        Some(code - FIRST_ASCII)
    }

    fn advance_of(&self, ch: char) -> f32 {
        let face = self.parsed_face();
        let em = face.units_per_em() as f32;
        face.glyph_index(ch)
            .and_then(|gid| face.glyph_hor_advance(gid))
            .map_or(0.50, |adv| (adv as f32) / em)
    }

    fn kerning_between(&self, prev: char, next: char) -> f32 {
        let face = self.parsed_face();
        let (Some(g0), Some(g1)) = (face.glyph_index(prev), face.glyph_index(next)) else {
            return 0.0;
        };
        let em = face.units_per_em() as f32;
        let kern = face
            .tables()
            .kern
            .and_then(|tbl| tbl.subtables.into_iter().find_map(|st| st.glyphs_kerning(g0, g1)))
            .unwrap_or(0);
        (kern as f32) / em
    }
}

/// Pure-OOP `GlyphAtlas` decorator applying crisp tracking and optical spacing over any `GlyphAtlas` (`2` private fields).
#[derive(Clone, Copy, Debug)]
pub struct KerningAtlas<A> {
    origin: A,
    tracking_em: f32,
}

impl<A> KerningAtlas<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: A, tracking_em: f32) -> Self {
        Self { origin, tracking_em }
    }
}

impl KerningAtlas<TrueTypeSdfAtlas> {
    /// Expanse-tuned Rajdhani SemiBold typography with subtle technical tracking.
    pub const fn expanse() -> Self {
        Self::new(TrueTypeSdfAtlas::expanse(), 0.04)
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
        self.origin.kerning_between(prev, next) + self.tracking_em
    }
}
