mod contour;
mod metrics;
mod msdf_field;
#[cfg(test)]
mod tests;

use ttf_parser::Face;
use self::contour::GlyphContour;
use self::metrics::{GlyphCatalog, GlyphMetricTable};
use self::msdf_field::MsdfField;

pub const ATLAS_COLS: u32 = 16;
pub const ATLAS_ROWS: u32 = 8;
pub const CELL_DIM: u32 = 64;
pub const ATLAS_CHANNELS: u32 = 4;
pub const ATLAS_WIDTH: u32 = ATLAS_COLS * CELL_DIM;
pub const ATLAS_HEIGHT: u32 = ATLAS_ROWS * CELL_DIM;
pub const ATLAS_BYTES: usize = (ATLAS_WIDTH * ATLAS_HEIGHT * ATLAS_CHANNELS) as usize;
pub const ATLAS_MIP_LEVELS: u32 = 5;
pub const SDF_GLOW_BASE: f32 = -16.0;
pub const SDF_BOX_EM_SPAN: f32 = 1.05;
pub const SDF_SPREAD: f32 = 0.12;

/// Immutable `Rgba8Unorm` MTSDF mipmap chain emitting successively 2×2 box-filtered levels (`3` private fields).
#[derive(Clone, Debug)]
pub struct SdfMipChain {
    width: u32,
    height: u32,
    texels: Vec<u8>,
}

impl SdfMipChain {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(width: u32, height: u32, texels: Vec<u8>) -> Self {
        Self { width, height, texels }
    }

    pub fn from_atlas(bytes: &[u8]) -> Self {
        Self::new(ATLAS_WIDTH, ATLAS_HEIGHT, bytes.to_vec())
    }

    fn downsampled(&self) -> Self {
        let (nw, nh) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let channels = ATLAS_CHANNELS as usize;
        let mut next = vec![0u8; (nw * nh) as usize * channels];
        let stride = (self.width as usize) * channels;
        for y in 0..nh {
            let (sy0, sy1) = ((y * 2) as usize * stride, (y * 2 + 1) as usize * stride);
            for x in 0..nw {
                let sx = (x * 2) as usize * channels;
                let dst = ((y * nw + x) as usize) * channels;
                for c in 0..channels {
                    let sum = u32::from(self.texels[sy0 + sx + c])
                        + u32::from(self.texels[sy0 + sx + channels + c])
                        + u32::from(self.texels[sy1 + sx + c])
                        + u32::from(self.texels[sy1 + sx + channels + c]);
                    next[dst + c] = ((sum + 2) / 4) as u8;
                }
            }
        }
        Self::new(nw, nh, next)
    }

    /// Streams each mip level `(mip, width, height, texels)` into `upload` via Tell-Don't-Ask.
    pub fn visit_levels(self, levels: u32, mut upload: impl FnMut(u32, u32, u32, &[u8])) {
        let mut current = self;
        for mip in 0..levels {
            upload(mip, current.width, current.height, &current.texels);
            if mip + 1 >= levels {
                break;
            }
            current = current.downsampled();
        }
    }
}

const RAJDHANI_SEMIBOLD_TTF: &[u8] = include_bytes!("../../assets/rajdhani_semibold.ttf");

/// Focused contract for an analytical Signed-Distance-Field typography atlas and kerning metrics.
pub trait GlyphAtlas {
    fn bake_sdf(&self, out: &mut [u8]);
    fn slot_of(&self, ch: char) -> Option<u8>;
    fn advance_of(&self, ch: char) -> f32;
    fn kerning_between(&self, prev: char, next: char) -> f32;
}

/// Pure TrueType Signed-Distance-Field atlas backed by an embedded Open-Source TTF (`2` private fields).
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
}

