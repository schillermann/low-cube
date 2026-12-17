use std::sync::Mutex;
use glam::Vec3;
use engine::{
    FirmamentUniform, FramePass, PacedCubemap, SkyCubeCadence, SkyLutMedium, SkySightBasis,
};
use crate::aurora_canopy::AuroraCanopy;
use crate::rayleigh_shell::{AtmosphericEnvelope, AtmosphericShell, PlateauZenith, ZenithField};
use super::{FirmamentEphemeris, SkyFirmament, VaultEphemeris, VaultGlow, VaultView};

struct ShellLutProbe {
    shell: AtmosphericShell,
    sun_dir: Vec3,
}

impl ShellLutProbe {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(shell: AtmosphericShell, sun_dir: Vec3) -> Self {
        Self { shell, sun_dir }
    }
}

impl SkyLutMedium for ShellLutProbe {
    fn sample_sky_ray(&self, ray_dir: Vec3) -> [f32; 4] {
        self.shell.sample_lut_ray(ray_dir, self.sun_dir)
    }
}

/// Focused contract hashing an atmospheric shell and sun direction into a 4-word cubemap cache key.
trait CubemapKey {
    fn key_words(&self) -> [u32; 4];
}

/// Immutable 4-word sky-cubemap cache signature hashing altitude, zenith orientation, tint, and sun direction (`2` private fields).
#[derive(Clone, Copy, Debug)]
struct SkySignature {
    shell: AtmosphericShell,
    sun_dir: Vec3,
}

impl SkySignature {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(shell: AtmosphericShell, sun_dir: Vec3) -> Self {
        Self { shell, sun_dir }
    }
}

impl CubemapKey for SkySignature {
    fn key_words(&self) -> [u32; 4] {
        self.shell.transfer_shell_quad(|q| {
            let rel_cam = Vec3::new(q[0][0], q[0][1], q[0][2]);
            let body_half = q[0][3];
            let thickness = q[1][3];
            let alt_bucket = if thickness > 0.01 {
                let cheb = rel_cam.abs().max_element();
                (((cheb - body_half) / thickness).clamp(-1.0, 4.0) * 24.0).round() as i32 as u32
            } else {
                0
            };
            let zenith = if thickness > 0.01 {
                PlateauZenith::new().zenith_at(rel_cam)
            } else {
                Vec3::Y
            };
            let zenith_key = ((zenith.x * 16.0).round() as i32 as u32)
                ^ (((zenith.y * 16.0).round() as i32 as u32).rotate_left(10))
                ^ (((zenith.z * 16.0).round() as i32 as u32).rotate_left(20));
            [
                body_half.to_bits() ^ alt_bucket.rotate_left(16),
                q[1][0].to_bits() ^ thickness.to_bits() ^ zenith_key,
                (self.sun_dir.x * 64.0) as i32 as u32,
                ((self.sun_dir.y * 64.0) as i32 as u32)
                    ^ ((self.sun_dir.z * 64.0) as i32 as u32).rotate_left(16),
            ]
        })
    }
}

/// Focused contract delivering unit-length celestial body directions for the firmament shader.
trait SkyBeaconRing {
    fn unit_beacons(&self) -> [[f32; 4]; 8];
}

/// Immutable CPU-side pre-normalizing ring for celestial body directions (`1` private field).
struct NormalizedBeaconRing {
    raw: [[f32; 4]; 8],
}

impl NormalizedBeaconRing {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(raw: [[f32; 4]; 8]) -> Self {
        Self { raw }
    }
}

impl SkyBeaconRing for NormalizedBeaconRing {
    fn unit_beacons(&self) -> [[f32; 4]; 8] {
        let mut out = [[0.0_f32; 4]; 8];
        for (dst, src) in out.iter_mut().zip(self.raw.iter()) {
            let dir = Vec3::new(src[0], src[1], src[2]).normalize_or_zero();
            *dst = [dir.x, dir.y, dir.z, src[3]];
        }
        out
    }
}

/// Stateless read-only `SkyFirmament` emitting `FirmamentUniform` against the resident GPU `t_sky_lut` (`1` private field).
pub struct VaultBackdrop {
    canopy: Box<dyn AuroraCanopy>,
}

impl VaultBackdrop {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(canopy: Box<dyn AuroraCanopy>) -> Self {
        Self { canopy }
    }
}

impl SkyFirmament for VaultBackdrop {
    fn draw_firmament(
        &self,
        pass: &mut dyn FramePass,
        cam_pos: Vec3,
        view: &VaultView,
        glow_state: &VaultGlow,
        ephemeris: &VaultEphemeris,
    ) {
        let [face_half, aurora_rad, ceiling_alt] = self.canopy.canopy_bounds();
        let (frustum, sun_dir, pole) = view.components();
        let (_, aurora_factor, _) = glow_state.components();

        ephemeris.transfer_sky_state(cam_pos, |planet_cubes, occluder, shell, (low_band, high_band)| {
            let up = if shell.airless() {
                Vec3::Y
            } else {
                PlateauZenith::new().zenith_at(cam_pos)
            };
            let uniform = FirmamentUniform::new(
                frustum.uniform_rows(),
                [
                    [sun_dir.x, sun_dir.y, sun_dir.z, aurora_factor],
                    [pole.x, pole.y, pole.z, ceiling_alt],
                    [cam_pos.x, cam_pos.y, cam_pos.z, face_half],
                    [up.x, up.y, up.z, aurora_rad],
                    occluder,
                    low_band,
                    high_band,
                ],
                NormalizedBeaconRing::new(*planet_cubes).unit_beacons(),
            );
            pass.draw_sky_lut(uniform);
        });
    }
}

/// `SkyFirmament` decorator baking & uploading the `32×32×6` `SkyCubeCadence` strictly on primary passes (`2` private fields).
pub struct BakedSkyFirmament<S> {
    origin: S,
    lut: Mutex<Box<dyn SkyCubeCadence>>,
}

impl<S> BakedSkyFirmament<S> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: S, lut: Mutex<Box<dyn SkyCubeCadence>>) -> Self {
        Self { origin, lut }
    }

    /// Secondary constructor decorating `origin` with a cold paced `32×32×6` sky cubemap.
    pub fn paced(origin: S) -> Self {
        Self::new(origin, Mutex::new(Box::new(PacedCubemap::cold())))
    }
}

impl<S: SkyFirmament> SkyFirmament for BakedSkyFirmament<S> {
    fn draw_firmament(
        &self,
        pass: &mut dyn FramePass,
        cam_pos: Vec3,
        view: &VaultView,
        glow_state: &VaultGlow,
        ephemeris: &VaultEphemeris,
    ) {
        let (_, sun_dir, _) = view.components();
        let (_, _, elapsed_secs) = glow_state.components();

        ephemeris.transfer_sky_state(cam_pos, |_, _, shell, _| {
            let sig = SkySignature::new(shell, sun_dir).key_words();
            let probe = ShellLutProbe::new(shell, sun_dir);
            let mut guard = self.lut.lock().expect("SkyCubeCadence lock poisoned");
            if guard.refresh_paced(elapsed_secs, sig, &probe) {
                pass.upload_sky_lut(guard.texel_bytes());
            }
        });
        self.origin.draw_firmament(pass, cam_pos, view, glow_state, ephemeris);
    }

    fn draw_cached_firmament(
        &self,
        pass: &mut dyn FramePass,
        cam_pos: Vec3,
        view: &VaultView,
        glow_state: &VaultGlow,
        ephemeris: &VaultEphemeris,
    ) {
        self.origin.draw_firmament(pass, cam_pos, view, glow_state, ephemeris);
    }
}
