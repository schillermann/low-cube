use std::net::SocketAddr;
use sanctuary::JoinTarget;
use winit::keyboard::KeyCode;
use engine::FramePass;
use world::MeshTarget;
use crate::avatar::Avatar;
use crate::controls::{InputTrigger, KeyboardControls};
use crate::surface::{DisplayFrame, PlatformSurface, UiScale};
use crate::world_vault::{WorldSlug, WorldSpec};

mod archetype;
mod black_box_panel;
mod cargo_pod;
mod chat_modal;
mod clipboard;
mod command_deck;
mod controls_slab;
mod controls_slate;
mod controls_tablet;
mod shortcut_dock;
mod escape_menu;
mod glyph;
mod inspection_modal;
mod lobby_modal;
mod nostromo_button;
mod orrery_hud;
mod pause_panel;
mod pause_slab;
mod pause_tablet;
mod portal;
mod settings;
mod settings_panel;
mod solar_chart;
mod stage;
mod studio;
mod suit_foundry;
mod suit_status;
mod terminal_dossier;
#[cfg(test)]
mod tests;
mod version_stamp;
mod view;
mod viewfinder;
mod widget;
mod worlds;

#[cfg(test)]
pub use archetype::AvatarArchetype;
#[cfg(test)]
pub use black_box_panel::{BlackBoxLayout, BlackBoxPanel};
pub use chat_modal::ProximityChatModal;
#[cfg(test)]
pub use clipboard::{MemoryClipboard, ScratchClipboard};
pub use clipboard::{SystemClipboard, TextClipboard};
pub use controls_slate::{ControlsSlate, SlateContext};
pub use controls_tablet::ControlsTablet;
pub use shortcut_dock::ShortcutDockHud;
pub use suit_status::{SuitBootsState, SuitStatusPanel, SuitTelemetry, VisorBoot};
pub use escape_menu::EscapeMenu;
pub use glyph::{HaloInkTarget, PixelStamp, TextInk};
pub use inspection_modal::InspectionModal;
#[cfg(test)]
pub use inspection_modal::SplitStageTarget;
pub use lobby_modal::LobbyGateModal;
pub use orrery_hud::{
    AvionicsPanelOverlay, AvionicsShortcuts, AvionicsStatus, BoresightReticleOverlay,
    ChannelStripOverlay, EngineBootOverlay, FlipBurnOverlay, HullSchematicHud, MasterCautionOverlay,
    MouseStickOverlay, OpticOverlay, ShipOpticHud, SilentOverlay, VectorTraceTarget,
};
#[cfg(test)]
pub use orrery_hud::{
    BellyFlightHud, BrakeCueOverlay, BurnMagnetOverlay, COMPASS_RADIUS, ClosureKinematics,
    CompassRingOverlay, CourseAlignmentOverlay, DirectionSight, HudSightStage, LateralSlipOverlay,
    NoseFlightHud, PhosphorTone, ProgradeDriftOverlay, PropulsionArcsOverlay,
    TargetRangeTagOverlay, TestTargetLockOverlay as TargetLockOverlay, ThrustTelemetry,
    TouchdownGhostOverlay, WireframeShipOverlay,
};
#[cfg(test)]
pub use pause_panel::{MenuPosture, PausePanel};
#[cfg(test)]
pub use pause_tablet::MainMenuTablet;
pub use portal::{AutoPunchModal, PortalInvite};
#[cfg(test)]
pub use portal::{PortalBounds, PortalNotice, PortalStudio, PunchBeacon, WaitingBounds};
#[cfg(test)]
pub use settings::{ControlLayout, ControlPanel, ControlStudio, SavedControls};
#[cfg(test)]
pub use settings_panel::SettingsPanel;
#[cfg(test)]
pub use solar_chart::{ChartSelection, ChartViewport};
pub use cargo_pod::CargoPodModal;
pub use suit_foundry::SuitFoundryModal;
pub use solar_chart::SolarChartModal;
#[cfg(test)]
pub use stage::{StudioAnimation, TurntableStage};
#[cfg(test)]
pub use studio::{SavedWardrobe, WardrobePanel, WardrobeStudio};
#[cfg(test)]
pub use version_stamp::VersionStamp;
#[cfg(test)]
pub use view::{MenuView, VersionedView};
pub use viewfinder::{
    ActiveChannel, BoundStrip, GuidanceReadout, IntercomPortrait, PreviewStripLayout, StripDeck,
    StripSlot, ViewfinderHud,
};
pub use widget::{AspectCanvas, ScreenBounds, ScreenPoint};
#[cfg(test)]
pub use worlds::{SavedWorldStudio, WorldLayout, WorldStudio};

/// Directive returned when interacting with the Escape menu, Character studio, Settings, Worlds, or Portal panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModalDirective {
    ContinueSession,
    ActivateWorld(WorldSpec),
    EvictWorld(WorldSlug),
    OpenPortal,
    JoinPortal(JoinTarget),
    CancelJoin,
    PunchGuest(SocketAddr),
    ExitGame,
}

