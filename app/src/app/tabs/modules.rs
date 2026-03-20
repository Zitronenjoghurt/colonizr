use crate::app::tabs::TabViewer;
use crate::app::widgets::module_list::ModuleList;
use egui::Widget;

pub fn show(viewer: &mut TabViewer, ui: &mut egui::Ui) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ModuleList::new(
                &mut viewer.game.state.ship.modules,
                &viewer.game.state.ship.resource_report,
            )
            .ui(ui);
        });
}
