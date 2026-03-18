use crate::app::widgets::settings_bar::SettingsBar;
use crate::app::widgets::settings_content::SettingsContent;
use crate::app::windows::WindowViewer;
use egui::Widget;

pub fn show(viewer: &mut WindowViewer, ui: &mut egui::Ui) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            let width = ui.available_width();
            let height = ui.available_height();
            let tabs_width = width * 0.3;

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(tabs_width);
                    ui.set_height(height);
                    SettingsBar::new(viewer.settings).spacing(2.0).ui(ui);
                });

                ui.separator();

                ui.vertical_centered(|ui| {
                    SettingsContent::new(viewer.settings).ui(ui);
                });
            });
        });
}
