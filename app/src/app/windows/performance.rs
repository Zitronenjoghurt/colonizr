use crate::app::widgets::performance::PerformanceWidget;
use crate::app::windows::WindowViewer;
use egui::Widget;

pub fn show(viewer: &mut WindowViewer, ui: &mut egui::Ui) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            PerformanceWidget::new(viewer.performance, viewer.game).ui(ui);
        });
}
