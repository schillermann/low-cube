use super::{AcousticWave, AirflowVortex, IntakeClunk, StratumGrain, StratumTimbre, VacuumTurbine};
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
fn test_vacuum_turbine_produces_subtle_warm_impeller_undertone() {
    let turbine = VacuumTurbine::eva_impeller();
    assert_eq!(turbine.sample_rate(), 48_000);
    assert!(turbine.amplitude_at(0.0).abs() < 1e-4, "onset must start smoothly at zero");
    let hum = rms_energy(&turbine, 0.03, 0.22);
    assert!(hum > 0.05 && hum < 0.16, "impeller undertone must stay subtle and warm (rms={hum})");
    assert_eq!(turbine.amplitude_at(0.32), 0.0, "tail must terminate cleanly");
}

#[test]
fn test_vacuum_decorator_chain_adds_airflow_material_grain_and_intake_clunk() {
    let turbine = VacuumTurbine::eva_impeller();
    let vortex = AirflowVortex::new(turbine, 7.5, 0.24, 419);
    let grain = StratumGrain::new(vortex, StratumTimbre::Stone, 0.62, 0);
    let clunk = IntakeClunk::new(grain, 0.03, 154.0, 0.42);

    let turbine_wav = turbine.riff_wave();
    let vortex_wav = vortex.riff_wave();
    let grain_wav = grain.riff_wave();
    let clunk_wav = clunk.riff_wave();

    assert_ne!(turbine_wav, vortex_wav, "AirflowVortex decorator must alter waveform");
    assert_ne!(vortex_wav, grain_wav, "StratumGrain decorator must alter waveform");
    assert_ne!(grain_wav, clunk_wav, "IntakeClunk decorator must alter waveform");
    assert!(
        rms_energy(&clunk, 0.03, 0.13) > rms_energy(&grain, 0.03, 0.13),
        "IntakeClunk must boost pneumatic chute-impact window"
    );
}

#[test]
fn test_material_timbres_produce_distinct_beam_and_cleave_signatures() {
    let timbres = [
        StratumTimbre::Loam,
        StratumTimbre::Stone,
        StratumTimbre::Timber,
        StratumTimbre::Alloy,
    ];
    let beams: Vec<Vec<u8>> = timbres
        .iter()
        .map(|&t| CadencedWave::suction_beam_for(t, 0).stereo_riff_wave())
        .collect();
    let cleaves: Vec<Vec<u8>> = timbres
        .iter()
        .map(|&t| CadencedWave::suction_gulp_for(t, 0).stereo_riff_wave())
        .collect();
    for i in 0..timbres.len() {
        assert_ne!(beams[i], cleaves[i], "cleave must differ from warming pulse for {:?}", timbres[i]);
        for j in (i + 1)..timbres.len() {
            assert_ne!(beams[i], beams[j], "{:?} and {:?} beams must differ", timbres[i], timbres[j]);
            assert_ne!(cleaves[i], cleaves[j], "{:?} and {:?} cleaves must differ", timbres[i], timbres[j]);
        }
    }
}

#[test]
fn test_cadenced_suction_beam_and_gulp_vary_across_all_eight_stages() {
    let beam_waves: Vec<Vec<u8>> = (0..8).map(|c| CadencedWave::suction_beam(c).stereo_riff_wave()).collect();
    let gulp_waves: Vec<Vec<u8>> = (0..8).map(|c| CadencedWave::suction_gulp(c).stereo_riff_wave()).collect();
    for i in 0..8 {
        assert_ne!(beam_waves[i], gulp_waves[i], "cleave clunk must differ from warming suction pulse");
        for j in (i + 1)..8 {
            assert_ne!(beam_waves[i], beam_waves[j]);
            assert_ne!(gulp_waves[i], gulp_waves[j]);
        }
    }
}
