use crate::app::widgets::environment_editor::EnvironmentEditor;
use crate::app::windows::WindowViewer;
use egui::Widget;

pub fn show(viewer: &mut WindowViewer, ui: &mut egui::Ui) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            EnvironmentEditor::new(&mut viewer.game.state.environment).ui(ui)
        });
}
