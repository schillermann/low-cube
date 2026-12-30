use glam::Vec3;
use world::{AimedFace, BlockMedium, HullIntegrity, MeshTarget, PlanetaryWorld};
use crate::attire::{HeldRelic, TorchGrade};
use crate::avatar::Avatar;
use crate::holo_slate::SightCapture;
use crate::menu::{PixelStamp, ScreenBounds};
use super::stance::GripManifest;

/// Polymorphic live assembly/arc-welding stream driven by the standalone Expanse `WeldTorch` (`0` Option fields).
#[derive(Clone, Copy, Debug)]
pub enum WeldStream {
    Dormant,
    Armed,
    Welding {
        face: AimedFace,
        elapsed: f32,
        duration: f32,
    },
}

impl WeldStream {
    pub const fn dormant() -> Self { Self::Dormant }
    pub const fn active(self) -> bool { !matches!(self, Self::Dormant) }
}

const FEEDSTOCK_NOTICE_SECS: f32 = 3.5;
const HEAT_RISE_PER_SEC: f32 = 0.28;
const BASE_COOL_PER_SEC: f32 = 0.36;
const OVERHEAT_RECOVERY: f32 = 0.38;

/// Local zero-traffic thermal load tracking continuous EVA tool heat and cooldown lockout (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolThermal {
    heat: f32,
    locked: bool,
}

impl ToolThermal {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(heat: f32, locked: bool) -> Self {
        Self { heat, locked }
    }

    pub const fn cold() -> Self {
        Self::new(0.0, false)
    }

    pub const fn overheated(self) -> bool {
        self.locked
    }

    #[cfg(test)]
    pub const fn fraction(self) -> f32 {
        self.heat
    }

    /// Accumulates thermal load during active welding/fastening, latching thermal lockout at `1.0`.
    pub fn warmed(self, dt: f32, grade: TorchGrade) -> Self {
        let rise = (HEAT_RISE_PER_SEC / grade.cooling_factor()) * dt.max(0.0);
        let next = (self.heat + rise).min(1.0);
        Self::new(next, self.locked || next >= 1.0)
    }

    /// Dissipates heat when idle, releasing thermal lockout once cooled below recovery threshold.
    pub fn cooled(self, dt: f32, grade: TorchGrade) -> Self {
        let drop = BASE_COOL_PER_SEC * grade.cooling_factor() * dt.max(0.0);
        let next = (self.heat - drop).max(0.0);
        let locked = self.locked && next > OVERHEAT_RECOVERY;
        Self::new(next, locked)
    }
}

/// Polymorphic visor alert displayed when assembly lacks feedstock or hits thermal lockout (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FeedstockNotice {
    Silent,
    Missing { medium: BlockMedium, remaining: f32 },
    Overheated { grade: TorchGrade, remaining: f32 },
}

impl FeedstockNotice {
    pub const fn silent() -> Self {
        Self::Silent
    }

    pub const fn missing(medium: BlockMedium) -> Self {
        Self::Missing { medium, remaining: FEEDSTOCK_NOTICE_SECS }
    }

    pub const fn overheated(grade: TorchGrade) -> Self {
        Self::Overheated { grade, remaining: 1.6 }
    }

    #[cfg(test)]
    pub const fn active(self) -> bool {
        !matches!(self, Self::Silent)
    }

    pub fn advance(self, dt: f32) -> Self {
        match self {
            Self::Silent => Self::Silent,
            Self::Missing { medium, remaining } => {
                let next = remaining - dt.max(0.0);
                if next <= 0.0 { Self::Silent } else { Self::Missing { medium, remaining: next } }
            }
            Self::Overheated { grade, remaining } => {
                let next = remaining - dt.max(0.0);
                if next <= 0.0 { Self::Silent } else { Self::Overheated { grade, remaining: next } }
            }
        }
    }

