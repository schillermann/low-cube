use glam::Vec3;
use world::{BlockMedium, MeshTarget, PlanetaryWorld};
use crate::attire::{FacetedSolid, LimbFrame, StrideRhythm, TaperedPrism};
use crate::grip::DigGrip;

const SUBTERRANEAN_ROOF_OFFSET: f32 = 0.5;

/// Polymorphic excavation debris state avoiding `active: bool` flags and dummy coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DebrisSplash {
    Calm,
    Spraying {
        site: Vec3,
        medium: BlockMedium,
    },
}

impl DebrisSplash {
    pub fn sub_eye(eye: Vec3, up: Vec3, world: &dyn PlanetaryWorld) -> bool {
        (world.constrain_to_surface(eye, 1.0) - up - eye).dot(up) > SUBTERRANEAN_ROOF_OFFSET
    }

    pub fn locate_site(eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> Vec3 {
        let (dir, up) = (view_dir.normalize_or_zero(), world.surface_up_at(eye));
        if Self::sub_eye(eye, up, world) {
            return world.confine_beneath_crust(eye + dir * 1.1);
        }
        for step in 1..=85 {
            let sample = eye + dir * ((step as f32) * 0.04);
            let ground = world.constrain_to_surface(sample, 0.0);
            if (ground - sample).dot(up) >= -0.02 {
                return ground - up * (ground - sample).dot(up).max(0.0);
            }
        }
        world.constrain_to_surface(eye + dir, 0.0)
    }

    pub fn resolve_site(self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> Vec3 {
        match self {
            Self::Spraying { site, .. } => site,
            Self::Calm => Self::locate_site(eye, view_dir, world),
        }
    }

    pub fn clear_aim(self, eye: Vec3, fallback_dir: Vec3) -> Vec3 {
        match self {
            Self::Spraying { site, .. } => {
                let aimed = (site - eye).normalize_or_zero();
                if aimed.length_squared() > 0.25 { aimed } else { fallback_dir }
            }
            Self::Calm => fallback_dir,
        }
    }

    pub fn emit(self, view_dir: Vec3, surface_up: Vec3, rhythm: StrideRhythm, target: &mut dyn MeshTarget) {
        let Self::Spraying { site, medium } = self else {
            return;
        };
        let t = rhythm.strike_progress();
        if t <= 0.01 {
            return;
        }
        let right = view_dir.cross(surface_up).normalize_or_zero();
        let frame = LimbFrame::new(site, right, surface_up, surface_up.cross(right).normalize_or_zero());
        let (col_a, col_b) = medium.debris_tones();
        let spray = [
            (-0.85, 0.42, 0.30, 0.24, 0.019, 0.00),
            (0.78, 0.55, 0.34, 0.28, 0.022, 0.04),
            (-0.35, -0.88, 0.26, 0.20, 0.017, 0.08),
            (0.46, -0.82, 0.32, 0.25, 0.020, 0.02),
            (-0.92, -0.22, 0.28, 0.22, 0.016, 0.06),
            (0.90, -0.18, 0.35, 0.26, 0.018, 0.10),
        ];
        for (i, &(dx, dz, reach, apex, rad, delay)) in spray.iter().enumerate() {
            let tk = ((t - delay) / (1.0 - delay)).clamp(0.0, 1.0);
            if tk > 0.0 && tk < 1.0 {
                let (dist, lift) = (0.02 + reach * tk, 4.0 * apex * tk * (1.0 - tk));
                let col = if i % 2 == 0 { col_a } else { col_b };
                let p = Vec3::new(dx * dist, lift, dz * dist);
                TaperedPrism::new(4, p, p + Vec3::Y * (rad * 1.5), rad, rad, rad * 0.75, rad * 0.75, col).emit(&frame, true, target);
            }
        }
    }
}

/// Encapsulated Multi-Tool excavation tick progress, acoustic cadence, hand grip, and debris state (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DigOperation {
    dig_ticks: u32,
    cadence: u32,
    grip: DigGrip,
    splash: DebrisSplash,
}

impl DigOperation {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(dig_ticks: u32, cadence: u32, grip: DigGrip, splash: DebrisSplash) -> Self {
        Self { dig_ticks, cadence, grip, splash }
    }

    pub const fn idle() -> Self {
        Self::new(0, 0, DigGrip::idle(), DebrisSplash::Calm)
    }

    pub const fn halted(self) -> Self {
        Self::new(0, self.cadence, DigGrip::idle(), DebrisSplash::Calm)
    }

    pub const fn with_grip(self, grip: DigGrip) -> Self {
        Self::new(0, self.cadence, grip, DebrisSplash::Calm)
    }

    pub const fn promoted(self, grip: DigGrip) -> Self {
        Self::new(self.dig_ticks, self.cadence, grip, self.splash)
    }

    pub const fn warming_tick(self, ticks: u32, stage_crossed: bool, grip: DigGrip, site: Vec3, medium: BlockMedium) -> Self {
        let next_cadence = if stage_crossed { self.cadence.wrapping_add(1) } else { self.cadence };
        Self::new(ticks, next_cadence, grip, DebrisSplash::Spraying { site, medium })
    }

    pub const fn cleaved_tick(self, grip: DigGrip, site: Vec3, medium: BlockMedium) -> Self {
        Self::new(0, self.cadence.wrapping_add(1), grip, DebrisSplash::Spraying { site, medium })
    }

    pub const fn elapsed_ticks(self) -> u32 {
        self.dig_ticks
    }

    pub const fn cadence(self) -> u32 {
        self.cadence
    }

    pub const fn untouched(self) -> bool {
        self.dig_ticks == 0
    }

    pub const fn grip(self) -> DigGrip {
        self.grip
    }

    pub const fn ready_to_perch(self) -> bool {
        self.grip.pending_perch_any() && self.dig_ticks == 0
    }

    pub const fn ready_to_place(self) -> bool {
        self.grip.pending_place_any() && self.dig_ticks == 0
    }

    pub fn clear_cracks(self, eye: Vec3, view_dir: Vec3, world: &mut dyn PlanetaryWorld) -> bool {
        if self.dig_ticks == 0 {
            return false;
        }
        if world.loosen_surface(eye, view_dir, 0).is_some() {
            return true;
        }
        world.loosen_surface(eye, self.splash.clear_aim(eye, view_dir), 0).is_some()
    }

    pub fn resolve_site(self, eye: Vec3, view_dir: Vec3, world: &dyn PlanetaryWorld) -> Vec3 {
        self.splash.resolve_site(eye, view_dir, world)
    }

    pub fn emit_debris(self, view_dir: Vec3, surface_up: Vec3, rhythm: StrideRhythm, target: &mut dyn MeshTarget) {
        self.splash.emit(view_dir, surface_up, rhythm, target);
    }
}
