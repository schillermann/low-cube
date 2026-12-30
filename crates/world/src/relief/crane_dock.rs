use glam::Vec3;
use crate::frame::SurfaceFrame;
use super::cantilever_rig::{DeskControlCue, RigClampOutcome, TurntableSpin};
use super::craft_entity::{CraftBlueprint, CraftIdentity};
use super::natural_strata::NaturalStrata;
use super::overhang_molds::OverhangMolds;
use super::shaft_excavation::ShaftExcavation;
use super::vehicle_assembly::VehicleAssembly;

/// Read-only crane desk control, vacant-crane range, and occupied shipyard bay query dispatched across `ReliefElevation`.
#[derive(Clone, Copy, Debug)]
pub enum CraneDockQueryOrder {
    AimedControl(Vec3, Vec3),
    NearbyVacant(Vec3),
    NearbyOccupied(Vec3),
    TurntableSpin(Vec3),
}

impl CraneDockQueryOrder {
    pub const fn probe_point(&self) -> Vec3 {
        match *self {
            Self::AimedControl(eye, _) => eye,
            Self::NearbyVacant(origin) | Self::NearbyOccupied(origin) | Self::TurntableSpin(origin) => origin,
        }
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        match self {
            Self::AimedControl(eye, dir) => Self::AimedControl(eye + delta, dir),
            Self::NearbyVacant(origin) => Self::NearbyVacant(origin + delta),
            Self::NearbyOccupied(origin) => Self::NearbyOccupied(origin + delta),
            Self::TurntableSpin(origin) => Self::TurntableSpin(origin + delta),
        }
    }
}

/// Polymorphic answer to a `CraneDockQueryOrder`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CraneDockQueryReply {
    Absent,
    Control(DeskControlCue, Vec3),
    VacantRange(f32),
    OccupiedRig {
        mast_world: Vec3,
        paintable_parts: u32,
        frame_parts: u32,
    },
    TurntableSpin(TurntableSpin),
}

impl CraneDockQueryReply {
    pub fn shifted(self, delta: Vec3) -> Self {
        match self {
            Self::Control(cue, anchor) => Self::Control(cue, anchor + delta),
            Self::OccupiedRig { mast_world, paintable_parts, frame_parts } => Self::OccupiedRig {
                mast_world: mast_world + delta,
                paintable_parts,
                frame_parts,
            },
            Self::TurntableSpin(spin) => Self::TurntableSpin(spin.shifted(delta)),
            other => other,
        }
    }
}

