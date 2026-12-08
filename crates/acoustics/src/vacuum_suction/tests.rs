use super::{AcousticWave, AirflowVortex, IonicWhine, SuctionGulp, VacuumTurbine};
use crate::CadencedWave;

fn rms_energy(wave: &dyn AcousticWave, start_sec: f32, end_sec: f32) -> f32 {
    let rate = wave.sample_rate() as f32;
    let first = (start_sec * rate) as usize;
    let last = (end_sec * rate) as usize;
    let mut sum_sq = 0.0_f64;
    for idx in first..last {
        let s = f64::from(wave.amplitude_at((idx as f32) / rate));
        sum_sq += s * s;
    }
    (sum_sq / ((last - first).max(1) as f64)).sqrt() as f32
}

#[test]
fn test_vacuum_turbine_produces_smooth_bounded_impeller_hum() {
    let turbine = VacuumTurbine::eva_impeller();
    assert_eq!(turbine.sample_rate(), 48_000);
    assert!(turbine.amplitude_at(0.0).abs() < 1e-4, "onset must start smoothly at zero");
    assert!(rms_energy(&turbine, 0.04, 0.34) > 0.12, "impeller must sustain audible hum");
    assert_eq!(turbine.amplitude_at(0.45), 0.0, "tail must terminate cleanly");
}

#[test]
fn test_vacuum_decorator_chain_adds_airflow_ionic_whine_and_cleave_gulp() {
    let turbine = VacuumTurbine::eva_impeller();
    let vortex = AirflowVortex::new(turbine, 29.0, 0.34, 419);
    let ionic = IonicWhine::new(vortex, 940.0, 0.22);
    let gulp = SuctionGulp::new(ionic, 0.04, 780.0, 0.36);

    let turbine_wav = turbine.riff_wave();
    let vortex_wav = vortex.riff_wave();
    let ionic_wav = ionic.riff_wave();
    let gulp_wav = gulp.riff_wave();

    assert_ne!(turbine_wav, vortex_wav, "AirflowVortex decorator must alter waveform");
    assert_ne!(vortex_wav, ionic_wav, "IonicWhine decorator must alter waveform");
    assert_ne!(ionic_wav, gulp_wav, "SuctionGulp decorator must alter waveform");
    assert!(
        rms_energy(&gulp, 0.04, 0.16) > rms_energy(&ionic, 0.04, 0.16),
        "SuctionGulp must boost pneumatic intake window"
    );
}

#[test]
fn test_cadenced_suction_beam_and_gulp_vary_across_all_eight_stages() {
    let beam_waves: Vec<Vec<u8>> = (0..8).map(|c| CadencedWave::suction_beam(c).stereo_riff_wave()).collect();
    let gulp_waves: Vec<Vec<u8>> = (0..8).map(|c| CadencedWave::suction_gulp(c).stereo_riff_wave()).collect();
    for i in 0..8 {
        assert_ne!(beam_waves[i], gulp_waves[i], "cleave gulp must differ from warming suction pulse");
        for j in (i + 1)..8 {
            assert_ne!(beam_waves[i], beam_waves[j]);
            assert_ne!(gulp_waves[i], gulp_waves[j]);
        }
    }
}
