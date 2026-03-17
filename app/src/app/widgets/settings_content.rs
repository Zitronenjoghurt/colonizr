use crate::app::systems::settings::{Settings, SettingsTab};
use crate::app::widgets::reset_slider::ResetSlider;
use egui::{Grid, Response, ScrollArea, Ui, Widget};

pub struct SettingsContent<'a> {
    settings: &'a mut Settings,
}

impl<'a> SettingsContent<'a> {
    pub fn new(settings: &'a mut Settings) -> Self {
        Self { settings }
    }
}

impl Widget for SettingsContent<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ScrollArea::vertical()
            .show(ui, |ui| {
                ui.vertical_centered(|ui| match self.settings.current_tab {
                    SettingsTab::General => self.general(ui),
                })
                .response
            })
            .inner
    }
}

impl SettingsContent<'_> {
    fn general(mut self, ui: &mut Ui) {
        ui.heading("General");
        ui.separator();

        let s = &mut self.settings;

        Grid::new("settings_general_grid")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("UI Scale");
                let response = ResetSlider::new(&mut s.ui_scale, 0.5..=4.0)
                    .step_by(0.1)
                    .default_value(Settings::DEFAULT_UI_SCALE)
                    .ui(ui);
                if response.drag_stopped() || (response.changed() && !response.dragged()) {
                    s.dirty = true;
                }
                ui.end_row();

                ui.label("Developer Mode");
                s.dirty |= ui.checkbox(&mut s.dev_mode, "").changed();
                ui.end_row();
            });
    }
}
