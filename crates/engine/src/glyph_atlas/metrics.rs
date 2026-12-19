use std::sync::OnceLock;
use ttf_parser::Face;

pub(super) const FIRST_ASCII: u8 = 32;
pub(super) const LAST_ASCII: u8 = 126;
pub(super) const ASCII_SLOTS: usize = (LAST_ASCII - FIRST_ASCII + 1) as usize;
pub(super) const TOTAL_SLOTS: usize = 128;

/// Extended Latin-1 and technical HUD glyphs occupying the 33 previously unused atlas slots (`95..=127`).
pub(super) const EXTENDED_GLYPHS: [char; 33] = [
    'ä', 'ö', 'ü', 'ß', 'Ä', 'Ö', 'Ü', '°',
    '•', '×', '±', '—', '–', '…', '€', '§',
    'µ', 'é', 'è', 'ê', 'á', 'à', 'ó', 'ò',
    'ú', 'ù', 'ñ', 'ç', '«', '»', '©', '®',
    '™',
];

/// Stateless 128-slot character catalog mapping ASCII (`32..=126`) and extended Latin-1/HUD glyphs (`0` fields).
#[derive(Clone, Copy, Debug)]
pub(super) struct GlyphCatalog;

impl GlyphCatalog {
    /// Primary constructor initializing the 128-slot glyph catalog.
    pub(super) const fn new() -> Self {
        Self
    }

    pub(super) fn slot_index(&self, ch: char) -> Option<usize> {
        if ch.is_ascii() {
            let code = ch as u8;
            if (FIRST_ASCII..=LAST_ASCII).contains(&code) {
                return Some((code - FIRST_ASCII) as usize);
            }
            return None;
        }
        EXTENDED_GLYPHS.iter().position(|&c| c == ch).map(|idx| ASCII_SLOTS + idx)
    }

    pub(super) fn characters(&self) -> [char; TOTAL_SLOTS] {
        let mut chars = [' '; TOTAL_SLOTS];
        for i in 0..ASCII_SLOTS {
            chars[i] = (FIRST_ASCII + (i as u8)) as char;
        }
        for (i, &ch) in EXTENDED_GLYPHS.iter().enumerate() {
            chars[ASCII_SLOTS + i] = ch;
        }
        chars
    }
}

/// Immutable O(1) lookup table precomputed once per font face, eliminating per-frame `Face::parse` overhead (`4` fields).
#[derive(Debug)]
pub struct GlyphMetricTable {
    present: [bool; TOTAL_SLOTS],
    advances: [f32; TOTAL_SLOTS],
    kerning: Box<[[f32; TOTAL_SLOTS]; TOTAL_SLOTS]>,
    chars: [char; TOTAL_SLOTS],
}

impl GlyphMetricTable {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        present: [bool; TOTAL_SLOTS],
        advances: [f32; TOTAL_SLOTS],
        kerning: Box<[[f32; TOTAL_SLOTS]; TOTAL_SLOTS]>,
        chars: [char; TOTAL_SLOTS],
    ) -> Self {
        Self { present, advances, kerning, chars }
    }

    pub(super) fn build_from(font_bytes: &'static [u8]) -> Self {
        let face = Face::parse(font_bytes, 0).expect("Embedded Rajdhani TTF font must parse cleanly");
        let em = face.units_per_em() as f32;
        let chars = GlyphCatalog::new().characters();
        let mut present = [false; TOTAL_SLOTS];
        let mut advances = [0.50_f32; TOTAL_SLOTS];
        let mut gids = [None; TOTAL_SLOTS];
        for (slot, &ch) in chars.iter().enumerate() {
            if let Some(gid) = face.glyph_index(ch) {
                gids[slot] = Some(gid);
                present[slot] = slot != 0;
                if let Some(adv) = face.glyph_hor_advance(gid) {
                    advances[slot] = (adv as f32) / em;
                }
            }
        }
        let mut kerning = Box::new([[0.0_f32; TOTAL_SLOTS]; TOTAL_SLOTS]);
        if let Some(kern_tbl) = face.tables().kern {
            for (s0, g0) in gids.iter().enumerate() {
                let Some(id0) = *g0 else { continue };
                for (s1, g1) in gids.iter().enumerate() {
                    let Some(id1) = *g1 else { continue };
                    let pair = kern_tbl
                        .subtables
                        .into_iter()
                        .find_map(|st| st.glyphs_kerning(id0, id1))
                        .unwrap_or(0);
                    kerning[s0][s1] = (pair as f32) / em;
                }
            }
        }
        Self::new(present, advances, kerning, chars)
    }

    pub(super) fn cached_expanse(font_bytes: &'static [u8]) -> &'static Self {
        static EXPANSE_CACHE: OnceLock<GlyphMetricTable> = OnceLock::new();
        EXPANSE_CACHE.get_or_init(|| Self::build_from(font_bytes))
    }

    pub(super) fn slot_of(&self, ch: char) -> Option<u8> {
        let idx = GlyphCatalog::new().slot_index(ch)?;
        self.present[idx].then_some(idx as u8)
    }

    pub(super) fn advance_of(&self, ch: char) -> f32 {
        GlyphCatalog::new().slot_index(ch).map_or(0.50, |idx| self.advances[idx])
    }

    pub(super) fn kerning_between(&self, prev: char, next: char) -> f32 {
        let catalog = GlyphCatalog::new();
        let (Some(s0), Some(s1)) = (catalog.slot_index(prev), catalog.slot_index(next)) else {
            return 0.0;
        };
        self.kerning[s0][s1]
    }

    pub(super) fn visit_bakeable(&self, mut visit: impl FnMut(u8, char)) {
        for slot in 1..TOTAL_SLOTS {
            if self.present[slot] {
                visit(slot as u8, self.chars[slot]);
            }
        }
    }
}
