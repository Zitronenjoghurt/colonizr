mod environment_editor;
mod module_editor;
mod performance;
mod settings;

use crate::app::systems::settings::Settings;
use colonizr_core::utils::performance_timer::PerformanceTimer;
use egui::ahash::HashSet;
use egui::Id;
use strum::IntoEnumIterator;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    strum_macros::EnumIter,
)]
pub enum WindowId {
    EnvironmentEditor,
    ModuleEditor,
    Performance,
    Settings,
}

impl WindowId {
    pub fn title(&self) -> &'static str {
        match self {
            WindowId::EnvironmentEditor => "Environment Editor",
            WindowId::ModuleEditor => "Module Editor",
            WindowId::Performance => "Performance",
            WindowId::Settings => "Settings",
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct WindowState {
    open: HashSet<WindowId>,
    pub module_editor: module_editor::ModuleEditorWindow,
}

impl WindowState {
    pub fn toggle(&mut self, id: WindowId) {
        if self.open.contains(&id) {
            self.open.remove(&id);
        } else {
            self.open.insert(id);
        }
    }
}

pub struct WindowViewer<'a> {
    pub game: &'a mut colonizr_core::Game,
    pub performance: &'a mut PerformanceTimer,
    pub settings: &'a mut Settings,
    pub state: &'a mut WindowState,
}

impl WindowViewer<'_> {
    pub fn show(&mut self, ctx: &egui::Context) {
        for id in WindowId::iter() {
            if self.state.open.contains(&id) {
                let mut keep_open = true;

                egui::Window::new(id.title())
                    .id(Id::new(id))
                    .open(&mut keep_open)
                    .show(ctx, |ui| {
                        self.ui(ui, id);
                    });

                if !keep_open {
                    self.state.open.remove(&id);
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, id: WindowId) {
        match id {
            WindowId::EnvironmentEditor => environment_editor::show(self, ui),
            WindowId::ModuleEditor => module_editor::show(self, ui),
            WindowId::Performance => performance::show(self, ui),
            WindowId::Settings => settings::show(self, ui),
        }
    }
}
