mod epoch;

pub use epoch::{DiurnalEpoch, MeasuredEpoch, OvercastCanopyEpoch};

use std::sync::Mutex;
use glam::{Mat4, Vec3};

use engine::{FramePass, FrustumRayBasis, GraphicPipeline, Mesh};
use crate::aurora_cadence::AuroraCadence;
use crate::aurora_canopy::AuroraCanopy;
use crate::celestial::CelestialCadence;
use crate::clock::{MonotonicTime, SystemClock};
use crate::firmament::{
    BakedSkyFirmament, SkyFirmament, VaultBackdrop, VaultEphemeris, VaultGlow, VaultLuminance,
    VaultView,
};
use crate::rayleigh_shell::{SyncedShellPair, UniformEnvelopeSource};

trait EphemerisPacketSource {
    fn decode_ephemeris(&self) -> VaultEphemeris;
}

struct SyncedEphemerisPacket {
    planet_cubes: [[f32; 4]; 8],
    occluder: [f32; 4],
    shell_pair: SyncedShellPair,
}

impl SyncedEphemerisPacket {
    const fn new(
        planet_cubes: [[f32; 4]; 8],
        occluder: [f32; 4],
        shell_pair: SyncedShellPair,
    ) -> Self {
        Self { planet_cubes, occluder, shell_pair }
    }
}

impl EphemerisPacketSource for SyncedEphemerisPacket {
    fn decode_ephemeris(&self) -> VaultEphemeris {
        if self.planet_cubes[7][3] > 0.0001 {
            VaultEphemeris::active(
                self.planet_cubes,
                self.occluder,
                self.shell_pair.decode_shell(),
            )
        } else {
            VaultEphemeris::dormant()
        }
    }
}

/// `wgpu` graphic pipeline driving `128×64` `2 Hz` Atmosphere Sky-LUT, `1024²` Sun Shadow, and `8-Byte` `PackedQuad`s (`3` fields).
pub struct DiurnalPipeline {
    epoch: Box<dyn DiurnalEpoch>,
    sky: Box<dyn SkyFirmament>,
    ephemeris_state: Mutex<VaultEphemeris>,
}

impl DiurnalPipeline {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        epoch: Box<dyn DiurnalEpoch>,
        sky: Box<dyn SkyFirmament>,
        ephemeris_state: Mutex<VaultEphemeris>,
    ) -> Self {
        Self { epoch, sky, ephemeris_state }
    }

    fn execute_pass(
        &self,
        pass: &mut dyn FramePass,
        mesh: &dyn Mesh,
        view_proj: &Mat4,
        draw_sky: impl FnOnce(&dyn SkyFirmament, &mut dyn FramePass, Vec3, &VaultView, &VaultGlow, &VaultEphemeris),
    ) {
        let (frustum, cam_pos) = FrustumRayBasis::from_view_proj(*view_proj);
        let pass_ephemeris = *self
            .ephemeris_state
            .lock()
            .expect("VaultEphemeris lock poisoned");
        let (light_direction, vault_view, vault_glow) =
            self.epoch.evaluate_pass(frustum, cam_pos, &pass_ephemeris);
        vault_glow.clear_backdrop(pass);
        draw_sky(self.sky.as_ref(), pass, cam_pos, &vault_view, &vault_glow, &pass_ephemeris);
        pass.bind_camera(*view_proj, light_direction);
        mesh.draw(pass);
    }
}

impl GraphicPipeline for DiurnalPipeline {
    fn sync_ephemeris(
        &self,
        planet_cubes: &[[f32; 4]; 8],
        eclipse_occluder: [f32; 4],
        atmo_shell: [[f32; 4]; 4],
    ) {
        let mut guard = self.ephemeris_state.lock().expect("VaultEphemeris lock poisoned");
        let packet = SyncedEphemerisPacket::new(
            *planet_cubes,
            eclipse_occluder,
            SyncedShellPair::new(atmo_shell),
        );
        *guard = packet.decode_ephemeris();
    }