/// Mutable manual crane dock, shipyard auto-weld layer, and whole-hull livery command dispatched across `ReliefElevation`.
pub enum CraneDockOrder<'a> {
    ToggleClamp(Vec3, Vec3),
    UndockAtMast(Vec3),
    DockAssembly(&'a VehicleAssembly),
    DockById(CraftIdentity, Vec3, Option<&'a CraftBlueprint>),
    WeldNextLayer(Vec3),
    CoatDockedHull(Vec3, crate::SurfaceCoat),
}

impl CraneDockOrder<'_> {
    pub fn probe_point(&self) -> Vec3 {
        match self {
            Self::ToggleClamp(eye, _) => *eye,
            Self::UndockAtMast(mast) | Self::WeldNextLayer(mast) | Self::CoatDockedHull(mast, _) => *mast,
            Self::DockAssembly(assembly) => assembly.origin(),
            Self::DockById(_, rig_origin, _) => *rig_origin,
        }
    }

    pub fn dispatch_shifted<R>(self, delta: Vec3, run: impl FnOnce(CraneDockOrder<'_>) -> R) -> R {
        match self {
            Self::ToggleClamp(eye, dir) => run(CraneDockOrder::ToggleClamp(eye + delta, dir)),
            Self::UndockAtMast(mast) => run(CraneDockOrder::UndockAtMast(mast + delta)),
            Self::DockAssembly(assembly) => {
                let mut local = assembly.clone();
                local.translate_to(local.origin() + delta);
                run(CraneDockOrder::DockAssembly(&local))
            }
            Self::DockById(craft, rig_origin, fallback) => {
                run(CraneDockOrder::DockById(craft, rig_origin + delta, fallback))
            }
            Self::WeldNextLayer(mast) => run(CraneDockOrder::WeldNextLayer(mast + delta)),
            Self::CoatDockedHull(mast, coat) => run(CraneDockOrder::CoatDockedHull(mast + delta, coat)),
        }
    }
}

/// Polymorphic outcome of enacting a `CraneDockOrder` on a planetary face.
pub enum CraneDockResult {
    Unchanged,
    Toggled(RigClampOutcome, Option<(i32, i32)>),
    Undocked(VehicleAssembly, (i32, i32)),
    Docked(VehicleAssembly, (i32, i32), Vec3),
    DockedCell((i32, i32)),
    LayerWelded {
        remaining_frames: u32,
        layer_world: Vec3,
        mast: (i32, i32),
    },
    HullCoated {
        painted_parts: u32,
        mast_world: Vec3,
        mast: (i32, i32),
    },
}

impl CraneDockResult {
    pub fn shifted(self, delta: Vec3) -> Self {
        match self {
            Self::Unchanged => Self::Unchanged,
            Self::Toggled(outcome, mast) => Self::Toggled(
                match outcome {
                    RigClampOutcome::Unchanged => RigClampOutcome::Unchanged,
                    RigClampOutcome::Undocked { blueprint, pose, mast_world } => RigClampOutcome::Undocked {
                        blueprint,
                        pose: pose.with_origin(pose.origin() + delta),
                        mast_world: mast_world + delta,
                    },
                    RigClampOutcome::Docked { craft, blueprint, mast_world } => RigClampOutcome::Docked {
                        craft,
                        blueprint,
                        mast_world: mast_world + delta,
                    },
                },
                mast,
            ),
            Self::Undocked(mut assembly, mast) => {
                assembly.translate_to(assembly.origin() + delta);
                Self::Undocked(assembly, mast)
            }
            Self::Docked(mut assembly, mast, mast_world) => {
                assembly.translate_to(assembly.origin() + delta);
                if let Some(m) = assembly.clamped_mast() {
                    assembly = assembly.with_crane_clamp(m + delta);
                }
                Self::Docked(assembly, mast, mast_world + delta)
            }
            Self::DockedCell(mast) => Self::DockedCell(mast),
            Self::LayerWelded { remaining_frames, layer_world, mast } => Self::LayerWelded {
                remaining_frames,
                layer_world: layer_world + delta,
                mast,
            },
            Self::HullCoated { painted_parts, mast_world, mast } => Self::HullCoated {
                painted_parts,
                mast_world: mast_world + delta,
                mast,
            },
        }
    }
}

/// Read-only collaborator dispatching crane dock and diegetic display queries over face relief state (`3` fields).
pub(super) struct ReliefDockView<'a> {
    strata: &'a NaturalStrata,
    shafts: &'a ShaftExcavation,
    molds: &'a OverhangMolds,
}

