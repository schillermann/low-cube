use glam::{Mat4, Vec3};
use crate::lighting::{SpotlightBeam, SunShadowCascade};

/// Polymorphic outcome of resolving the active `1024²` shadow-map caster for the current frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShadowDispatch {
    /// No shadow pass required this frame (nocturnal darkness with helmet lamp extinguished).
    Dormant,
    /// Orthographic directional Sun shadow cascade (`strength` in `(0.0, 1.0]`).
    Solar { light_vp: Mat4, strength: f32 },
    /// Perspective EVA helmet spotlight shadow frustum reusing the `1024²` depth target at night.
    Spotlight { light_vp: Mat4 },
}

impl ShadowDispatch {
    /// Uniform `(light_view_proj, shadow_mode)` pair encoded into `SceneGlobals` (`>0` Sun, `-1` Lamp, `0` Dormant).
    pub const fn uniform_pair(self) -> (Mat4, f32) {
        match self {
            Self::Dormant => (Mat4::IDENTITY, 0.0),
            Self::Solar { light_vp, strength } => (light_vp, strength),
            Self::Spotlight { light_vp } => (light_vp, -1.0),
        }
    }

    pub const fn active(self) -> bool {
        !matches!(self, Self::Dormant)
    }
}

/// Focused contract resolving the active `1024²` shadow caster via composable Yegor decorators.
pub trait ShadowCast {
    fn resolve(&self, viewer: Vec3, sun_dir: Vec3, up_axis: Vec3) -> ShadowDispatch;
}

/// Core orthographic Sun shadow caster fading smoothly at dusk and going `Dormant` below the horizon (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct SunShadowCast {
    cascade: SunShadowCascade,
}

impl SunShadowCast {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(cascade: SunShadowCascade) -> Self {
        Self { cascade }
    }

    pub const fn near_field() -> Self {
        Self::new(SunShadowCascade::near_field())
    }
}

impl ShadowCast for SunShadowCast {
    fn resolve(&self, viewer: Vec3, sun_dir: Vec3, up_axis: Vec3) -> ShadowDispatch {
        let sun_len = sun_dir.length();
        if sun_len <= 0.28 {
            return ShadowDispatch::Dormant;
        }
        let dir = sun_dir / sun_len;
        let up = up_axis.try_normalize().unwrap_or(Vec3::Y);
        let elevation = dir.dot(up);
        if elevation <= 0.02 {
            return ShadowDispatch::Dormant;
        }
        let strength = ((elevation - 0.02) / 0.14).clamp(0.0, 1.0);
        ShadowDispatch::Solar {
            light_vp: self.cascade.light_view_proj(viewer, dir),
            strength,
        }
    }
}

/// Yegor `ShadowCast` decorator claiming the idle `1024²` shadow target at night for the EVA helmet spotlight (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct NocturnalLampCast<C> {
    origin: C,
    beam: SpotlightBeam,
}

impl<C> NocturnalLampCast<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: C, beam: SpotlightBeam) -> Self {
        Self { origin, beam }
    }
}

impl<C: ShadowCast> ShadowCast for NocturnalLampCast<C> {
    fn resolve(&self, viewer: Vec3, sun_dir: Vec3, up_axis: Vec3) -> ShadowDispatch {
        let base = self.origin.resolve(viewer, sun_dir, up_axis);
        if matches!(base, ShadowDispatch::Solar { .. }) || !self.beam.active() {
            return base;
        }
        ShadowDispatch::Spotlight {
            light_vp: self.beam.shadow_view_proj(up_axis),
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use super::*;

    #[test]
    fn test_nocturnal_lamp_cast_delegates_to_sun_during_daytime() {
        let beam = SpotlightBeam::illuminated(Vec3::new(0.1, 1.6, 0.0), Vec3::NEG_Z, 16.0, 2.35);
        let cast = NocturnalLampCast::new(SunShadowCast::near_field(), beam);
        let dispatch = cast.resolve(Vec3::ZERO, Vec3::new(0.2, 0.9, 0.1), Vec3::Y);
        assert!(matches!(dispatch, ShadowDispatch::Solar { strength, .. } if strength > 0.9));
    }

    #[test]
    fn test_nocturnal_lamp_cast_claims_shadow_map_at_night_when_lamp_active() {
        let beam = SpotlightBeam::illuminated(Vec3::new(0.1, 1.6, 0.0), Vec3::NEG_Z, 16.0, 2.35);
        let cast = NocturnalLampCast::new(SunShadowCast::near_field(), beam);
        let dispatch = cast.resolve(Vec3::ZERO, Vec3::new(0.2, -0.4, 0.1), Vec3::Y);
        assert!(matches!(dispatch, ShadowDispatch::Spotlight { .. }));
        assert_eq!(dispatch.uniform_pair().1, -1.0);
    }

    #[test]
    fn test_nocturnal_lamp_cast_skips_shadow_pass_at_night_when_lamp_extinguished() {
        let cast = NocturnalLampCast::new(SunShadowCast::near_field(), SpotlightBeam::extinguished());
        let dispatch = cast.resolve(Vec3::ZERO, Vec3::new(0.2, -0.4, 0.1), Vec3::Y);
        assert_eq!(dispatch, ShadowDispatch::Dormant);
        assert!(!dispatch.active());
    }
}
