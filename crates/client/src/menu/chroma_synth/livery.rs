use engine::{BlendPassMode, CameraAnchor, CameraRelativePass, FramePass, QuadBatch};
use glam::Vec3;
use world::{
    CraneDockOrder, CraneDockQueryOrder, CraneDockQueryReply, CraneDockResult, MeshTarget,
    PlanetaryWorld, Quad, SatchelManifest, SurfaceCoat,
};
use crate::attire::HeldRelic;
use crate::avatar::Avatar;
use crate::surface::DisplayFrame;

const LIVERY_SWEEP_SECS: f32 = 1.4;

/// Expanse whole-hull shipyard livery presets applied by a `ChromaSynth` coupled to a nearby `CantileverRig`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HullLivery {
    BareAlloy,
    UnnCeramic,
    McrnStealth,
    BelterHazard,
}

impl HullLivery {
    pub const ALL: [Self; 4] = [
        Self::BareAlloy,
        Self::UnnCeramic,
        Self::McrnStealth,
        Self::BelterHazard,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::BareAlloy => "BARE ALLOY",
            Self::UnnCeramic => "UNN CERAMIC",
            Self::McrnStealth => "MCRN STEALTH",
            Self::BelterHazard => "BELTER HAZARD",
        }
    }

    pub const fn coat(self) -> SurfaceCoat {
        match self {
            Self::BareAlloy => SurfaceCoat::Bare,
            Self::UnnCeramic => SurfaceCoat::CeramicWhite,
            Self::McrnStealth => SurfaceCoat::Charcoal,
            Self::BelterHazard => SurfaceCoat::HazardYellow,
        }
    }

    pub const fn pigment_cartridge(self) -> Option<HeldRelic> {
        match self {
            Self::BareAlloy => None,
            Self::UnnCeramic => Some(HeldRelic::WhitePigment),
            Self::McrnStealth => Some(HeldRelic::BlackPigment),
            Self::BelterHazard => Some(HeldRelic::YellowPigment),
        }
    }

    /// Exact milliliter consumption from the 5 base pigment cartridges (`1 ml` per paintable hull part; `0 ml` for bare polish).
    pub const fn ml_required(self, paintable_parts: u32) -> u32 {
        match self.pigment_cartridge() {
            Some(_) => paintable_parts,
            None => 0,
        }
    }

    pub fn affordable_in(self, paintable_parts: u32, manifest: &SatchelManifest) -> bool {
        match self.pigment_cartridge() {
            Some(cartridge) => manifest.count_of(cartridge.code()) >= self.ml_required(paintable_parts),
            None => true,
        }
    }

    pub fn consume_pigment(self, paintable_parts: u32, mut manifest: SatchelManifest) -> Option<SatchelManifest> {
        if !self.affordable_in(paintable_parts, &manifest) {
            return None;
        }
        if let Some(cartridge) = self.pigment_cartridge() {
            manifest.deduct_code_if_present(cartridge.code(), self.ml_required(paintable_parts));
        }
        Some(manifest)
    }

    pub fn swatch_rgb(self) -> Vec3 {
        match self {
            Self::BareAlloy => Vec3::new(0.68, 0.72, 0.78),
            other => other.coat().swatch_rgb(),
        }
    }
}

/// Polymorphic link between a placed `ChromaSynth` and a docked rocket on a nearby `CantileverRig` (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DockedLiveryBay {
    Absent,
    Linked {
        mast_world: Vec3,
        paintable_parts: u32,
        selected: HullLivery,
    },
}

impl DockedLiveryBay {
    pub fn probe(machine_pos: Vec3, world: &dyn PlanetaryWorld) -> Self {
        match world.query_crane_mooring(CraneDockQueryOrder::NearbyOccupied(machine_pos)) {
            CraneDockQueryReply::OccupiedRig { mast_world, paintable_parts, .. } if paintable_parts > 0 => {
                Self::Linked { mast_world, paintable_parts, selected: HullLivery::UnnCeramic }
            }
            _ => Self::Absent,
        }
    }