impl<'a> ReliefDockView<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        strata: &'a NaturalStrata,
        shafts: &'a ShaftExcavation,
        molds: &'a OverhangMolds,
    ) -> Self {
        Self { strata, shafts, molds }
    }

    pub(super) fn query_crane_dock(&self, frame: &SurfaceFrame, order: CraneDockQueryOrder) -> CraneDockQueryReply {
        match order {
            CraneDockQueryOrder::AimedControl(eye, dir) => self
                .molds
                .aimed_rig_control(self.strata, self.shafts, frame, eye, dir)
                .map_or(CraneDockQueryReply::Absent, |(cue, anchor)| CraneDockQueryReply::Control(cue, anchor)),
            CraneDockQueryOrder::NearbyVacant(origin) => self
                .molds
                .nearby_vacant_crane(frame, origin)
                .map_or(CraneDockQueryReply::Absent, CraneDockQueryReply::VacantRange),
            CraneDockQueryOrder::NearbyOccupied(probe) => self
                .molds
                .nearby_occupied_crane(frame, probe)
                .map_or(CraneDockQueryReply::Absent, |(mast_world, paintable_parts, frame_parts)| {
                    CraneDockQueryReply::OccupiedRig { mast_world, paintable_parts, frame_parts }
                }),
            CraneDockQueryOrder::TurntableSpin(probe) => self
                .molds
                .turntable_spin(frame, probe)
                .map_or(CraneDockQueryReply::Absent, CraneDockQueryReply::TurntableSpin),
        }
    }

    pub(super) fn dispatch_display_query(&self, frame: &SurfaceFrame, query: crate::DisplayQuery<'_>) {
        match query {
            crate::DisplayQuery::CraneTerminals { eye, dir, out } => {
                self.molds.collect_crane_terminals(self.strata, self.shafts, frame, eye, dir, out);
            }
            crate::DisplayQuery::WallDisplays { center, radius, out } => {
                self.molds.collect_wall_displays(frame, center, radius, out);
            }
            crate::DisplayQuery::SignAt { anchor, out } => {
                if out.is_none() {
                    *out = self.molds.display_inscription(anchor);
                }
            }
        }
    }
}

/// Mutable collaborator enacting crane docking, auto-welding, and whole-hull livery orders (`3` fields).
pub(super) struct ReliefDockBay<'a> {
    strata: &'a NaturalStrata,
    shafts: &'a ShaftExcavation,
    molds: &'a mut OverhangMolds,
}

impl<'a> ReliefDockBay<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) fn new(
        strata: &'a NaturalStrata,
        shafts: &'a ShaftExcavation,
        molds: &'a mut OverhangMolds,
    ) -> Self {
        Self { strata, shafts, molds }
    }

    pub(super) fn enact_crane_dock(self, frame: &SurfaceFrame, order: CraneDockOrder<'_>) -> CraneDockResult {
        match order {
            CraneDockOrder::ToggleClamp(eye, dir) => {
                let (out, mast) = self.molds.toggle_rig_clamp(self.strata, self.shafts, frame, eye, dir);
                if out.altered() {
                    CraneDockResult::Toggled(out, mast)
                } else {
                    CraneDockResult::Unchanged
                }
            }
            CraneDockOrder::UndockAtMast(mast_world) => self
                .molds
                .undock_crane_craft(self.strata, self.shafts, frame, mast_world)
                .map_or(CraneDockResult::Unchanged, |(asm, mast)| CraneDockResult::Undocked(asm, mast)),
            CraneDockOrder::DockAssembly(assembly) => self
                .molds
                .dock_craft_to_rig(self.strata, self.shafts, frame, assembly)
                .map_or(CraneDockResult::Unchanged, |(asm, mast, mw)| CraneDockResult::Docked(asm, mast, mw)),
            CraneDockOrder::DockById(craft, rig_origin, fallback) => self
                .molds
                .dock_craft_by_id(self.strata, self.shafts, frame, craft, rig_origin, fallback)
                .map_or(CraneDockResult::Unchanged, CraneDockResult::DockedCell),
            CraneDockOrder::WeldNextLayer(mast_world) => self
                .molds
                .weld_next_crane_layer(frame, mast_world)
                .map_or(CraneDockResult::Unchanged, |(remaining_frames, layer_world, mast)| {
                    CraneDockResult::LayerWelded { remaining_frames, layer_world, mast }
                }),
            CraneDockOrder::CoatDockedHull(mast_world, coat) => self
                .molds
                .coat_docked_crane_hull(frame, mast_world, coat)
                .map_or(CraneDockResult::Unchanged, |(painted_parts, mast_world, mast)| {
                    CraneDockResult::HullCoated { painted_parts, mast_world, mast }
                }),
        }
    }
}
