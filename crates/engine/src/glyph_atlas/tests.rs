use super::{
    CachedAtlas, GlyphAtlas, KerningAtlas, SdfMipChain, TrueTypeSdfAtlas, ATLAS_BYTES,
    ATLAS_CHANNELS, ATLAS_COLS, ATLAS_HEIGHT, ATLAS_MIP_LEVELS, ATLAS_WIDTH, CELL_DIM,
};

fn sample_rgba(buf: &[u8], slot: u8, nx: f32, ny: f32) -> [u8; 4] {
    let col = (slot as u32) % ATLAS_COLS;
    let row = (slot as u32) / ATLAS_COLS;
    let px = ((nx.clamp(0.0, 0.999)) * (CELL_DIM as f32)) as u32;
    let py = ((ny.clamp(0.0, 0.999)) * (CELL_DIM as f32)) as u32;
    let idx = (((row * CELL_DIM + py) * ATLAS_WIDTH + (col * CELL_DIM + px)) * ATLAS_CHANNELS) as usize;
    [buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3]]
}

fn median_u8(rgba: [u8; 4]) -> u8 {
    rgba[0].min(rgba[1]).max(rgba[0].max(rgba[1]).min(rgba[2]))
}

#[test]
fn test_truetype_sdf_atlas_bakes_rajdhani_mtsdf_with_sharp_corners_and_open_g_cavity() {
    let atlas = TrueTypeSdfAtlas::expanse();
    let mut buf = vec![0u8; ATLAS_BYTES];
    atlas.bake_sdf(&mut buf);

    let g_slot = atlas.slot_of('G').expect("Rajdhani TTF must contain glyph G");
    let inner_cavity = median_u8(sample_rgba(&buf, g_slot, 0.50, 0.44));
    let corner_outside = sample_rgba(&buf, g_slot, 0.05, 0.05);

    let (mut solid_texels, mut corner_channel_splits) = (0usize, 0usize);
    let col = (g_slot as u32) % ATLAS_COLS;
    let row = (g_slot as u32) / ATLAS_COLS;
    for py in 0..CELL_DIM {
        for px in 0..CELL_DIM {
            let idx = (((row * CELL_DIM + py) * ATLAS_WIDTH + (col * CELL_DIM + px)) * ATLAS_CHANNELS) as usize;
            let rgba = [buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3]];
            let med = median_u8(rgba);
            if med >= 128 {
                solid_texels += 1;
            }
            if rgba[0] != rgba[1] || rgba[1] != rgba[2] {
                corner_channel_splits += 1;
            }
        }
    }
    assert!(solid_texels > 300 && solid_texels < 2000, "G must have crisp TrueType stroke area, got {solid_texels}");
    assert!(corner_channel_splits > 120, "MTSDF must separate RGB channels around Rajdhani corners, got {corner_channel_splits}");
    assert!(inner_cavity < 110, "G interior cavity must remain cleanly open, got {inner_cavity}");
    assert_eq!(corner_outside, [0, 0, 0, 0], "Cell margin outside MTSDF spread must be zero");

    for ch in ['S', 'Y', 'L', 'I', 'N', 'K', '0', '1', '6', '[', ']', '/'] {
        let slot = atlas.slot_of(ch).unwrap_or_else(|| panic!("Missing glyph '{ch}'"));
        let (scol, srow) = ((slot as u32) % ATLAS_COLS, (slot as u32) / ATLAS_COLS);
        let (mut solid, mut splits) = (0usize, 0usize);
        for py in 0..CELL_DIM {
            for px in 0..CELL_DIM {
                let idx = (((srow * CELL_DIM + py) * ATLAS_WIDTH + (scol * CELL_DIM + px)) * ATLAS_CHANNELS) as usize;
                let rgba = [buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3]];
                let med = median_u8(rgba);
                assert_eq!(
                    med >= 128,
                    rgba[3] >= 128,
                    "Glyph '{ch}' texel ({px},{py}) MSDF median {med} must match true SDF alpha {}",
                    rgba[3]
                );
                if med >= 128 {
                    solid += 1;
                }
                if rgba[0] != rgba[1] || rgba[1] != rgba[2] {
                    splits += 1;
                }
            }
        }
        assert!(solid > 80 && splits > 40, "Glyph '{ch}' must bake solid MTSDF strokes with multi-channel corners (solid={solid}, splits={splits})");
    }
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

#[test]
fn test_extended_latin_umlauts_and_hud_symbols_occupy_unique_slots() {
    let atlas = TrueTypeSdfAtlas::expanse();
    let cached = CachedAtlas::expanse();
    let mut seen = std::collections::HashSet::new();
    for ch in ['ä', 'ö', 'ü', 'ß', 'Ä', 'Ö', 'Ü', '°', '•', '×', '±'] {
        let slot = atlas.slot_of(ch).unwrap_or_else(|| panic!("Missing glyph slot for '{ch}'"));
        assert_eq!(cached.slot_of(ch), Some(slot), "CachedAtlas decorator must match slot of '{ch}'");
        assert!(
            (cached.advance_of(ch) - atlas.advance_of(ch)).abs() < 1e-6,
            "CachedAtlas decorator must match advance of '{ch}'"
        );
        assert!(slot >= 95, "Extended glyph '{ch}' must live in slots 95..127, got {slot}");
        assert!(seen.insert(slot), "Duplicate atlas slot {slot} for '{ch}'");
        assert!(atlas.advance_of(ch) > 0.15, "Extended glyph '{ch}' must report real advance");
    }
}

#[test]
fn test_sdf_mip_chain_streams_expected_five_mip_dimensions() {
    let base = vec![180u8; ATLAS_BYTES];
    let mut dims = Vec::new();
    SdfMipChain::from_atlas(&base).visit_levels(ATLAS_MIP_LEVELS, |mip, w, h, texels| {
        assert_eq!(texels.len(), (w * h * ATLAS_CHANNELS) as usize);
        dims.push((mip, w, h));
    });
    assert_eq!(
        dims,
        vec![
            (0, ATLAS_WIDTH, ATLAS_HEIGHT),
            (1, ATLAS_WIDTH / 2, ATLAS_HEIGHT / 2),
            (2, ATLAS_WIDTH / 4, ATLAS_HEIGHT / 4),
            (3, ATLAS_WIDTH / 8, ATLAS_HEIGHT / 8),
            (4, ATLAS_WIDTH / 16, ATLAS_HEIGHT / 16),
        ]
    );
}
