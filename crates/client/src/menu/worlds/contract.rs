use winit::keyboard::KeyCode;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::menu::clipboard::TextClipboard;
use crate::menu::pause_panel::MenuPosture;
use crate::menu::terminal_dossier::MissionBrief;
use crate::menu::widget::ScreenPoint;
use crate::world_vault::{WorldSlug, WorldSpec};

/// Narrow Tell-Don't-Ask recipient for enacted world creation, selection, and deletion events.
pub trait WorldDirectiveSink {
    fn create_and_enter(&mut self, draft: WorldSpec) -> WorldSpec {
        draft
    }
    fn enter_existing(&mut self, spec: WorldSpec);
    fn discard_world(&mut self, slug: WorldSlug, active_evicted: bool);
}

/// Focused roster catalog and title posture contract (`5` methods).
pub trait WorldCatalog {
    fn empty_roster(&self) -> bool;
    fn title_posture(&self) -> MenuPosture;
    fn sync_roster(&mut self) {}
    fn replace_roster(&mut self, entries: Vec<WorldSpec>);
    fn prepare_new_draft(&mut self);
}

/// Focused active-world lifecycle and one-click continue contract (`4` methods).
pub trait WorldSessionLink {
    fn mark_active_world(&mut self, slug: WorldSlug);
    fn clear_active_world(&mut self);
    fn disarm_delete(&mut self) -> bool;
    fn enter_recent(&mut self, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective;
}

/// Focused pointer, keyboard, and text input contract for world panels (`5` methods).
pub trait WorldControls {
    fn press_roster(&mut self, pointer: ScreenPoint, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective;
    fn handle_roster_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        sink: &mut dyn WorldDirectiveSink,
    ) -> WorldPanelDirective;
    fn press_creation(&mut self, pointer: ScreenPoint, sink: &mut dyn WorldDirectiveSink) -> WorldPanelDirective;
    fn handle_creation_key(
        &mut self,
        code: KeyCode,
        ctrl_held: bool,
        clipboard: &dyn TextClipboard,
        sink: &mut dyn WorldDirectiveSink,
    ) -> WorldPanelDirective;
    fn append_creation_text(&mut self, text: &str);
}

/// Focused 3D Nostromo tablet rendering contract for world panels (`3` methods).
pub trait WorldStageView {
    fn emit_roster(&self, pointer: ScreenPoint, frame: &LimbFrame, target: &mut dyn MeshTarget);
    fn emit_creation(&self, pointer: ScreenPoint, frame: &LimbFrame, target: &mut dyn MeshTarget);
    fn mission_brief(&self) -> MissionBrief;
}

/// Composed coarse-seam contract for world roster & creation studios and persistence decorators.
pub trait WorldPanel: WorldCatalog + WorldSessionLink + WorldControls + WorldStageView {}

impl<T: WorldCatalog + WorldSessionLink + WorldControls + WorldStageView> WorldPanel for T {}

/// Phase transition returned by `WorldPanel` interactions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldPanelDirective {
    Stay,
    OpenRoster,
    OpenCreation,
    ReturnToMainMenu,
    CloseIntoWorld,
}
