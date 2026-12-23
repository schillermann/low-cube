use glam::{Mat4, Vec3};
use world::{HullWireframe, JetTone, MeshTarget};
use crate::drive::{BellySnapshot, EngineIgnition, NavigationCourse, OpticTelemetry, OrrerySnapshot};
use crate::menu::widget::ScreenPoint;
use super::brake_cue::BrakeCueOverlay;
use super::burn_magnet::BurnMagnetOverlay;
use super::compass_ring::CompassRingOverlay;
use super::course_alignment::CourseAlignmentOverlay;
use super::lateral_slip::LateralSlipOverlay;
use super::overlays::{OpticOverlay, OverlayLayers, SilentOverlay, TargetLockOverlay};
use super::phosphor::ClosureKinematics;
use super::prograde_drift::ProgradeDriftOverlay;
use super::propulsion_arcs::PropulsionArcsOverlay;
use super::sight_stage::HudSightStage;
use super::target_tag::{BellyAltitudeTagOverlay, TargetRangeTagOverlay};
use super::thrust_telemetry::ThrustTelemetry;
use super::touchdown_ghost::TouchdownGhostOverlay;
use super::wire_ship::{WireframeShipCard, WireframeShipOverlay};

/// Nose-Camera HUD composing compass, drift, steering target, braking assistant, and range tape (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct NoseFlightHud {
    snapshot: OrrerySnapshot,
    view_proj: Mat4,
    reticle: ScreenPoint,
    aspect_throttle_gain: (f32, f32, f32),
}

impl NoseFlightHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_gain(
        snapshot: OrrerySnapshot,
        view_proj: Mat4,
        reticle: ScreenPoint,
        inv_aspect: f32,
        main_throttle: f32,
        text_gain: f32,
    ) -> Self {
        Self { snapshot, view_proj, reticle, aspect_throttle_gain: (inv_aspect, main_throttle, text_gain) }
    }

    #[cfg(test)]
    pub const fn new(
        snapshot: OrrerySnapshot,
        view_proj: Mat4,
        reticle: ScreenPoint,
        inv_aspect: f32,
    ) -> Self {
        Self::with_gain(snapshot, view_proj, reticle, inv_aspect, 0.0, 1.0)
    }
}

impl OpticOverlay for NoseFlightHud {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let (ux, main_throttle, text_gain) = self.aspect_throttle_gain;
        let stage = HudSightStage::with_gain(self.view_proj, self.reticle, ux, text_gain);
        self.snapshot.transfer_flight(|atlas, kinematics, course| {
            kinematics.transfer(|ship_pos, _, velocity| {
                let compass = CompassRingOverlay::new(stage, atlas, ship_pos);
                let drift = ProgradeDriftOverlay::new(stage, kinematics);
                match course {
                    NavigationCourse::Uncharted => {
                        let layers: [&dyn OpticOverlay; 2] = [&compass, &drift];
                        OverlayLayers::new(&layers).emit(target);
                    }
                    NavigationCourse::Charted(arc) => {
                        let phase = kinematics.brake_phase(&arc);
                        let magnet = BurnMagnetOverlay::new(stage, kinematics, arc);
                        let aligned = CourseAlignmentOverlay::new(stage, kinematics, arc);
                        let braked = BrakeCueOverlay::new(stage, phase, main_throttle);
                        arc.sample_range(ship_pos, velocity, |tgt_world, dist_m, rate_mps| {
                            let locked = TargetLockOverlay::new(tgt_world, self.view_proj, ux);
                            let kin = ClosureKinematics::new(dist_m, rate_mps);
                            let range_tag = TargetRangeTagOverlay::new(tgt_world, self.view_proj, kin, ux);
                            let layers: [&dyn OpticOverlay; 7] = [
                                &compass,
                                &drift,
                                &magnet,
                                &aligned,
                                &braked,
                                &locked,
                                &range_tag,
                            ];
                            OverlayLayers::new(&layers).emit(target);
                        });
                    }
                }
            });
        });
    }
}