    pub fn emit_or(self, fallback: FrameVisorCue, belt_key: &str, target: &mut dyn MeshTarget) {
        let (headline, sub, accent) = match self {
            Self::Silent => {
                fallback.emit_hud(belt_key, target);
                return;
            }
            Self::Missing { medium, .. } => {
                let title = HeldRelic::from_medium(medium).title();
                (
                    format!("ASSEMBLY HALTED  //  NEED FEEDSTOCK: {title}"),
                    "SMELT OR STOW COMPONENT IN SATCHEL BEFORE WELDING",
                    Vec3::new(0.98, 0.42, 0.16),
                )
            }
            Self::Overheated { grade, .. } => (
                format!("THERMAL LOCKOUT  //  {} OVERHEATED", grade.label()),
                "ALLOW COOLING SHROUD TO VENT BEFORE RESUMING",
                grade.accent_tint(),
            ),
        };
        let pill = ScreenBounds::new(-0.74, -0.58, 0.74, -0.42);
        pill.emit_framed(Vec3::new(0.14, 0.05, 0.03), accent, 0.006, target);
        PixelStamp::new(0.0044, 0.0076, Vec3::new(1.00, 0.56, 0.22)).emit_centered(&headline, 0.0, -0.472, target);
        PixelStamp::new(0.0038, 0.0068, Vec3::new(0.96, 0.88, 0.54)).emit_centered(sub, 0.0, -0.530, target);
    }
}

/// Polymorphic EVA helmet-visor telemetry cue for aimed unwelded `Frame` skeletons and live welding (`0` Option fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FrameVisorCue {
    Silent,
    AimedFrame { medium: BlockMedium, torch_held: bool, torch_owned: bool },
    Welding { medium: BlockMedium, progress: f32 },
}

impl FrameVisorCue {
    pub const fn silent() -> Self { Self::Silent }

    pub fn observe(origin: &dyn Avatar, world: &dyn PlanetaryWorld) -> Self {
        if origin.satchel_open() || origin.helm_occupied() {
            return Self::Silent;
        }
        let (eye, forward, _, _, _) = SightCapture::from_avatar(origin).aim_ray();
        let Some(face) = world.aimed_surface_face(eye, forward) else {
            return Self::Silent;
        };
        if !world.aimed_surface_integrity(eye, forward).is_some_and(HullIntegrity::frame) {
            return Self::Silent;
        }
        let manifest = origin.snapshot_manifest();
        let torch = HeldRelic::WeldTorch.code();
        Self::AimedFrame {
            medium: face.medium(),
            torch_held: GripManifest::new(manifest).holds_any(torch),
            torch_owned: manifest.count_of(torch) > 0,
        }
    }

