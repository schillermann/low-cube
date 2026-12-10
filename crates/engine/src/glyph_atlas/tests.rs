use super::{
    GlyphAtlas, KerningAtlas, TrueTypeSdfAtlas, ATLAS_BYTES, ATLAS_COLS, ATLAS_WIDTH, CELL_DIM,
};

fn sample_cell(buf: &[u8], slot: u8, nx: f32, ny: f32) -> u8 {
    let col = (slot as u32) % ATLAS_COLS;
    let row = (slot as u32) / ATLAS_COLS;
    let px = ((nx.clamp(0.0, 0.999)) * (CELL_DIM as f32)) as u32;
    let py = ((ny.clamp(0.0, 0.999)) * (CELL_DIM as f32)) as u32;
    let idx = ((row * CELL_DIM + py) * ATLAS_WIDTH + (col * CELL_DIM + px)) as usize;
    buf[idx]
}

#[test]
fn test_truetype_sdf_atlas_bakes_rajdhani_contours_with_open_g_cavity() {
    let atlas = TrueTypeSdfAtlas::expanse();
    let mut buf = vec![0u8; ATLAS_BYTES];
    atlas.bake_sdf(&mut buf);

    let g_slot = atlas.slot_of('G').expect("Rajdhani TTF must contain glyph G");
    let inner_cavity = sample_cell(&buf, g_slot, 0.50, 0.44);
    let corner_outside = sample_cell(&buf, g_slot, 0.05, 0.05);

    let mut solid_texels = 0usize;
    let col = (g_slot as u32) % ATLAS_COLS;
    let row = (g_slot as u32) / ATLAS_COLS;
    for py in 0..CELL_DIM {
        for px in 0..CELL_DIM {
            let idx = ((row * CELL_DIM + py) * ATLAS_WIDTH + (col * CELL_DIM + px)) as usize;
            if buf[idx] >= 128 {
                solid_texels += 1;
            }
        }
    }
    assert!(solid_texels > 1200 && solid_texels < 8000, "G must have crisp TrueType stroke area, got {solid_texels}");
    assert!(inner_cavity < 110, "G interior cavity must remain cleanly open, got {inner_cavity}");
    assert_eq!(corner_outside, 0, "Cell margin outside SDF spread must be zero");
}

#[test]
fn test_rajdhani_proportional_advances_and_kerning_atlas_decorator() {
    let raw = TrueTypeSdfAtlas::expanse();
    let tracked = KerningAtlas::expanse();
    assert!(tracked.advance_of('I') < tracked.advance_of('A'));
    assert!(tracked.advance_of('A') < tracked.advance_of('W'));
    assert!(tracked.slot_of('a').is_some() && tracked.slot_of('a') != tracked.slot_of('A'));
    assert!(tracked.kerning_between('C', 'A') > raw.kerning_between('C', 'A'));
}
