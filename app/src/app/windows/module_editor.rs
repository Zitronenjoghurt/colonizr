use crate::app::widgets::module_editor::ModuleEditor;
use crate::app::windows::WindowViewer;
use colonizr_core::state::ship::module::ModuleKind;
use egui::Widget;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct ModuleEditorWindow {
    pub selected_module: Option<usize>,
    pub selected_module_kind: ModuleKind,
}

pub fn show(viewer: &mut WindowViewer, ui: &mut egui::Ui) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ModuleEditor::new(
                viewer.game.state.ship.modules_mut(),
                &mut viewer.state.module_editor.selected_module,
                &mut viewer.state.module_editor.selected_module_kind,
            )
            .ui(ui)
        });
}