    pub fn emit_hud(self, belt_key: &str, target: &mut dyn MeshTarget) {
        let amber = Vec3::new(0.98, 0.62, 0.14);
        match self {
            Self::Silent => {}
            Self::Welding { medium, progress } => {
                let pct = (progress.clamp(0.0, 1.0) * 100.0).round() as u32;
                let title = HeldRelic::from_medium(medium).title();
                let headline = format!("WELDING {title}  //  {pct}%");
                let pill = ScreenBounds::new(-0.56, -0.58, 0.56, -0.44);
                pill.emit_framed(Vec3::new(0.08, 0.05, 0.02), amber, 0.005, target);
                PixelStamp::new(0.0042, 0.0072, Vec3::new(1.00, 0.84, 0.44)).emit_centered(&headline, 0.0, -0.486, target);
                let fill_x1 = -0.48 + 0.96 * progress.clamp(0.0, 1.0);
                ScreenBounds::new(-0.48, -0.546, 0.48, -0.526).emit_fill(Vec3::new(0.18, 0.12, 0.06), target);
                if fill_x1 > -0.478 {
                    ScreenBounds::new(-0.48, -0.546, fill_x1, -0.526).emit_fill(amber, target);
                }
            }
            Self::AimedFrame { medium, torch_held, torch_owned } => {
                let title = HeldRelic::from_medium(medium).title();
                let headline = format!("{title} [UNWELDED FRAME]");
                let sub = if torch_held {
                    "HOLD RMB TO WELD  //  FREE HAND TO DISMANTLE".to_string()
                } else if torch_owned {
                    format!("PRESS [{belt_key}] FOR WELD TORCH")
                } else {
                    "WELD TORCH REQUIRED TO COMPLETE".to_string()
                };
                let pill = ScreenBounds::new(-0.62, -0.58, 0.62, -0.44);
                pill.emit_framed(Vec3::new(0.06, 0.04, 0.02), amber, 0.005, target);
                PixelStamp::new(0.0042, 0.0072, Vec3::new(1.00, 0.72, 0.28)).emit_centered(&headline, 0.0, -0.486, target);
                PixelStamp::new(0.0036, 0.0064, Vec3::new(0.92, 0.94, 0.96)).emit_centered(&sub, 0.0, -0.538, target);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use world::{BlockMedium, SatchelManifest};
    use crate::attire::{HeldRelic, TorchGrade};
    use super::ToolThermal;

    #[test]
    fn thermal_load_latches_overheat_and_cools_faster_with_upgrades() {
        let mut mk1 = ToolThermal::cold();
        let mut mk3 = ToolThermal::cold();
        for _ in 0..40 {
            mk1 = mk1.warmed(0.1, TorchGrade::BelterMk1);
            mk3 = mk3.warmed(0.1, TorchGrade::McrnMk3);
        }
        assert!(mk1.overheated(), "Sustained Mk.I welding must trigger thermal lockout");
        assert!(!mk3.overheated(), "Mk.III MCRN manifold must stay below lockout over same duration");

        let mk1_cool = mk1.cooled(1.0, TorchGrade::BelterMk1);
        let mk3_cool = mk1.cooled(1.0, TorchGrade::McrnMk3);
        assert!(mk3_cool.fraction() < mk1_cool.fraction(), "Upgraded cooling shroud must dissipate heat faster");
        assert!(!mk1.cooled(2.0, TorchGrade::BelterMk1).overheated(), "Cooling below recovery threshold must release lockout");
    }

    #[test]
    fn planks_require_frame_assembly_and_torch_upgrades_craft_and_roundtrip_sparse() {
        assert!(!BlockMedium::PlanedPlanks.hand_placed(), "Refined planks must place Frame first");
        assert!(BlockMedium::PlanedPlanks.weld_assembled());
        assert!(BlockMedium::PlanedPlanks.timber_framed());
        assert!(BlockMedium::RawTimber.hand_placed(), "Raw timber remains hand-placed");

        let mut manifest = SatchelManifest::empty();
        assert_eq!(TorchGrade::from_manifest(&manifest), TorchGrade::BelterMk1);
        manifest.credit_code(HeldRelic::AlloyHull.code(), 2);
        manifest.credit_code(HeldRelic::CopperOre.code(), 2);
        assert!(manifest.apply_recipe(58), "Recipe 58 must craft UNN ArcCapacitor Mk.II");
        assert_eq!(TorchGrade::from_manifest(&manifest), TorchGrade::UnnMk2);

        manifest.credit_code(HeldRelic::TitaniumHull.code(), 2);
        manifest.credit_code(HeldRelic::GoldOre.code(), 2);
        assert!(manifest.apply_recipe(59), "Recipe 59 must craft MCRN PlasmaManifold Mk.III");
        assert_eq!(TorchGrade::from_manifest(&manifest), TorchGrade::McrnMk3);
        assert!(TorchGrade::McrnMk3.speed_factor() > TorchGrade::UnnMk2.speed_factor());
        assert!(TorchGrade::UnnMk2.speed_factor() > TorchGrade::BelterMk1.speed_factor());

        let mut wire = Vec::new();
        manifest.inscribe_sparse(&mut wire);
        let (decoded, _) = SatchelManifest::decode_sparse(&wire).expect("Sparse manifest must decode");
        assert_eq!(TorchGrade::from_manifest(&decoded), TorchGrade::McrnMk3);
        assert_eq!(decoded.count_of(HeldRelic::ArcCapacitor.code()), 1);
        assert_eq!(decoded.count_of(HeldRelic::PlasmaManifold.code()), 1);
    }
}
