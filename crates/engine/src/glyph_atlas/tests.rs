use super::{
    GlyphAtlas, KerningAtlas, VectorSdfAtlas, ATLAS_BYTES, ATLAS_COLS, ATLAS_WIDTH, CELL_DIM,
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
fn test_vector_sdf_atlas_bakes_crisp_interior_and_open_g_cavity() {
    let atlas = VectorSdfAtlas::expanse();
    let mut buf = vec![0u8; ATLAS_BYTES];
    atlas.bake_sdf(&mut buf);

    let g_slot = atlas.slot_of('G').expect("G must have an SDF slot");
    let left_stem = sample_cell(&buf, g_slot, 0.22, 0.50);
    let crossbar = sample_cell(&buf, g_slot, 0.66, 0.52);
    let upper_right_gap = sample_cell(&buf, g_slot, 0.78, 0.38);
    let inner_cavity = sample_cell(&buf, g_slot, 0.48, 0.34);

    assert!(left_stem > 190, "G left stem must be solid inside SDF, got {left_stem}");
    assert!(crossbar > 190, "G crossbar must be solid inside SDF, got {crossbar}");
    assert!(upper_right_gap < 110, "G upper-right opening must remain cleanly open, got {upper_right_gap}");
    assert!(inner_cavity < 80, "G interior cavity must remain cleanly open, got {inner_cavity}");
}

#[test]
fn test_proportional_advances_and_kerning_atlas_decorator() {
    let atlas = KerningAtlas::expanse();
    assert!(atlas.advance_of('I') < atlas.advance_of('A'));
    assert!(atlas.advance_of('A') < atlas.advance_of('W'));
    assert!(atlas.kerning_between('A', 'V') < 0.0, "AV pair must tighten optically");
    assert!(atlas.kerning_between('C', 'A') > 0.0, "CA pair must keep crisp breathing room");
}