    fn render(&self, pass: &mut dyn FramePass, mesh: &dyn Mesh, view_proj: &Mat4) {
        self.execute_pass(pass, mesh, view_proj, |sky, p, cam, view, glow, eph| {
            sky.draw_firmament(p, cam, view, glow, eph);
        });
    }

    fn render_monitor(&self, pass: &mut dyn FramePass, mesh: &dyn Mesh, view_proj: &Mat4) {
        self.execute_pass(pass, mesh, view_proj, |sky, p, cam, view, glow, eph| {
            sky.draw_cached_firmament(p, cam, view, glow, eph);
        });
    }
}

/// Focused contract assembling a `DiurnalPipeline` outside constructors.
pub trait DiurnalStageAssembly {
    fn assemble_stage(self) -> Box<dyn GraphicPipeline>;
}

/// Declarative specification of celestial cadence, aurora cadence, and aurora canopy (`3` private fields).
pub struct WgpuDiurnalStage {
    cadence: Box<dyn CelestialCadence>,
    aurora: Box<dyn AuroraCadence>,
    canopy: Box<dyn AuroraCanopy>,
}

impl WgpuDiurnalStage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(
        cadence: Box<dyn CelestialCadence>,
        aurora: Box<dyn AuroraCadence>,
        canopy: Box<dyn AuroraCanopy>,
    ) -> Self {
        Self { cadence, aurora, canopy }
    }
}