/// Interface for session modal overlay interaction and rendering.
pub trait SessionModal {
    fn open(&self) -> bool;
    #[cfg(test)]
    fn dialing_active(&self) -> bool { false }
    fn toggle_gameplay_trigger(
        &mut self,
        _trigger: InputTrigger,
        _surface: &dyn PlatformSurface,
        _avatar: &mut dyn Avatar,
        _world: &dyn world::PlanetaryWorld,
    ) -> bool {
        false
    }
    fn interact_hand(
        &mut self,
        _side: f32,
        _surface: &dyn PlatformSurface,
        _avatar: &mut dyn Avatar,
        _world: &dyn world::PlanetaryWorld,
    ) -> bool {
        false
    }
    fn sync_world_chart(&mut self, _avatar: &dyn Avatar, _world: &dyn world::PlanetaryWorld) {}
    fn sync_portal_chat(&mut self, _world: &mut dyn world::PlanetaryWorld) {}
    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective;
    fn accepts_text(&self) -> bool { false }
    fn focus_regained(&mut self) -> ModalDirective { ModalDirective::ContinueSession }
    fn sync_viewport(&mut self, _frame: DisplayFrame, _fullscreen: bool, _ui_scale: UiScale) {}
    fn move_cursor(&mut self, point: ScreenPoint);
    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective;
    fn release_mouse(&mut self);
    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective;
    fn handle_text(&mut self, _text: &str) {}
    fn handle_trigger(&mut self, _trigger: InputTrigger, _avatar: &mut dyn Avatar) -> bool {
        false
    }
    fn sync_controls(&self, _controls: &mut dyn KeyboardControls) {}
    fn announce_portal(&mut self, _invite: PortalInvite) {}
    fn announce_auto_punch(&mut self) {}
    fn announce_punch_code(&mut self, _punch_code: String) {}
    fn complete_join(&mut self, _surface: &dyn PlatformSurface) {}
    fn report_join_failure(&mut self) {}
    fn step(&mut self, dt: f32);
    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget);
    fn emit_studio(&self, target: &mut dyn MeshTarget);
    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame);
}

impl SessionModal for Box<dyn SessionModal> {
    fn open(&self) -> bool { (**self).open() }
    #[cfg(test)]
    fn dialing_active(&self) -> bool { (**self).dialing_active() }
    fn toggle_gameplay_trigger(
        &mut self,
        trigger: InputTrigger,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn world::PlanetaryWorld,
    ) -> bool {
        (**self).toggle_gameplay_trigger(trigger, surface, avatar, world)
    }
    fn interact_hand(
        &mut self,
        side: f32,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
        world: &dyn world::PlanetaryWorld,
    ) -> bool {
        (**self).interact_hand(side, surface, avatar, world)
    }
    fn sync_world_chart(&mut self, avatar: &dyn Avatar, world: &dyn world::PlanetaryWorld) {
        (**self).sync_world_chart(avatar, world);
    }
    fn sync_portal_chat(&mut self, world: &mut dyn world::PlanetaryWorld) {
        (**self).sync_portal_chat(world);
    }
    fn toggle_escape(&mut self, surface: &dyn PlatformSurface) -> ModalDirective {
        (**self).toggle_escape(surface)
    }
    fn accepts_text(&self) -> bool { (**self).accepts_text() }
    fn focus_regained(&mut self) -> ModalDirective { (**self).focus_regained() }
    fn sync_viewport(&mut self, frame: DisplayFrame, fullscreen: bool, ui_scale: UiScale) {
        (**self).sync_viewport(frame, fullscreen, ui_scale);
    }
    fn move_cursor(&mut self, point: ScreenPoint) { (**self).move_cursor(point); }
    fn press_mouse(&mut self, surface: &dyn PlatformSurface, avatar: &mut dyn Avatar) -> ModalDirective {
        (**self).press_mouse(surface, avatar)
    }
    fn release_mouse(&mut self) { (**self).release_mouse(); }
    fn handle_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        surface: &dyn PlatformSurface,
        avatar: &mut dyn Avatar,
    ) -> ModalDirective {
        (**self).handle_key(code, ctrl_held, surface, avatar)
    }
    fn handle_text(&mut self, text: &str) { (**self).handle_text(text); }
    fn handle_trigger(&mut self, trigger: InputTrigger, avatar: &mut dyn Avatar) -> bool {
        (**self).handle_trigger(trigger, avatar)
    }
    fn sync_controls(&self, controls: &mut dyn KeyboardControls) { (**self).sync_controls(controls); }
    fn announce_portal(&mut self, invite: PortalInvite) { (**self).announce_portal(invite); }
    fn announce_auto_punch(&mut self) { (**self).announce_auto_punch(); }
    fn announce_punch_code(&mut self, punch_code: String) { (**self).announce_punch_code(punch_code); }
    fn complete_join(&mut self, surface: &dyn PlatformSurface) { (**self).complete_join(surface); }
    fn report_join_failure(&mut self) { (**self).report_join_failure(); }
    fn step(&mut self, dt: f32) { (**self).step(dt); }
    #[cfg(test)]
    fn emit_ui(&self, avatar: &dyn Avatar, target: &mut dyn MeshTarget) { (**self).emit_ui(avatar, target); }
    fn emit_studio(&self, target: &mut dyn MeshTarget) { (**self).emit_studio(target); }
    fn draw_layer(&self, pass: &mut dyn FramePass, avatar: &dyn Avatar, frame: DisplayFrame) {
        (**self).draw_layer(pass, avatar, frame);
    }
}