/// Belly-Camera HUD composing `TouchdownGhostOverlay`, `LateralSlipOverlay`, `TargetLockOverlay`, and `BellyAltitudeTagOverlay`.
#[derive(Clone, Copy, Debug)]
pub struct BellyFlightHud {
    snapshot: BellySnapshot,
    view_proj: Mat4,
    reticle: ScreenPoint,
    aspect_gain: (f32, f32),
}

impl BellyFlightHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn with_gain(
        snapshot: BellySnapshot,
        view_proj: Mat4,
        reticle: ScreenPoint,
        inv_aspect: f32,
        text_gain: f32,
    ) -> Self {
        Self { snapshot, view_proj, reticle, aspect_gain: (inv_aspect, text_gain) }
    }

    #[cfg(test)]
    pub const fn new(
        snapshot: BellySnapshot,
        view_proj: Mat4,
        reticle: ScreenPoint,
        inv_aspect: f32,
    ) -> Self {
        Self::with_gain(snapshot, view_proj, reticle, inv_aspect, 1.0)
    }
}

impl OpticOverlay for BellyFlightHud {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let (ux, text_gain) = self.aspect_gain;
        let vp = self.view_proj;
        let stage = HudSightStage::with_gain(vp, self.reticle, ux, text_gain);
        self.snapshot.transfer(|clearance, trace, course, ship_pos| {
            let ghost = TouchdownGhostOverlay::new(stage, trace);
            let slip = LateralSlipOverlay::new(stage, trace);
            clearance.transfer(|in_well, altitude, range_rate| {
                let kin = ClosureKinematics::new(altitude, range_rate);
                match course {
                    NavigationCourse::Uncharted if in_well => {
                        let tagged = BellyAltitudeTagOverlay::new(stage, trace, kin);
                        let layers: [&dyn OpticOverlay; 3] = [&ghost, &slip, &tagged];
                        OverlayLayers::new(&layers).emit(target);
                    }
                    NavigationCourse::Uncharted => {
                        let layers: [&dyn OpticOverlay; 2] = [&ghost, &slip];
                        OverlayLayers::new(&layers).emit(target);
                    }
                    NavigationCourse::Charted(ref arc) => {
                        arc.sample_range(ship_pos, Vec3::ZERO, |tgt_world, _, _| {
                            let locked = TargetLockOverlay::new(tgt_world, vp, ux);
                            if in_well {
                                let tagged = BellyAltitudeTagOverlay::new(stage, trace, kin);
                                let layers: [&dyn OpticOverlay; 4] = [&ghost, &slip, &locked, &tagged];
                                OverlayLayers::new(&layers).emit(target);
                            } else {
                                let layers: [&dyn OpticOverlay; 3] = [&ghost, &slip, &locked];
                                OverlayLayers::new(&layers).emit(target);
                            }
                        });
                    }
                }
            });
        });
    }
}

/// Polymorphic spacecraft hull-optic HUD dispatching Nose and Belly overlay layers without `Option`.
#[derive(Clone, Copy, Debug)]
pub struct ShipOpticHud {
    telemetry: OpticTelemetry,
    view_proj: Mat4,
    reticle: ScreenPoint,
    aspect_gain: (f32, f32),
}

impl ShipOpticHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(
        telemetry: OpticTelemetry,
        view_proj: Mat4,
        reticle: ScreenPoint,
        inv_aspect: f32,
        text_gain: f32,
    ) -> Self {
        Self { telemetry, view_proj, reticle, aspect_gain: (inv_aspect, text_gain) }
    }

    pub fn for_frame(
        telemetry: OpticTelemetry,
        view_proj: Mat4,
        reticle: ScreenPoint,
        frame: crate::surface::DisplayFrame,
    ) -> Self {
        Self::from_parts(telemetry, view_proj, reticle, frame.inv_aspect(), frame.hud_text_gain(0.0056, 12.0))
    }

    fn main_throttle(&self, wireframe: &HullWireframe) -> f32 {
        let mut max_thr = 0.0_f32;
        wireframe.visit_jets(|tone, _, _, thr| {
            if matches!(tone, JetTone::BellAmber | JetTone::FusionBlue) {
                max_thr = max_thr.max(thr);
            }
        });
        max_thr.clamp(0.0, 1.6)
    }
}

