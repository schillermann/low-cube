mod app;
mod argument_aurora;
mod argument_celestial;
mod argument_physics;
mod attire;
mod aurora_cadence;
mod aurora_canopy;
mod avatar;
mod black_box;
mod blueprint;
mod celestial;
mod clock;
mod command_flags;
mod companion;
mod controls;
mod cosmos_scale;
mod cycle_duration;
mod diurnal_pipeline;
mod drive;
mod earthworks;
mod envelope;
mod environment_aurora;
mod environment_celestial;
mod environment_physics;
mod file_aurora;
mod file_celestial;
mod file_physics;
mod firmament;
mod flight;
mod gait;
mod gpu_profile;
mod grip;
mod heading;
mod headless_audit;
mod horizon;
mod host_env;
mod launch;
mod lens;
mod menu;
mod order;
mod orientation;
mod phase;
mod photo_plate;
mod physics;
mod holo_slate;
mod multi_tool;
mod portal_config;
mod posture;
mod preview_strip;
mod rayleigh_shell;
mod server_aurora;
mod server_celestial;
mod server_physics;
mod server_satchel;
mod server_scale;
mod session;
mod stride;
mod surface;
mod threshold;
mod toml_document;
mod world_vault;
mod eva_hull;
mod eva_jetpack;
mod zero_g_flight;

#[cfg(test)]
mod allocation_audit;
#[cfg(test)]
#[global_allocator]
static ALLOCATOR: allocation_audit::HeapLedger = allocation_audit::HeapLedger;

#[cfg(test)]
mod architecture_tests;
#[cfg(test)]
mod aurora_tests;
#[cfg(test)]
mod ballistic_tests;
#[cfg(test)]
mod black_box_tests;
#[cfg(test)]
mod blueprint_tests;
#[cfg(test)]
mod celestial_tests;
#[cfg(test)]
mod circuit_tests;
#[cfg(test)]
mod controls_tests;
#[cfg(test)]
mod cosmos_scale_tests;
#[cfg(test)]
mod crane_dock_tests;
#[cfg(test)]
mod crane_drive_tests;
#[cfg(test)]
mod earthworks_tests;
#[cfg(test)]
mod crust_ceiling_tests;
#[cfg(test)]
mod eva_boarding_tests;
#[cfg(test)]
mod eva_zero_g_tests;
#[cfg(test)]
mod flight_tests;
#[cfg(test)]
mod heliosphere_tests;
#[cfg(test)]
mod mortality_tests;
#[cfg(test)]
mod physics_tests;
#[cfg(test)]
mod pickaxe_tests;
#[cfg(test)]
mod posture_tests;
#[cfg(test)]
mod scale_drag_tests;
#[cfg(test)]
mod seam_clearance_tests;
#[cfg(test)]
mod solar_chart_tests;
#[cfg(test)]
mod sprint_tests;
#[cfg(test)]
mod threshold_tests;
#[cfg(test)]
mod tilt_tests;
#[cfg(test)]
mod tool_wear_tests;
#[cfg(test)]
mod toss_tests;
#[cfg(test)]
mod traversal_tests;
#[cfg(test)]
mod troupe_tests;
#[cfg(test)]
mod unn_boarding_tests;
#[cfg(test)]
mod visual_tests;

use winit::event_loop::EventLoop;
use app::LowCubeApp;
use cosmos_scale::{AssembledCosmos, CosmosScale};
use launch::SessionLaunch;

fn main() {
    let flags = command_flags::CommandFlags::process();
    if flags.contains_switch("--headless") {
        let ticks = flags
            .value_of("--ticks")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(240);
        headless_audit::HeadlessAudit::stage9_suite(ticks).execute();
        return;
    }

    acoustics::SoundStage::live().activate();
    let event_loop = EventLoop::new().expect("Failed to create EventLoop");

    let launch = SessionLaunch::windowed_cosmos(
        "LowCube",
        1280.0,
        720.0,
        AssembledCosmos::assembled().proportions(),
    );
    let mut app = LowCubeApp::launching(Box::new(launch));
    event_loop.run_app(&mut app).expect("Application run failed");
}
