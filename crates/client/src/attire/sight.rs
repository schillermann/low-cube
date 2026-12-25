use glam::{Quat, Vec3};
use world::{MeshTarget, MoldArchetype};
use super::crown::HelmStyle;
use super::headgear::LampBeam;
use super::limb::LimbFrame;
use super::palette::{ComplexionSwatch, PigmentSwatch};
use super::pose::{
    ArmPosture, BodyPose, ExternalArm, ExternalTabletArm, FirstPersonToolArm, RightHandStowArm,
    RunningEmptyArm, SatchelFramedArm, TabletHoldingArm, TabletPresentation,
};
use super::relic::MartialStyle;

struct FirstPersonCoreArm<'a> {
    origin: FirstPersonToolArm<'a, RunningEmptyArm<'a, ExternalArm<'a>>>,
}

impl<'a> FirstPersonCoreArm<'a> {
    const fn new(origin: FirstPersonToolArm<'a, RunningEmptyArm<'a, ExternalArm<'a>>>) -> Self {
        Self { origin }
    }

    const fn for_pose(pose: &'a BodyPose, side: f32, holding: bool, martial: MartialStyle) -> Self {
        let leaf = ExternalArm::new(pose, side, false, MartialStyle::Unarmed);
        let running = RunningEmptyArm::new(leaf, pose, side, holding);
        Self::new(FirstPersonToolArm::new(running, pose, side, martial))
    }
}

impl ArmPosture for FirstPersonCoreArm<'_> {
    fn joints(&self) -> (Vec3, Vec3, LimbFrame, f32) {
        self.origin.joints()
    }
}

/// Polymorphic camera sight mode switching between First-Person and external Front, Angled, and Side views.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SightMode {
    FirstPersonSight,
    ForwardAngledSight,
    ProfileSight,
    AngledSight,
    LookingGlassSight,
    LeftAngledSight,
    LeftProfileSight,
    LeftForwardAngledSight,
}

/// Polymorphic shutter state for diegetic field camera exposures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoShutter {
    Idle,
    Triggered(SightMode),
}

/// Polymorphic camera mount state: unmounted (Null Object), hull telemetry lens (instant shutter), or placed field tripod (6s self-timer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraMount {
    Unmounted,
    HullLens(SightMode),
    Placed(SightMode),
}

/// World-space tripod lens anchor for a field camera placed on a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TripodMount {
    Unmounted,
    Mounted {
        hub: Vec3,
        base_fwd: Vec3,
        up: Vec3,
        turn: u8,
    },
}

impl TripodMount {
    pub const fn placed_sight(self) -> Option<SightMode> {
        match self {
            Self::Unmounted => None,
            Self::Mounted { turn, .. } => Some(SightMode::from_placed_camera_turn(turn)),
        }
    }

    pub fn map_mold(self, op: fn(world::BlockMold) -> world::BlockMold) -> Self {
        match self {
            Self::Unmounted => Self::Unmounted,
            Self::Mounted { hub, base_fwd, up, turn } => {
                let mold = world::BlockMold::with_medium(
                    MoldArchetype::from_code(turn),
                    world::CardinalTurn::Forward,
                    world::BlockMedium::FieldCamera,
                );
                Self::Mounted {
                    hub,
                    base_fwd,
                    up,
                    turn: op(mold).camera_turn(),
                }
            }
        }
    }

    pub fn lens_ray(self) -> Option<(Vec3, Vec3, Vec3)> {
        match self {
            Self::Unmounted => None,
            Self::Mounted { hub, base_fwd, up, turn } => {
                let yaw = MoldArchetype::from_code(turn).placed_camera_yaw();
                let lens_dir = (Quat::from_axis_angle(up, yaw) * base_fwd).normalize_or_zero();
                let lens_eye = hub + lens_dir * 0.16 + up * 0.015;
                Some((lens_eye, lens_dir, up))
            }
        }
    }
}

impl SightMode {
    pub const fn from_placed_camera_turn(camera_turn: u8) -> Self {
        match camera_turn % 8 {
            0 | 4 => Self::LookingGlassSight,
            1 => Self::ForwardAngledSight,
            2 => Self::ProfileSight,
            3 => Self::AngledSight,
            5 => Self::LeftAngledSight,
            6 => Self::LeftProfileSight,
            _ => Self::LeftForwardAngledSight,
        }
    }

    pub const fn photo_label(self) -> &'static str {
        match self {
            Self::FirstPersonSight => "landscape",
            Self::LookingGlassSight => "front",
            Self::ForwardAngledSight
            | Self::LeftForwardAngledSight
            | Self::AngledSight
            | Self::LeftAngledSight => "angled",
            Self::ProfileSight | Self::LeftProfileSight => "side",
        }
    }

    /// Resolves shoulder, elbow, wrist-aligned LimbFrame, and forearm length via `ArmPosture` decorators.
    pub fn arm_joints(
        self,
        pose: &BodyPose,
        side: f32,
        holding: bool,
        martial: MartialStyle,
        tablet: TabletPresentation,
    ) -> (Vec3, Vec3, LimbFrame, f32) {
        match self {
            Self::FirstPersonSight => {
                let core = FirstPersonCoreArm::for_pose(pose, side, holding, martial);
                let framed = SatchelFramedArm::new(core, pose, side, side < 0.0 && holding && tablet.active());
                let stowed = RightHandStowArm::new(framed, pose, side, tablet);
                TabletHoldingArm::new(stowed, pose, side, tablet).joints()
            }
            _ => {
                let external = ExternalArm::new(pose, side, holding, martial);
                ExternalTabletArm::new(external, pose, side, tablet).joints()
            }
        }
    }

    pub fn emit_helm(
        self,
        helm: HelmStyle,
        pose: &BodyPose,
        swatches: (ComplexionSwatch, PigmentSwatch),
        lamp: LampBeam,
        target: &mut dyn MeshTarget,
    ) {
        if !matches!(self, Self::FirstPersonSight) {
            helm.emit(pose, swatches, lamp, target);
        }
    }
}