impl DiurnalStageAssembly for WgpuDiurnalStage {
    fn assemble_stage(self) -> Box<dyn GraphicPipeline> {
        let clock = Box::new(SystemClock::new());
        let start = clock.current_instant();
        let epoch = Box::new(OvercastCanopyEpoch::new(MeasuredEpoch::new(
            self.cadence,
            self.aurora,
            clock,
            start,
        )));
        let sky = Box::new(BakedSkyFirmament::paced(VaultBackdrop::new(self.canopy)));
        Box::new(DiurnalPipeline::new(epoch, sky, Mutex::new(VaultEphemeris::dormant())))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use glam::{Mat4, Vec3, Vec4};
    use engine::{
        BlendPassMode, BufferSlot, FirmamentUniform, FramePass, GraphicPipeline, ModuleInstance,
        QuadBatch, SKY_CUBE_FACES, SKY_CUBE_FACE_DIM,
    };
    use crate::aurora_cadence::NightlyAuroraCadence;
    use crate::aurora_canopy::VoidCanopy;
    use crate::celestial::TerrestrialCadence;
    use crate::clock::MonotonicTime;
    use crate::firmament::{BakedSkyFirmament, VaultBackdrop, VaultEphemeris, VoidMesh};
    use super::{DiurnalPipeline, MeasuredEpoch};

    struct SteppedClock {
        now: Arc<Mutex<Instant>>,
    }

    impl SteppedClock {
        fn new(now: Arc<Mutex<Instant>>) -> Self {
            Self { now }
        }
    }

    impl MonotonicTime for SteppedClock {
        fn current_instant(&self) -> Instant {
            *self.now.lock().expect("clock lock poisoned")
        }
    }

    struct LutCapturePass {
        last_lut: Vec<u8>,
        uploads: u32,
    }

    impl LutCapturePass {
        fn empty() -> Self {
            Self { last_lut: Vec::new(), uploads: 0 }
        }
    }

    impl FramePass for LutCapturePass {
        fn clear_sky(&mut self, _: Vec4) {}
        fn clear_depth_layer(&mut self) {}
        fn bind_camera(&mut self, _: Mat4, _: Vec3) {}
        fn apply_model(&mut self, _: Mat4) {}
        fn select_blend(&mut self, _: BlendPassMode) {}
        fn upload_sky_lut(&mut self, rgba8_texels: &[u8]) {
            self.last_lut.clear();
            self.last_lut.extend_from_slice(rgba8_texels);
            self.uploads += 1;
        }
        fn draw_sky_lut(&mut self, _: FirmamentUniform) {}
        fn draw_packed_quads(&mut self, _: BufferSlot, _: u32, _: [f32; 4]) {}
        fn draw_free_quads(&mut self, _: BufferSlot, _: u32) {}
        fn stream_quads(&mut self, _: &QuadBatch) {}
        fn draw_module_instances(&mut self, _: &[ModuleInstance]) {}
    }

    fn face_luminance(texels: &[u8], face: usize) -> f32 {
        let face_len = (SKY_CUBE_FACE_DIM as usize) * (SKY_CUBE_FACE_DIM as usize) * 4;
        let slice = &texels[face * face_len..(face + 1) * face_len];
        let sum: u64 = slice.chunks_exact(4).map(|px| u64::from(px[0]) + u64::from(px[1]) + u64::from(px[2])).sum();
        (sum as f32) / ((SKY_CUBE_FACE_DIM * SKY_CUBE_FACE_DIM * 3) as f32 * 255.0)
    }

    #[test]
    fn test_monitor_pass_at_lower_altitude_never_corrupts_nose_cam_sky_cubemap() {
        let origin = Instant::now();
        let clock_cell = Arc::new(Mutex::new(origin));
        let epoch = Box::new(MeasuredEpoch::new(
            Box::new(TerrestrialCadence::new()),
            Box::new(NightlyAuroraCadence::new()),
            Box::new(SteppedClock::new(Arc::clone(&clock_cell))),
            origin,
        ));
        let pipeline = DiurnalPipeline::new(
            epoch,
            Box::new(BakedSkyFirmament::paced(VaultBackdrop::new(Box::new(VoidCanopy::new())))),
            Mutex::new(VaultEphemeris::dormant()),
        );
        let mut cubes = [[0.0_f32; 4]; 8];
        cubes[7] = [0.0, 1.0, 0.0, 0.005];
        let shell_at = |y: f32| [[0.0, y, 0.0, 64.0], [0.18, 0.56, 1.0, 19.2], [0.0; 4], [0.0; 4]];

        let proj = Mat4::perspective_rh(65.0_f32.to_radians(), 16.0 / 9.0, 0.03, 65_536.0);
        let nose_vp = proj * Mat4::look_to_rh(Vec3::new(0.0, 77.4, 0.0), Vec3::Y, Vec3::NEG_Z);
        let belly_vp = proj * Mat4::look_to_rh(Vec3::new(0.0, 65.5, 0.0), Vec3::NEG_Y, Vec3::Z);
        let mesh = VoidMesh::new();
        let mut pass = LutCapturePass::empty();

        pipeline.sync_ephemeris(&cubes, [0.0; 4], shell_at(77.4));
        pipeline.render(&mut pass, &mesh, &nose_vp);
        let nose_lut = pass.last_lut.clone();
        assert_eq!(pass.uploads, 1);

        // Advance past 1/6 cubemap cadence and render secondary Belly-Cam monitor tile:
        for tick in 1..=6 {
            *clock_cell.lock().unwrap() = origin + Duration::from_millis(tick * 90);
            pipeline.render_monitor(&mut pass, &mesh, &belly_vp);
            assert_eq!(
                pass.uploads, 1,
                "Offscreen monitor pass on tick {tick} must never bake or upload sky LUT"
            );
            assert_eq!(
                pass.last_lut, nose_lut,
                "Secondary Belly-Cam pass on tick {tick} must never brighten Nose-Cam sky cubemap faces"
            );
        }

        // Switching primary camera down to Belly-Cam altitude must immediately rebake all 6 faces atomically:
        pipeline.sync_ephemeris(&cubes, [0.0; 4], shell_at(65.5));
        *clock_cell.lock().unwrap() = origin + Duration::from_millis(550);
        let prev_uploads = pass.uploads;
        pipeline.render(&mut pass, &mesh, &belly_vp);
        assert_eq!(pass.uploads, prev_uploads + 1, "Altitude shift must trigger atomic full-cube rebake");
        for face in 0..(SKY_CUBE_FACES as usize) {
            let belly_lum = face_luminance(&pass.last_lut, face);
            let nose_lum = face_luminance(&nose_lut, face);
            assert!(
                belly_lum > nose_lum + 0.02 || face == 3,
                "Face {face} must update atomically when switching from Nose ({nose_lum:.3}) to Belly ({belly_lum:.3})"
            );
        }
    }
}
