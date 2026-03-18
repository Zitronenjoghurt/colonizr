use colonizr_core::state::ship::module::ShipModule;
use egui::{Grid, ProgressBar, Response, Slider, Ui, Widget};

pub struct ModuleDetail<'a> {
    module: &'a mut dyn ShipModule,
}

impl<'a> ModuleDetail<'a> {
    pub fn new(module: &'a mut dyn ShipModule) -> Self {
        Self { module }
    }
}

impl Widget for ModuleDetail<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.vertical(|ui| {
            ui.heading(self.module.name());
            ui.label(self.module.kind().to_string());

            ui.separator();

            Grid::new("module_details_grid")
                .num_columns(2)
                .show(ui, |ui| {
                    ui.label("Health");
                    ui.add(
                        ProgressBar::new(self.module.health())
                            .text(format!("{:.2}%", self.module.health() * 100.0)),
                    );
                    ui.end_row();

                    ui.label("Load");
                    ui.add(
                        ProgressBar::new(self.module.load())
                            .text(format!("{:.2}%", self.module.load() * 100.0)),
                    );
                    ui.end_row();

                    ui.label("Throttle");
                    ui.add(Slider::new(self.module.throttle_mut(), 0.0..=1.0).show_value(true));
                    ui.end_row();
                });
        })
        .response
    }
}