impl GlyphAtlas for TrueTypeSdfAtlas {
    fn bake_sdf(&self, out: &mut [u8]) {
        assert_eq!(out.len(), ATLAS_BYTES, "MTSDF atlas buffer must match 1024x512 Rgba8Unorm footprint");
        out.fill(0);
        let face = self.parsed_face();
        let units_per_em = face.units_per_em() as f32;
        let box_span = SDF_BOX_EM_SPAN * units_per_em;
        let inv_cell = 1.0 / (CELL_DIM as f32);
        let table = GlyphMetricTable::build_from(self.font_bytes);
        let mut cell_buf = vec![[0u8; 4]; (CELL_DIM * CELL_DIM) as usize];

        table.visit_bakeable(|slot, ch| {
            let Some(glyph_id) = face.glyph_index(ch) else {
                return;
            };
            let mut outline = GlyphContour::empty();
            if face.outline_glyph(glyph_id, &mut outline).is_none() || outline.empty_outline() {
                return;
            }
            let adv_w = face.glyph_hor_advance(glyph_id).unwrap_or(units_per_em as u16) as f32;
            let field = outline.into_msdf_field(adv_w, units_per_em, box_span);
            if field.empty_field() {
                return;
            }
            cell_buf.fill([0u8; 4]);
            let (x_lo, x_hi, y_lo, y_hi) = field.pixel_window(self.spread, CELL_DIM);
            for py in y_lo..=y_hi {
                let ny = ((py as f32) + 0.5) * inv_cell;
                let row_off = (py * CELL_DIM) as usize;
                for px in x_lo..=x_hi {
                    let nx = ((px as f32) + 0.5) * inv_cell;
                    cell_buf[row_off + (px as usize)] = field.sample_rgba(nx, ny, self.spread);
                }
            }
            MsdfField::heal_bilinear_clashes(&mut cell_buf, CELL_DIM, self.spread);
            let slot_u32 = u32::from(slot);
            let ox = (slot_u32 % ATLAS_COLS) * CELL_DIM;
            let oy = (slot_u32 / ATLAS_COLS) * CELL_DIM;
            for py in 0..CELL_DIM {
                let src_row = (py * CELL_DIM) as usize;
                let dst_row = (((oy + py) * ATLAS_WIDTH + ox) * ATLAS_CHANNELS) as usize;
                for px in 0..CELL_DIM {
                    let rgba = cell_buf[src_row + (px as usize)];
                    let dst = dst_row + (px * ATLAS_CHANNELS) as usize;
                    out[dst..dst + 4].copy_from_slice(&rgba);
                }
            }
        });
    }

    fn slot_of(&self, ch: char) -> Option<u8> {
        let idx = GlyphCatalog::new().slot_index(ch)?;
        if idx == 0 {
            return None;
        }
        self.parsed_face().glyph_index(ch).map(|_| idx as u8)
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
        let Some(kern_tbl) = face.tables().kern else {
            return 0.0;
        };
        let pair = kern_tbl
            .subtables
            .into_iter()
            .find_map(|st| st.glyphs_kerning(g0, g1))
            .unwrap_or(0);
        (pair as f32) / (face.units_per_em() as f32)
    }
}

/// Pure-OOP `GlyphAtlas` decorator memoizing per-glyph slots, advances, and kerning pairs in O(1) (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct CachedAtlas<A> {
    origin: A,
    table: &'static GlyphMetricTable,
}

impl<A> CachedAtlas<A> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: A, table: &'static GlyphMetricTable) -> Self {
        Self { origin, table }
    }
}

impl CachedAtlas<TrueTypeSdfAtlas> {
    /// Cached Expanse-profile Rajdhani SemiBold atlas eliminating per-frame TTF parsing.
    pub fn expanse() -> Self {
        Self::new(TrueTypeSdfAtlas::expanse(), GlyphMetricTable::cached_expanse(RAJDHANI_SEMIBOLD_TTF))
    }
}

impl<A: GlyphAtlas> GlyphAtlas for CachedAtlas<A> {
    fn bake_sdf(&self, out: &mut [u8]) {
        self.origin.bake_sdf(out);
    }

    fn slot_of(&self, ch: char) -> Option<u8> {
        self.table.slot_of(ch)
    }

    fn advance_of(&self, ch: char) -> f32 {
        self.table.advance_of(ch)
    }

    fn kerning_between(&self, prev: char, next: char) -> f32 {
        self.table.kerning_between(prev, next)
    }
}

/// Pure-OOP `GlyphAtlas` decorator applying crisp tracking and optical spacing over any `GlyphAtlas` (`2` fields).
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

impl KerningAtlas<CachedAtlas<TrueTypeSdfAtlas>> {
    /// Expanse-tuned cached Rajdhani SemiBold typography decorator chain (`Kerning -> Cached -> TrueTypeSdf`).
    pub fn expanse() -> Self {
        Self::new(CachedAtlas::expanse(), 0.04)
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