impl OpticOverlay for ShipOpticHud {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let (ux, gain) = self.aspect_gain;
        let vp = self.view_proj;
        match self.telemetry {
            OpticTelemetry::Silent => SilentOverlay.emit(target),
            OpticTelemetry::Nose(nose, wireframe, (g_load, onset_g, overdrive)) => {
                let main_thr = self.main_throttle(&wireframe);
                let (speed_mps, brake_demand) = nose.transfer_flight(|_, kin, course| {
                    let speed = kin.transfer(|_, _, vel| vel.length());
                    let demand = match course {
                        NavigationCourse::Uncharted => 0.0,
                        NavigationCourse::Charted(arc) => kin.brake_phase(&arc).brake_demand(),
                    };
                    (speed, demand)
                });
                let hud = NoseFlightHud::with_gain(nose, vp, self.reticle, ux, main_thr, gain);
                let readout = ThrustTelemetry::with_overdrive(speed_mps, brake_demand, (g_load, onset_g), overdrive);
                PropulsionArcsOverlay::from_wireframe_scaled(hud, &wireframe, readout, self.reticle, (ux, gain))
                    .emit(target);
            }
            OpticTelemetry::Belly(belly, wireframe, (speed_mps, g_load, onset_g, overdrive)) => {
                let hud = BellyFlightHud::with_gain(belly, vp, self.reticle, ux, gain);
                let readout = ThrustTelemetry::with_overdrive(speed_mps, 0.0, (g_load, onset_g), overdrive);
                PropulsionArcsOverlay::from_wireframe_scaled(hud, &wireframe, readout, self.reticle, (ux, gain))
                    .emit(target);
            }
            OpticTelemetry::Flank(wireframe, (speed_mps, g_load, onset_g, overdrive)) => {
                let readout = ThrustTelemetry::with_overdrive(speed_mps, 0.0, (g_load, onset_g), overdrive);
                PropulsionArcsOverlay::from_wireframe_scaled(
                    SilentOverlay,
                    &wireframe,
                    readout,
                    self.reticle,
                    (ux, gain),
                )
                .emit(target);
            }
        }
    }
}

/// Polymorphic bottom-left spacecraft schematic HUD animating in its phosphor frame on engine boot (`3` fields).
#[derive(Clone, Copy, Debug)]
pub struct HullSchematicHud {
    telemetry: OpticTelemetry,
    ignition: EngineIgnition,
    inv_aspect: f32,
}

impl HullSchematicHud {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_parts(
        telemetry: OpticTelemetry,
        ignition: EngineIgnition,
        inv_aspect: f32,
    ) -> Self {
        Self { telemetry, ignition, inv_aspect }
    }

    pub fn new(telemetry: OpticTelemetry, ignition: EngineIgnition, aspect: f32) -> Self {
        Self::from_parts(telemetry, ignition, (1.0 / aspect.max(0.5)).clamp(0.25, 1.5))
    }
}

impl OpticOverlay for HullSchematicHud {
    fn emit(&self, target: &mut dyn MeshTarget) {
        let ux = self.inv_aspect;
        let (wireframe, readout) = match self.telemetry {
            OpticTelemetry::Silent => return,
            OpticTelemetry::Nose(nose, wireframe, (g_load, onset_g, overdrive)) => {
                let (speed_mps, brake_demand) = nose.transfer_flight(|_, kin, course| {
                    let speed = kin.transfer(|_, _, vel| vel.length());
                    let demand = match course {
                        NavigationCourse::Uncharted => 0.0,
                        NavigationCourse::Charted(arc) => kin.brake_phase(&arc).brake_demand(),
                    };
                    (speed, demand)
                });
                (wireframe, ThrustTelemetry::with_overdrive(speed_mps, brake_demand, (g_load, onset_g), overdrive))
            }
            OpticTelemetry::Belly(_, wireframe, (speed_mps, g_load, onset_g, overdrive))
            | OpticTelemetry::Flank(wireframe, (speed_mps, g_load, onset_g, overdrive)) => {
                (wireframe, ThrustTelemetry::with_overdrive(speed_mps, 0.0, (g_load, onset_g), overdrive))
            }
        };
        let card = WireframeShipCard::new(wireframe, readout, self.ignition, ux);
        WireframeShipOverlay::from_card(SilentOverlay, card).emit(target);
    }
}