    pub const fn linked(self) -> bool { matches!(self, Self::Linked { .. }) }

    pub const fn select_livery(self, next: HullLivery) -> Self {
        match self {
            Self::Absent => Self::Absent,
            Self::Linked { mast_world, paintable_parts, .. } => {
                Self::Linked { mast_world, paintable_parts, selected: next }
            }
        }
    }

    pub fn cycle_livery(self, delta: isize) -> Self {
        let Self::Linked { mast_world, paintable_parts, selected } = self else {
            return Self::Absent;
        };
        let cur = HullLivery::ALL.iter().position(|&l| l == selected).unwrap_or(0) as isize;
        let next = HullLivery::ALL[(cur + delta).rem_euclid(HullLivery::ALL.len() as isize) as usize];
        Self::Linked { mast_world, paintable_parts, selected: next }
    }
}

/// Polymorphic pending whole-hull spray order + vertical primer sweep glow (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum LiverySweep {
    Idle,
    Queued {
        mast_world: Vec3,
        coat: SurfaceCoat,
        tint: Vec3,
    },
    Spraying {
        mast_world: Vec3,
        tint: Vec3,
        elapsed: f32,
    },
}

impl LiverySweep {
    pub const fn idle() -> Self { Self::Idle }

    pub fn stepped(self, dt: f32) -> Self {
        match self {
            Self::Spraying { mast_world, tint, elapsed } => {
                let next = elapsed + dt.max(0.0);
                if next >= LIVERY_SWEEP_SECS {
                    Self::Idle
                } else {
                    Self::Spraying { mast_world, tint, elapsed: next }
                }
            }
            other => other,
        }
    }

    pub fn sync_world(self, world: &mut dyn PlanetaryWorld) -> Self {
        let Self::Queued { mast_world, coat, tint } = self else { return self };
        match world.enact_crane_mooring(CraneDockOrder::CoatDockedHull(mast_world, coat)) {
            CraneDockResult::HullCoated { mast_world: mw, .. } => {
                Self::Spraying { mast_world: mw, tint, elapsed: 0.0 }
            }
            _ => Self::Idle,
        }
    }

    /// Emits a vertical primer spray ring sweeping bottom-to-top along the docked hull.
    pub fn emit_world_sweep(self, target: &mut dyn MeshTarget) {
        let Self::Spraying { mast_world, tint, elapsed } = self else { return };
        let progress = (elapsed / LIVERY_SWEEP_SECS).clamp(0.0, 1.0);
        let y = mast_world.y + 0.6 + progress * 7.5;
        let r = 2.4;
        let band = 0.09;
        let corners = [
            Vec3::new(mast_world.x - r, y, mast_world.z - r),
            Vec3::new(mast_world.x + r, y, mast_world.z - r),
            Vec3::new(mast_world.x + r, y, mast_world.z + r),
            Vec3::new(mast_world.x - r, y, mast_world.z + r),
        ];
        for i in 0..4 {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            let n = (b - a).cross(Vec3::Y).normalize_or_zero();
            target.push_quad(Quad::glowing(a, b, b + Vec3::Y * band, a + Vec3::Y * band, n, tint, 1.45));
        }
    }

    pub fn draw_in_scene(self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        if !matches!(self, Self::Spraying { .. }) {
            return;
        }
        let mut batch = QuadBatch::with_quad_capacity(4);
        self.emit_world_sweep(&mut batch);
        if batch.vacant() {
            return;
        }
        let eye = avatar.sight_cone().observe_from(|e| e);
        let vp = avatar.view_projection_matrix(frame.aspect());
        let mut rel = CameraRelativePass::new(pass, CameraAnchor::from_eye_f32(eye));
        rel.bind_camera(vp, Vec3::Y);
        rel.select_blend(BlendPassMode::TranslucentPlume);
        rel.stream_quads(&batch);
        rel.select_blend(BlendPassMode::OpaqueDepth);
    }
}
