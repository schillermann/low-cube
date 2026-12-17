use glam::{DVec3, Vec3};
use world::{BodyId, BodySnapshot, CloudStratum, StratumBand};
use super::magnetosphere::Magnetosphere;
use super::{AtmosphericEnvelope, AtmosphericShell, ShellOptics};

const TROPOSPHERE_CEILING_MARGIN: f32 = 4.0;

/// Focused contract resolving living `AtmosphericShell` envelopes (`Vacuum` Null Object for airless worlds).
pub trait AirCatalog: Copy {
    fn shell_for(&self, id: BodyId, rel_cam: Vec3, body_half: f32) -> AtmosphericShell;
}

/// Authoritative solar-system planetary atmosphere and magnetosphere catalog (`Earth`, `Mars`, `Venus`, `Titan`).
#[derive(Clone, Copy, Debug)]
pub struct SolarAirCatalog;

impl SolarAirCatalog {
    /// Primary constructor doing nothing except creating the catalog instance.
    pub const fn new() -> Self {
        Self
    }
}

impl AirCatalog for SolarAirCatalog {
    fn shell_for(&self, id: BodyId, rel_cam: Vec3, body_half: f32) -> AtmosphericShell {
        if id == BodyId::EARTH {
            AtmosphericShell::cubic(
                rel_cam,
                body_half,
                ShellOptics::new(Vec3::new(0.18, 0.56, 1.00), (body_half * 0.30).max(10.0)),
                Magnetosphere::terrestrial_arctic(),
            )
        } else if id == BodyId::MARS {
            AtmosphericShell::cubic(
                rel_cam,
                body_half,
                ShellOptics::new(Vec3::new(0.86, 0.48, 0.28), (body_half * 0.22).max(6.0)),
                Magnetosphere::crustal_wisps(),
            )
        } else if id == BodyId::VENUS {
            AtmosphericShell::cubic(
                rel_cam,
                body_half,
                ShellOptics::new(Vec3::new(0.95, 0.78, 0.42), (body_half * 0.38).max(12.0)),
                Magnetosphere::void(),
            )
        } else if id == BodyId::TITAN {
            AtmosphericShell::cubic(
                rel_cam,
                body_half,
                ShellOptics::new(Vec3::new(0.90, 0.58, 0.20), (body_half * 0.36).max(8.0)),
                Magnetosphere::saturnian_methane(),
            )
        } else {
            AtmosphericShell::vacuum()
        }
    }
}

/// `AirCatalog` decorator ensuring Earth's optical Rayleigh shell encloses its `CloudStratum` troposphere (`1` field).
#[derive(Clone, Copy, Debug)]
pub struct TroposphereEnvelope<C> {
    origin: C,
}

impl<C> TroposphereEnvelope<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: C) -> Self {
        Self { origin }
    }
}

impl<C: AirCatalog> AirCatalog for TroposphereEnvelope<C> {
    fn shell_for(&self, id: BodyId, rel_cam: Vec3, body_half: f32) -> AtmosphericShell {
        let base = self.origin.shell_for(id, rel_cam, body_half);
        if id == BodyId::EARTH {
            let (cirrus_base, cirrus_thick) = CloudStratum::new(2, body_half).elevation_band();
            base.with_min_thickness(cirrus_base + cirrus_thick + TROPOSPHERE_CEILING_MARGIN)
        } else {
            base
        }
    }
}

/// Focused contract resolving the nearest planetary `AtmosphericShell` for a viewer locus.
pub trait ShellHorizon {
    fn nearest_shell(&self, snaps: &[BodySnapshot], viewer: DVec3) -> AtmosphericShell;
}

/// Nearest-body atmospheric shell query over any `AirCatalog` decorator chain (`1` private field).
#[derive(Clone, Copy, Debug)]
pub struct NearestEnvelope<C> {
    catalog: C,
}

impl<C> NearestEnvelope<C> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(catalog: C) -> Self {
        Self { catalog }
    }
}

impl<C: AirCatalog> ShellHorizon for NearestEnvelope<C> {
    fn nearest_shell(&self, snaps: &[BodySnapshot], viewer: DVec3) -> AtmosphericShell {
        let mut closest_gap = f64::INFINITY;
        let mut closest_airless = false;
        for s in snaps.iter().skip(1) {
            let half = s.half_size();
            let gap = (viewer - s.center()).abs().max_element() - half;
            if gap < closest_gap {
                closest_gap = gap;
                let probe = self.catalog.shell_for(s.id(), Vec3::ZERO, half as f32);
                closest_airless = probe.airless() && gap <= half * 4.0;
            }
        }
        if closest_airless {
            return AtmosphericShell::vacuum();
        }
        let mut best_gap = f64::INFINITY;
        let mut best_shell = AtmosphericShell::vacuum();
        for s in snaps {
            let h = s.half_size() as f32;
            let rel_cam = viewer - s.center();
            let candidate = self.catalog.shell_for(s.id(), rel_cam.as_vec3(), h);
            let gap = rel_cam.abs().max_element() - s.half_size();
            if candidate.within_reach(gap) && gap < best_gap {
                best_gap = gap;
                best_shell = candidate;
            }
        }
        best_shell
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use world::BodyId;
    use super::{AirCatalog, SolarAirCatalog, TroposphereEnvelope};
    use super::super::AtmosphericEnvelope;

    #[test]
    fn test_troposphere_envelope_encloses_small_world_rocket_nose_and_cirrus_clouds() {
        let catalog = TroposphereEnvelope::new(SolarAirCatalog::new());
        let nose_cam = Vec3::new(0.0, 83.4, 0.0);
        let shell = catalog.shell_for(BodyId::EARTH, nose_cam, 64.0);
        let (_, sky, night) = shell.sky_illumination(Vec3::Y);
        assert!(
            sky.z > sky.x && sky.z > 0.25 && night == 0.0,
            "Size-1 rocket nose camera at y=83.4m must sit inside blue daytime atmosphere: sky={sky:?}, night={night}"
        );
        let thick_small = shell.transfer_shell_quad(|q| q[1][3]);
        assert!(thick_small >= 65.0, "Size-1 Earth envelope must enclose +60m Cirrus clouds, got {thick_small}");

        let large_shell = catalog.shell_for(BodyId::EARTH, Vec3::new(0.0, 2_060.0, 0.0), 2_048.0);
        let thick_large = large_shell.transfer_shell_quad(|q| q[1][3]);
        assert!((thick_large - 2_048.0 * 0.30).abs() < 1e-2, "Large worlds must preserve proportional 0.30 scale");
    }
}
