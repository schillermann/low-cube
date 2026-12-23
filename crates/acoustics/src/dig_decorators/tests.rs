use crate::PalmScrape;
use super::{AcousticWave, CadencedWave};

fn zero_crossings(wave: &dyn AcousticWave) -> usize {
    let rate = wave.sample_rate() as f32;
    let frames = (wave.sample_rate() / 3) as usize;
    let samples: Vec<f32> = (0..frames).map(|i| wave.amplitude_at((i as f32) / rate)).collect();
    samples.windows(2).filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0)).count()
}

#[test]
fn test_palm_dig_cadence_raises_pitch_and_brightens_over_raw_tape() {
    for variant in 0..8u32 {
        let raw_zc = zero_crossings(&PalmScrape::stroke(variant as usize));
        let crisp_zc = zero_crossings(&CadencedWave::palm(variant));
        assert!(
            crisp_zc > raw_zc * 2,
            "palm dig variant {variant} must sound brighter/higher than raw tape ({crisp_zc} vs {raw_zc})"
        );
    }
}

#[test]
fn test_palm_dig_bakes_clean_48khz_stereo_with_gentle_hand_alternation_and_soft_onset() {
    let even = CadencedWave::palm(0).stereo_riff_wave();
    let odd = CadencedWave::palm(1).stereo_riff_wave();
    assert_eq!(u16::from_le_bytes([even[22], even[23]]), 2);
    assert_eq!(u32::from_le_bytes([even[24], even[25], even[26], even[27]]), 48_000);

    let onset_l = i16::from_le_bytes([even[44], even[45]]).abs();
    let onset_r = i16::from_le_bytes([even[46], even[47]]).abs();
    assert!(onset_l < 120 && onset_r < 120, "onset must fade smoothly without click");

    let channel_rms = |wav: &[u8]| -> (f64, f64) {
        let (mut l2, mut r2) = (0.0_f64, 0.0_f64);
        for frame in wav[44..].chunks_exact(4) {
            let l = f64::from(i16::from_le_bytes([frame[0], frame[1]]));
            let r = f64::from(i16::from_le_bytes([frame[2], frame[3]]));
            l2 += l * l;
            r2 += r * r;
        }
        (l2.sqrt(), r2.sqrt())
    };
    let (e_l, e_r) = channel_rms(&even);
    let (o_l, o_r) = channel_rms(&odd);
    assert!(e_r > e_l, "even stroke should lean gently right ({e_r} vs {e_l})");
    assert!(o_l > o_r, "odd stroke should lean gently left ({o_l} vs {o_r})");
}
